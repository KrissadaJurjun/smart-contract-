use anchor_lang::prelude::*;
use anchor_lang::solana_program::program::invoke_signed;
use anchor_spl::{
    associated_token::{self, AssociatedToken},
    token_interface::{
        spl_token_2022::{
            self,
            extension::{
                transfer_fee::instruction as transfer_fee_ix,
                ExtensionType,
            },
            instruction as t22_ix,
        },
        TokenInterface,
    },
};

use anchor_lang::error::Error;

use crate::constants::*;
use crate::error::ErrorCode;
use crate::events::TokenInitialized;
use crate::state::TokenConfig;

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct InitializeTokenArgs {
    pub transfer_fee_bps: u16,
}

#[derive(Accounts)]
#[instruction(args: InitializeTokenArgs)]
pub struct InitializeToken<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    /// CHECK: Initialized as Token-2022 mint in the handler.
    #[account(mut)]
    pub mint: Signer<'info>,

    #[account(
        init,
        payer = admin,
        space = 8 + TokenConfig::INIT_SPACE,
        seeds = [SEED_TOKEN_CONFIG],
        bump,
    )]
    pub token_config: Account<'info, TokenConfig>,

    /// CHECK: ATA created in the handler after mint init.
    #[account(mut)]
    pub treasury: UncheckedAccount<'info>,

    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<InitializeToken>, args: InitializeTokenArgs) -> Result<()> {
    require!(args.transfer_fee_bps <= 10_000, ErrorCode::InvalidFeeBps);

    let admin = &ctx.accounts.admin;
    let mint = &ctx.accounts.mint;
    let token_config = &mut ctx.accounts.token_config;
    let treasury = &ctx.accounts.treasury;
    let token_program = &ctx.accounts.token_program;
    let system_program = &ctx.accounts.system_program;

    let token_config_key = token_config.key();
    let bump = ctx.bumps.token_config;
    let signer_seeds: &[&[&[u8]]] = &[&[SEED_TOKEN_CONFIG, &[bump]]];

    // ── 1. Create mint account with space for TransferFeeConfig ────────────
    let extensions = [ExtensionType::TransferFeeConfig];
    let space = ExtensionType::try_calculate_account_len::<spl_token_2022::state::Mint>(
        &extensions,
    )
    .map_err(|_| ErrorCode::MathOverflow)?;
    let lamports = Rent::get()?.minimum_balance(space);

    let create_ix = anchor_lang::solana_program::system_instruction::create_account(
        admin.key,
        &mint.key(),
        lamports,
        space as u64,
        token_program.key,
    );
    anchor_lang::solana_program::program::invoke(
        &create_ix,
        &[
            admin.to_account_info(),
            mint.to_account_info(),
            system_program.to_account_info(),
        ],
    )?;

    // ── 2. Initialize TransferFeeConfig extension ──────────────────────────
    let init_fee_ix = transfer_fee_ix::initialize_transfer_fee_config(
        &token_program.key(),
        &mint.key(),
        Some(&token_config_key),
        Some(&token_config_key),
        args.transfer_fee_bps,
        u64::MAX,
    )
    .map_err(Error::from)?;
    anchor_lang::solana_program::program::invoke(
        &init_fee_ix,
        &[mint.to_account_info()],
    )?;

    // ── 3. Initialize mint ─────────────────────────────────────────────────
    let init_mint_ix = t22_ix::initialize_mint2(
        &token_program.key(),
        &mint.key(),
        &token_config_key,
        Some(&token_config_key),
        TOKEN_DECIMALS,
    )?;
    anchor_lang::solana_program::program::invoke(
        &init_mint_ix,
        &[mint.to_account_info()],
    )?;

    // ── 4. Create treasury ATA ─────────────────────────────────────────────
    associated_token::create(CpiContext::new(
        ctx.accounts.associated_token_program.key(),
        associated_token::Create {
            payer: admin.to_account_info(),
            associated_token: treasury.to_account_info(),
            authority: token_config.to_account_info(),
            mint: mint.to_account_info(),
            system_program: system_program.to_account_info(),
            token_program: token_program.to_account_info(),
        },
    ))?;

    // ── 5. Mint total supply to treasury ───────────────────────────────────
    let mint_to_ix = t22_ix::mint_to(
        &token_program.key(),
        &mint.key(),
        &treasury.key(),
        &token_config_key,
        &[],
        TOTAL_SUPPLY,
    )?;
    invoke_signed(
        &mint_to_ix,
        &[
            mint.to_account_info(),
            treasury.to_account_info(),
            token_config.to_account_info(),
        ],
        signer_seeds,
    )?;

    // ── 6. Revoke mint authority ───────────────────────────────────────────
    let revoke_ix = t22_ix::set_authority(
        &token_program.key(),
        &mint.key(),
        None,
        t22_ix::AuthorityType::MintTokens,
        &token_config_key,
        &[],
    )?;
    invoke_signed(
        &revoke_ix,
        &[mint.to_account_info(), token_config.to_account_info()],
        signer_seeds,
    )?;

    // ── 7. Save config ────────────────────────────────────────────────────
    token_config.admin = admin.key();
    token_config.mint = mint.key();
    token_config.treasury = treasury.key();
    token_config.transfer_fee_bps = args.transfer_fee_bps;
    token_config.bump = bump;

    emit!(TokenInitialized {
        mint: mint.key(),
        admin: admin.key(),
        supply: TOTAL_SUPPLY,
        transfer_fee_bps: args.transfer_fee_bps,
    });

    Ok(())
}
