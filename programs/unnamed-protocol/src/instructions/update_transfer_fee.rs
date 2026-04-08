use anchor_lang::prelude::*;
use anchor_lang::error::Error;
use anchor_spl::token_interface::{
    spl_token_2022::extension::transfer_fee::instruction as transfer_fee_ix,
    Mint, TokenInterface,
};

use crate::constants::*;
use crate::error::ErrorCode;
use crate::state::TokenConfig;

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct UpdateTransferFeeArgs {
    pub new_fee_bps: u16,
}

#[derive(Accounts)]
pub struct UpdateTransferFee<'info> {
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [SEED_TOKEN_CONFIG],
        bump = token_config.bump,
        has_one = admin @ ErrorCode::Unauthorized,
        has_one = mint,
    )]
    pub token_config: Account<'info, TokenConfig>,

    #[account(mut)]
    pub mint: InterfaceAccount<'info, Mint>,

    pub token_program: Interface<'info, TokenInterface>,
}

pub fn handler(ctx: Context<UpdateTransferFee>, args: UpdateTransferFeeArgs) -> Result<()> {
    require!(args.new_fee_bps <= 10_000, ErrorCode::InvalidFeeBps);

    let bump = ctx.accounts.token_config.bump;
    let signer_seeds: &[&[&[u8]]] = &[&[SEED_TOKEN_CONFIG, &[bump]]];

    let ix = transfer_fee_ix::set_transfer_fee(
        &ctx.accounts.token_program.key(),
        &ctx.accounts.mint.key(),
        &ctx.accounts.token_config.key(),
        &[],
        args.new_fee_bps,
        u64::MAX,
    )
    .map_err(Error::from)?;

    anchor_lang::solana_program::program::invoke_signed(
        &ix,
        &[
            ctx.accounts.mint.to_account_info(),
            ctx.accounts.token_config.to_account_info(),
        ],
        signer_seeds,
    )?;

    ctx.accounts.token_config.transfer_fee_bps = args.new_fee_bps;
    Ok(())
}
