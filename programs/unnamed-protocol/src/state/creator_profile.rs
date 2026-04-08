use anchor_lang::prelude::*;
use crate::constants::NUM_TIERS;

#[account]
#[derive(InitSpace)]
pub struct CreatorProfile {
    pub owner: Pubkey,
    pub total_mints: u64,
    pub tier_counts: [u32; NUM_TIERS],
    pub total_spent: u64,
    pub first_mint_ts: i64,
    pub bump: u8,
}
