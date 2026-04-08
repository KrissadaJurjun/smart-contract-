use anchor_lang::prelude::*;
use anchor_spl::token_interface::{self, TokenInterface, TransferChecked};

use crate::constants::*;
use crate::cpi::mpl_core::create_asset_cpi;
use crate::error::ErrorCode;
use crate::events::NftMinted;
use crate::state::{CreatorProfile, CreatorRoyalty, MintConfig, RevenueConfig};

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct MintPromptNftArgs {
    pub tier: u8,
    pub name: String,
    pub uri: String,
}

#[derive(Accounts)]
pub struct MintPromptNft<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [SEED_MINT_CONFIG],
        bump = mint_config.bump,
    )]
    pub mint_config: Account<'info, MintConfig>,

    #[account(
        init_if_needed,
        payer = user,
        space = 8 + CreatorProfile::INIT_SPACE,
        seeds = [SEED_CREATOR_PROFILE, user.key().as_ref()],
        bump,
    )]
    pub creator_profile: Account<'info, CreatorProfile>,

    #[account(
        init_if_needed,
        payer = user,
        space = 8 + CreatorRoyalty::INIT_SPACE,
        seeds = [SEED_CREATOR_ROYALTY, user.key().as_ref()],
        bump,
    )]
    pub creator_royalty: Account<'info, CreatorRoyalty>,

    #[account(
        seeds = [SEED_REVENUE_CONFIG],
        bump = revenue_config.bump,
    )]
    pub revenue_config: Account<'info, RevenueConfig>,

    /// Metaplex Core collection.
    /// CHECK: validated against mint_config.collection.
    #[account(mut, address = mint_config.collection)]
    pub collection: UncheckedAccount<'info>,

    /// New NFT keypair.
    #[account(mut)]
    pub asset: Signer<'info>,

    /// SPL Noop / log wrapper — Core program id when unused (mpl-core optional-account sentinel).
    /// CHECK: program id account used only as placeholder; not read by our program.
    #[account(address = MPL_CORE_PROGRAM_ID)]
    pub log_wrapper: UncheckedAccount<'info>,

    /// User's $RICH token account (Token-2022 ATA).
    /// CHECK: mint + owner validated in handler (keeps BPF stack under limit).
    #[account(mut)]
    pub user_token_account: UncheckedAccount<'info>,

    /// Mint treasury receives the payment.
    /// CHECK: address constrained to `mint_config.treasury`.
    #[account(mut, address = mint_config.treasury)]
    pub mint_treasury: UncheckedAccount<'info>,

    /// Creator royalty vault receives the creator share.
    /// CHECK: address constrained to `revenue_config.creator_vault`.
    #[account(mut, address = revenue_config.creator_vault)]
    pub creator_vault: UncheckedAccount<'info>,

    /// $RICH Token-2022 mint.
    /// CHECK: address constrained to `mint_config.token_mint`.
    #[account(address = mint_config.token_mint)]
    pub token_mint: UncheckedAccount<'info>,

    pub token_program: Interface<'info, TokenInterface>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<MintPromptNft>, args: MintPromptNftArgs) -> Result<()> {
    let tier_idx = args.tier as usize;

    // SPL token account: mint (0..32), owner (32..64)
    {
        let data = ctx.accounts.user_token_account.try_borrow_data()?;
        require!(data.len() >= 64, ErrorCode::InsufficientFunds);
        let mint = Pubkey::new_from_array(data[0..32].try_into().unwrap());
        let owner = Pubkey::new_from_array(data[32..64].try_into().unwrap());
        require!(owner == ctx.accounts.user.key(), ErrorCode::Unauthorized);
        require!(mint == ctx.accounts.mint_config.token_mint, ErrorCode::Unauthorized);
    }

    // ── Read-only checks ───────────────────────────────────────────────────
    require!(!ctx.accounts.mint_config.paused, ErrorCode::MintPaused);
    require!(tier_idx < NUM_TIERS, ErrorCode::InvalidTier);

    let price = ctx.accounts.mint_config.tiers[tier_idx].price;
    let tier_minted = ctx.accounts.mint_config.tiers[tier_idx].minted;
    let tier_max = ctx.accounts.mint_config.tiers[tier_idx].max_supply;
    let bump = ctx.accounts.mint_config.bump;
    require!(tier_minted < tier_max, ErrorCode::SupplyExhausted);

    let creator_bps = ctx.accounts.revenue_config.creator_bps;
    let creator_share = price
        .checked_mul(creator_bps as u64)
        .ok_or(ErrorCode::MathOverflow)?
        / BPS_DENOMINATOR;
    let treasury_payment = price
        .checked_sub(creator_share)
        .ok_or(ErrorCode::MathOverflow)?;

    // ── 1. Transfer $RICH to treasury ──────────────────────────────────────
    if treasury_payment > 0 {
        token_interface::transfer_checked(
            CpiContext::new(
                ctx.accounts.token_program.key(),
                TransferChecked {
                    from: ctx.accounts.user_token_account.to_account_info(),
                    mint: ctx.accounts.token_mint.to_account_info(),
                    to: ctx.accounts.mint_treasury.to_account_info(),
                    authority: ctx.accounts.user.to_account_info(),
                },
            ),
            treasury_payment,
            TOKEN_DECIMALS,
        )?;
    }

    // ── 2. Transfer creator share to royalty vault ─────────────────────────
    if creator_share > 0 {
        token_interface::transfer_checked(
            CpiContext::new(
                ctx.accounts.token_program.key(),
                TransferChecked {
                    from: ctx.accounts.user_token_account.to_account_info(),
                    mint: ctx.accounts.token_mint.to_account_info(),
                    to: ctx.accounts.creator_vault.to_account_info(),
                    authority: ctx.accounts.user.to_account_info(),
                },
            ),
            creator_share,
            TOKEN_DECIMALS,
        )?;
    }

    // ── 3. CPI to Metaplex Core: create NFT asset ─────────────────────────
    let signer_seeds: &[&[&[u8]]] = &[&[SEED_MINT_CONFIG, &[bump]]];

    create_asset_cpi(
        &ctx.accounts.asset.to_account_info(),
        &ctx.accounts.collection.to_account_info(),
        &ctx.accounts.mint_config.to_account_info(),
        &ctx.accounts.user.to_account_info(),
        &ctx.accounts.user.to_account_info(),
        &ctx.accounts.user.to_account_info(),
        &ctx.accounts.system_program.to_account_info(),
        &ctx.accounts.log_wrapper.to_account_info(),
        &args.name,
        &args.uri,
        signer_seeds,
    )?;

    // ── 4. Update counters (mutable borrows after all CPIs) ────────────────
    let now = Clock::get()?.unix_timestamp;

    let mint_config = &mut ctx.accounts.mint_config;
    mint_config.tiers[tier_idx].minted += 1;
    mint_config.total_minted += 1;

    let profile = &mut ctx.accounts.creator_profile;
    if profile.total_mints == 0 {
        profile.owner = ctx.accounts.user.key();
        profile.first_mint_ts = now;
        profile.bump = ctx.bumps.creator_profile;
    }
    profile.total_mints += 1;
    profile.tier_counts[tier_idx] += 1;
    profile.total_spent = profile
        .total_spent
        .checked_add(price)
        .ok_or(ErrorCode::MathOverflow)?;

    let royalty = &mut ctx.accounts.creator_royalty;
    if royalty.earned == 0 && royalty.claimed == 0 {
        royalty.creator = ctx.accounts.user.key();
        royalty.bump = ctx.bumps.creator_royalty;
    }
    royalty.earned = royalty
        .earned
        .checked_add(creator_share)
        .ok_or(ErrorCode::MathOverflow)?;

    emit!(NftMinted {
        creator: ctx.accounts.user.key(),
        asset: ctx.accounts.asset.key(),
        tier: args.tier,
        price,
        timestamp: now,
    });

    Ok(())
}
