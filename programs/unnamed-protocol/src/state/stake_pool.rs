use anchor_lang::prelude::*;
use crate::constants::NUM_LOCK_TIERS;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, InitSpace, Debug)]
pub struct LockConfig {
    /// Lock duration in seconds (0 = no lock).
    pub duration: i64,
    /// Reward multiplier in basis points (10_000 = 1×).
    pub multiplier_bps: u16,
}

#[account]
#[derive(InitSpace)]
pub struct StakePool {
    pub admin: Pubkey,
    pub token_mint: Pubkey,
    pub vault: Pubkey,
    pub reward_vault: Pubkey,
    /// Reward tokens per second per staked token, scaled by REWARD_PRECISION.
    pub reward_rate: u64,
    pub total_staked: u64,
    pub lock_configs: [LockConfig; NUM_LOCK_TIERS],
    pub paused: bool,
    pub bump: u8,
}
