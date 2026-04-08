use anchor_lang::prelude::*;

use crate::constants::*;
use crate::error::ErrorCode;
use crate::state::{LockConfig, StakePool};

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct UpdateStakePoolArgs {
    pub reward_rate: Option<u64>,
    pub lock_configs: Option<[LockConfig; NUM_LOCK_TIERS]>,
    pub paused: Option<bool>,
}

#[derive(Accounts)]
pub struct UpdateStakePool<'info> {
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [SEED_STAKE_POOL],
        bump = stake_pool.bump,
        has_one = admin @ ErrorCode::Unauthorized,
    )]
    pub stake_pool: Account<'info, StakePool>,
}

pub fn handler(ctx: Context<UpdateStakePool>, args: UpdateStakePoolArgs) -> Result<()> {
    let pool = &mut ctx.accounts.stake_pool;

    if let Some(rate) = args.reward_rate {
        pool.reward_rate = rate;
    }
    if let Some(configs) = args.lock_configs {
        pool.lock_configs = configs;
    }
    if let Some(paused) = args.paused {
        pool.paused = paused;
    }
    Ok(())
}
