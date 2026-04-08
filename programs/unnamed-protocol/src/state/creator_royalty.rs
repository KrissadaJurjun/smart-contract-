use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct CreatorRoyalty {
    pub creator: Pubkey,
    pub earned: u64,
    pub claimed: u64,
    pub bump: u8,
}
