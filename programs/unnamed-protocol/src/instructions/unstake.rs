use anchor_lang::prelude::*;
use anchor_spl::token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked};

use crate::constants::*;
use crate::error::ErrorCode;
use crate::events::Unstaked;
use crate::state::{StakeAccount, StakePool};

#[derive(Accounts)]
pub struct Unstake<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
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

    #[account(mut, address = stake_pool.vault)]
    pub vault: InterfaceAccount<'info, TokenAccount>,

    #[account(address = stake_pool.token_mint)]
    pub token_mint: InterfaceAccount<'info, Mint>,

    pub token_program: Interface<'info, TokenInterface>,
}

pub fn handler(ctx: Context<Unstake>) -> Result<()> {
    let acct = &ctx.accounts.stake_account;
    let now = Clock::get()?.unix_timestamp;

    require!(now >= acct.unlock_at, ErrorCode::LockActive);

    let amount = acct.staked_amount;
    require!(amount > 0, ErrorCode::ZeroStakeAmount);

    // Transfer staked tokens back to user (PDA signs)
    let bump = ctx.accounts.stake_pool.bump;
    let signer_seeds: &[&[&[u8]]] = &[&[SEED_STAKE_POOL, &[bump]]];

    token_interface::transfer_checked(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.key(),
            TransferChecked {
                from: ctx.accounts.vault.to_account_info(),
                mint: ctx.accounts.token_mint.to_account_info(),
                to: ctx.accounts.user_token_account.to_account_info(),
                authority: ctx.accounts.stake_pool.to_account_info(),
            },
            signer_seeds,
        ),
        amount,
        TOKEN_DECIMALS,
    )?;

    // Update state
    let pool = &mut ctx.accounts.stake_pool;
    pool.total_staked = pool
        .total_staked
        .checked_sub(amount)
        .ok_or(ErrorCode::MathOverflow)?;

    let acct = &mut ctx.accounts.stake_account;
    acct.staked_amount = 0;

    emit!(Unstaked {
        user: ctx.accounts.user.key(),
        amount,
    });

    Ok(())
}
