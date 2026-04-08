use anchor_lang::prelude::*;
use anchor_spl::token_interface::{
    self, Burn, Mint, TokenAccount, TokenInterface, TransferChecked,
};

use crate::constants::*;
use crate::error::ErrorCode;
use crate::events::RevenueDistributed;
use crate::state::{MintConfig, RevenueConfig};

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct DistributeRevenueArgs {
    pub amount: u64,
}

#[derive(Accounts)]
pub struct DistributeRevenue<'info> {
    pub admin: Signer<'info>,

    #[account(
        seeds = [SEED_REVENUE_CONFIG],
        bump = revenue_config.bump,
        has_one = admin @ ErrorCode::Unauthorized,
    )]
    pub revenue_config: Account<'info, RevenueConfig>,

    #[account(
        mut,
        seeds = [SEED_MINT_CONFIG],
        bump = mint_config.bump,
    )]
    pub mint_config: Account<'info, MintConfig>,

    /// Source: mint treasury holding accumulated revenue.
    #[account(mut, address = mint_config.treasury)]
    pub source: InterfaceAccount<'info, TokenAccount>,

    /// Destination: protocol treasury.
    #[account(mut, address = revenue_config.treasury)]
    pub treasury: InterfaceAccount<'info, TokenAccount>,

    /// Destination: staker reward vault.
    #[account(mut, address = revenue_config.stake_pool_vault)]
    pub stake_pool_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(mut, address = revenue_config.token_mint)]
    pub token_mint: InterfaceAccount<'info, Mint>,

    pub token_program: Interface<'info, TokenInterface>,
}

pub fn handler(ctx: Context<DistributeRevenue>, args: DistributeRevenueArgs) -> Result<()> {
    let rev = &ctx.accounts.revenue_config;
    let amount = args.amount;

    let treasury_share = amount
        .checked_mul(rev.treasury_bps as u64)
        .ok_or(ErrorCode::MathOverflow)?
        / BPS_DENOMINATOR;
    let staker_share = amount
        .checked_mul(rev.staker_bps as u64)
        .ok_or(ErrorCode::MathOverflow)?
        / BPS_DENOMINATOR;
    let burn_share = amount
        .checked_mul(rev.burn_bps as u64)
        .ok_or(ErrorCode::MathOverflow)?
        / BPS_DENOMINATOR;
    let creator_share = amount
        .checked_sub(treasury_share)
        .and_then(|a| a.checked_sub(staker_share))
        .and_then(|a| a.checked_sub(burn_share))
        .ok_or(ErrorCode::MathOverflow)?;

    let mc_bump = ctx.accounts.mint_config.bump;
    let signer_seeds: &[&[&[u8]]] = &[&[SEED_MINT_CONFIG, &[mc_bump]]];

    // Treasury
    if treasury_share > 0 {
        token_interface::transfer_checked(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.key(),
                TransferChecked {
                    from: ctx.accounts.source.to_account_info(),
                    mint: ctx.accounts.token_mint.to_account_info(),
                    to: ctx.accounts.treasury.to_account_info(),
                    authority: ctx.accounts.mint_config.to_account_info(),
                },
                signer_seeds,
            ),
            treasury_share,
            TOKEN_DECIMALS,
        )?;
    }

    // Stakers
    if staker_share > 0 {
        token_interface::transfer_checked(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.key(),
                TransferChecked {
                    from: ctx.accounts.source.to_account_info(),
                    mint: ctx.accounts.token_mint.to_account_info(),
                    to: ctx.accounts.stake_pool_vault.to_account_info(),
                    authority: ctx.accounts.mint_config.to_account_info(),
                },
                signer_seeds,
            ),
            staker_share,
            TOKEN_DECIMALS,
        )?;
    }

    // Burn
    if burn_share > 0 {
        token_interface::burn(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.key(),
                Burn {
                    mint: ctx.accounts.token_mint.to_account_info(),
                    from: ctx.accounts.source.to_account_info(),
                    authority: ctx.accounts.mint_config.to_account_info(),
                },
                signer_seeds,
            ),
            burn_share,
        )?;
    }

    emit!(RevenueDistributed {
        amount,
        treasury_share,
        staker_share,
        burn_share,
        creator_share,
    });

    Ok(())
}
