use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct RevenueConfig {
    pub admin: Pubkey,
    pub treasury: Pubkey,
    pub stake_pool_vault: Pubkey,
    pub creator_vault: Pubkey,
    pub token_mint: Pubkey,
    pub treasury_bps: u16,
    pub staker_bps: u16,
    pub creator_bps: u16,
    pub burn_bps: u16,
    pub bump: u8,
}
