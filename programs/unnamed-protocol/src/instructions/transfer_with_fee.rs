use anchor_lang::prelude::*;
use anchor_spl::token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked};

use crate::constants::TOKEN_DECIMALS;

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct TransferArgs {
    pub amount: u64,
}

#[derive(Accounts)]
pub struct TransferWithFee<'info> {
    pub authority: Signer<'info>,

    #[account(mut)]
    pub from: InterfaceAccount<'info, TokenAccount>,

    #[account(mut)]
    pub to: InterfaceAccount<'info, TokenAccount>,

    pub mint: InterfaceAccount<'info, Mint>,

    pub token_program: Interface<'info, TokenInterface>,
}

pub fn handler(ctx: Context<TransferWithFee>, args: TransferArgs) -> Result<()> {
    token_interface::transfer_checked(
        CpiContext::new(
            ctx.accounts.token_program.key(),
            TransferChecked {
                from: ctx.accounts.from.to_account_info(),
                mint: ctx.accounts.mint.to_account_info(),
                to: ctx.accounts.to.to_account_info(),
                authority: ctx.accounts.authority.to_account_info(),
            },
        ),
        args.amount,
        TOKEN_DECIMALS,
    )?;

    Ok(())
}
