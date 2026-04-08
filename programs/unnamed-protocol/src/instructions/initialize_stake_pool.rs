use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TokenInterface},
};

use crate::constants::*;
use crate::state::{LockConfig, StakePool};

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct InitStakePoolArgs {
    pub reward_rate: u64,
    pub lock_configs: [LockConfig; NUM_LOCK_TIERS],
}

#[derive(Accounts)]
pub struct InitializeStakePool<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        init,
        payer = admin,
        space = 8 + StakePool::INIT_SPACE,
        seeds = [SEED_STAKE_POOL],
        bump,
    )]
    pub stake_pool: Account<'info, StakePool>,

    pub token_mint: InterfaceAccount<'info, Mint>,

    /// Vault that holds staked tokens.
    #[account(
        init,
        payer = admin,
        associated_token::mint = token_mint,
        associated_token::authority = stake_pool,
        associated_token::token_program = token_program,
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,

    /// Vault that holds reward tokens for distribution.
    #[account(
        init,
        payer = admin,
        token::mint = token_mint,
        token::authority = stake_pool,
        token::token_program = token_program,
    )]
    pub reward_vault: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<InitializeStakePool>, args: InitStakePoolArgs) -> Result<()> {
    let pool = &mut ctx.accounts.stake_pool;
    pool.admin = ctx.accounts.admin.key();
    pool.token_mint = ctx.accounts.token_mint.key();
    pool.vault = ctx.accounts.vault.key();
    pool.reward_vault = ctx.accounts.reward_vault.key();
    pool.reward_rate = args.reward_rate;
    pool.total_staked = 0;
    pool.lock_configs = args.lock_configs;
    pool.paused = false;
    pool.bump = ctx.bumps.stake_pool;
    Ok(())
}
