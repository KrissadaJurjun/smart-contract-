use anchor_lang::prelude::*;
use crate::constants::NUM_TIERS;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, InitSpace, Debug)]
pub struct TierConfig {
    pub price: u64,
    pub max_supply: u32,
    pub minted: u32,
}

#[account]
#[derive(InitSpace)]
pub struct MintConfig {
    pub admin: Pubkey,
    pub collection: Pubkey,
    pub treasury: Pubkey,
    pub token_mint: Pubkey,
    pub tiers: [TierConfig; NUM_TIERS],
    pub total_minted: u64,
    pub paused: bool,
    pub bump: u8,
}
