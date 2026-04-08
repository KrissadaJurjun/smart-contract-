use anchor_lang::prelude::*;

use crate::constants::*;
use crate::error::ErrorCode;
use crate::state::RevenueConfig;

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct UpdateRevenueConfigArgs {
    pub treasury_bps: Option<u16>,
    pub staker_bps: Option<u16>,
    pub creator_bps: Option<u16>,
    pub burn_bps: Option<u16>,
}

#[derive(Accounts)]
pub struct UpdateRevenueConfig<'info> {
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [SEED_REVENUE_CONFIG],
        bump = revenue_config.bump,
        has_one = admin @ ErrorCode::Unauthorized,
    )]
    pub revenue_config: Account<'info, RevenueConfig>,
}

pub fn handler(ctx: Context<UpdateRevenueConfig>, args: UpdateRevenueConfigArgs) -> Result<()> {
    let cfg = &mut ctx.accounts.revenue_config;

    if let Some(v) = args.treasury_bps {
        cfg.treasury_bps = v;
    }
    if let Some(v) = args.staker_bps {
        cfg.staker_bps = v;
    }
    if let Some(v) = args.creator_bps {
        cfg.creator_bps = v;
    }
    if let Some(v) = args.burn_bps {
        cfg.burn_bps = v;
    }

    let total = (cfg.treasury_bps as u32)
        + (cfg.staker_bps as u32)
        + (cfg.creator_bps as u32)
        + (cfg.burn_bps as u32);
    require!(total == BPS_DENOMINATOR as u32, ErrorCode::InvalidSplitPercentage);

    Ok(())
}
