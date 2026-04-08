use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct StakeAccount {
    pub owner: Pubkey,
    pub staked_amount: u64,
    pub lock_tier: u8,
    pub lock_start: i64,
    pub unlock_at: i64,
    pub last_claim_ts: i64,
    pub bump: u8,
}
