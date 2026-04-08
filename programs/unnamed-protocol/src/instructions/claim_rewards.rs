use anchor_lang::prelude::*;
use anchor_spl::token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked};

use crate::constants::*;
use crate::error::ErrorCode;
use crate::events::RewardsClaimed;
use crate::state::{StakeAccount, StakePool};

#[derive(Accounts)]
pub struct ClaimRewards<'info> {
    pub user: Signer<'info>,

    #[account(
        seeds = [SEED_STAKE_POOL],
        bump = stake_pool.bump,
    )]
    pub stake_pool: Account<'info, StakePool>,

    #[account(
        mut,
        seeds = [SEED_STAKE_ACCOUNT, user.key().as_ref()],
        bump = stake_account.bump,
        constraint = stake_account.owner == user.key() @ ErrorCode::Unauthorized,
    )]
    pub stake_account: Account<'info, StakeAccount>,

    #[account(mut, token::authority = user)]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(mut, address = stake_pool.reward_vault)]
    pub reward_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(address = stake_pool.token_mint)]
    pub token_mint: InterfaceAccount<'info, Mint>,

    pub token_program: Interface<'info, TokenInterface>,
}

pub fn handler(ctx: Context<ClaimRewards>) -> Result<()> {
    let pool = &ctx.accounts.stake_pool;
    let acct = &mut ctx.accounts.stake_account;
    let now = Clock::get()?.unix_timestamp;

    let time_elapsed = now
        .checked_sub(acct.last_claim_ts)
        .ok_or(ErrorCode::MathOverflow)? as u128;

    let lock_cfg = &pool.lock_configs[acct.lock_tier as usize];

    // rewards = staked * time * (rate * multiplier / BPS) / PRECISION
    let base = (acct.staked_amount as u128)
        .checked_mul(time_elapsed)
        .ok_or(ErrorCode::MathOverflow)?;

    let rate_adj = (pool.reward_rate as u128)
        .checked_mul(lock_cfg.multiplier_bps as u128)
        .ok_or(ErrorCode::MathOverflow)?
        / (BPS_DENOMINATOR as u128);

    let pending = base
        .checked_mul(rate_adj)
        .ok_or(ErrorCode::MathOverflow)?
        / REWARD_PRECISION;

    let pending = u64::try_from(pending).map_err(|_| ErrorCode::MathOverflow)?;
    require!(pending > 0, ErrorCode::NoRewardsAvailable);

    // Transfer rewards
    let bump = pool.bump;
    let signer_seeds: &[&[&[u8]]] = &[&[SEED_STAKE_POOL, &[bump]]];

    token_interface::transfer_checked(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.key(),
            TransferChecked {
                from: ctx.accounts.reward_vault.to_account_info(),
                mint: ctx.accounts.token_mint.to_account_info(),
                to: ctx.accounts.user_token_account.to_account_info(),
                authority: ctx.accounts.stake_pool.to_account_info(),
            },
            signer_seeds,
        ),
        pending,
        TOKEN_DECIMALS,
    )?;

    acct.last_claim_ts = now;

    emit!(RewardsClaimed {
        user: ctx.accounts.user.key(),
        amount: pending,
    });

    Ok(())
}
