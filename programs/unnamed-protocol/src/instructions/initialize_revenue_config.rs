use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};

use crate::constants::*;
use crate::error::ErrorCode;
use crate::state::RevenueConfig;

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct InitRevenueConfigArgs {
    pub treasury_bps: u16,
    pub staker_bps: u16,
    pub creator_bps: u16,
    pub burn_bps: u16,
}

#[derive(Accounts)]
pub struct InitializeRevenueConfig<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        init,
        payer = admin,
        space = 8 + RevenueConfig::INIT_SPACE,
        seeds = [SEED_REVENUE_CONFIG],
        bump,
    )]
    pub revenue_config: Account<'info, RevenueConfig>,

    pub token_mint: InterfaceAccount<'info, Mint>,

    /// Protocol treasury token account.
    pub treasury: InterfaceAccount<'info, TokenAccount>,

    /// Staker reward vault.
    pub stake_pool_vault: InterfaceAccount<'info, TokenAccount>,

    /// Creator royalty vault — owned by revenue_config PDA.
    #[account(
        init,
        payer = admin,
        token::mint = token_mint,
        token::authority = revenue_config,
        token::token_program = token_program,
    )]
    pub creator_vault: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<InitializeRevenueConfig>, args: InitRevenueConfigArgs) -> Result<()> {
    let total = (args.treasury_bps as u32)
        + (args.staker_bps as u32)
        + (args.creator_bps as u32)
        + (args.burn_bps as u32);
    require!(total == BPS_DENOMINATOR as u32, ErrorCode::InvalidSplitPercentage);

    let cfg = &mut ctx.accounts.revenue_config;
    cfg.admin = ctx.accounts.admin.key();
    cfg.treasury = ctx.accounts.treasury.key();
    cfg.stake_pool_vault = ctx.accounts.stake_pool_vault.key();
    cfg.creator_vault = ctx.accounts.creator_vault.key();
    cfg.token_mint = ctx.accounts.token_mint.key();
    cfg.treasury_bps = args.treasury_bps;
    cfg.staker_bps = args.staker_bps;
    cfg.creator_bps = args.creator_bps;
    cfg.burn_bps = args.burn_bps;
    cfg.bump = ctx.bumps.revenue_config;
    Ok(())
}
