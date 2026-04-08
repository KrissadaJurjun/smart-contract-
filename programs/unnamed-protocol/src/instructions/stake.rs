use anchor_lang::prelude::*;
use anchor_spl::token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked};

use crate::constants::*;
use crate::error::ErrorCode;
use crate::events::Staked;
use crate::state::{StakeAccount, StakePool};

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct StakeArgs {
    pub amount: u64,
    pub lock_tier: u8,
}

#[derive(Accounts)]
pub struct Stake<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [SEED_STAKE_POOL],
        bump = stake_pool.bump,
    )]
    pub stake_pool: Account<'info, StakePool>,

    #[account(
        init_if_needed,
        payer = user,
        space = 8 + StakeAccount::INIT_SPACE,
        seeds = [SEED_STAKE_ACCOUNT, user.key().as_ref()],
        bump,
    )]
    pub stake_account: Account<'info, StakeAccount>,

    #[account(mut, token::authority = user)]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(mut, address = stake_pool.vault)]
    pub vault: InterfaceAccount<'info, TokenAccount>,

    #[account(address = stake_pool.token_mint)]
    pub token_mint: InterfaceAccount<'info, Mint>,

    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<Stake>, args: StakeArgs) -> Result<()> {
    let pool = &mut ctx.accounts.stake_pool;
    let acct = &mut ctx.accounts.stake_account;

    require!(!pool.paused, ErrorCode::StakingPaused);
    require!(args.amount > 0, ErrorCode::ZeroStakeAmount);
    require!(
        (args.lock_tier as usize) < NUM_LOCK_TIERS,
        ErrorCode::InvalidLockTier
    );

    let now = Clock::get()?.unix_timestamp;
    let lock_duration = pool.lock_configs[args.lock_tier as usize].duration;
    let unlock_at = now
        .checked_add(lock_duration)
        .ok_or(ErrorCode::MathOverflow)?;

    // Transfer tokens from user to vault
    token_interface::transfer_checked(
        CpiContext::new(
            ctx.accounts.token_program.key(),
            TransferChecked {
                from: ctx.accounts.user_token_account.to_account_info(),
                mint: ctx.accounts.token_mint.to_account_info(),
                to: ctx.accounts.vault.to_account_info(),
                authority: ctx.accounts.user.to_account_info(),
            },
        ),
        args.amount,
        TOKEN_DECIMALS,
    )?;

    // Initialize or update stake account
    if acct.staked_amount == 0 {
        acct.owner = ctx.accounts.user.key();
        acct.bump = ctx.bumps.stake_account;
        acct.last_claim_ts = now;
    }

    acct.staked_amount = acct
        .staked_amount
        .checked_add(args.amount)
        .ok_or(ErrorCode::MathOverflow)?;
    acct.lock_tier = args.lock_tier;
    acct.lock_start = now;
    acct.unlock_at = unlock_at;

    pool.total_staked = pool
        .total_staked
        .checked_add(args.amount)
        .ok_or(ErrorCode::MathOverflow)?;

    emit!(Staked {
        user: ctx.accounts.user.key(),
        amount: args.amount,
        lock_tier: args.lock_tier,
        unlock_at,
    });

    Ok(())
}
