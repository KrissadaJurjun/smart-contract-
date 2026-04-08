use anchor_lang::prelude::*;

#[event]
pub struct TokenInitialized {
    pub mint: Pubkey,
    pub admin: Pubkey,
    pub supply: u64,
    pub transfer_fee_bps: u16,
}

#[event]
pub struct NftMinted {
    pub creator: Pubkey,
    pub asset: Pubkey,
    pub tier: u8,
    pub price: u64,
    pub timestamp: i64,
}

#[event]
pub struct Staked {
    pub user: Pubkey,
    pub amount: u64,
    pub lock_tier: u8,
    pub unlock_at: i64,
}

#[event]
pub struct Unstaked {
    pub user: Pubkey,
    pub amount: u64,
}

#[event]
pub struct RewardsClaimed {
    pub user: Pubkey,
    pub amount: u64,
}

#[event]
pub struct RevenueDistributed {
    pub amount: u64,
    pub treasury_share: u64,
    pub staker_share: u64,
    pub burn_share: u64,
    pub creator_share: u64,
}

#[event]
pub struct RoyaltyClaimed {
    pub creator: Pubkey,
    pub amount: u64,
}
