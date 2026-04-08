use anchor_lang::prelude::*;

use crate::constants::*;
use crate::error::ErrorCode;
use crate::state::{MintConfig, TierConfig};

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct UpdateMintConfigArgs {
    pub tiers: Option<[TierConfig; NUM_TIERS]>,
    pub paused: Option<bool>,
    pub treasury: Option<Pubkey>,
}

#[derive(Accounts)]
pub struct UpdateMintConfig<'info> {
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [SEED_MINT_CONFIG],
        bump = mint_config.bump,
        has_one = admin @ ErrorCode::Unauthorized,
    )]
    pub mint_config: Account<'info, MintConfig>,
}

pub fn handler(ctx: Context<UpdateMintConfig>, args: UpdateMintConfigArgs) -> Result<()> {
    let config = &mut ctx.accounts.mint_config;

    if let Some(tiers) = args.tiers {
        config.tiers = tiers;
    }
    if let Some(paused) = args.paused {
        config.paused = paused;
    }
    if let Some(treasury) = args.treasury {
        config.treasury = treasury;
    }
    Ok(())
}
