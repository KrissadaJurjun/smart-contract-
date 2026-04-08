use anchor_lang::prelude::*;
use anchor_spl::token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked};

use crate::constants::*;
use crate::error::ErrorCode;
use crate::events::RoyaltyClaimed;
use crate::state::{CreatorRoyalty, RevenueConfig};

#[derive(Accounts)]
pub struct ClaimCreatorRoyalty<'info> {
    pub creator: Signer<'info>,

    #[account(
        seeds = [SEED_REVENUE_CONFIG],
        bump = revenue_config.bump,
    )]
    pub revenue_config: Account<'info, RevenueConfig>,

    #[account(
        mut,
        seeds = [SEED_CREATOR_ROYALTY, creator.key().as_ref()],
        bump = creator_royalty.bump,
        has_one = creator @ ErrorCode::Unauthorized,
    )]
    pub creator_royalty: Account<'info, CreatorRoyalty>,

    /// Creator royalty vault — owned by revenue_config PDA.
    #[account(mut, address = revenue_config.creator_vault)]
    pub creator_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(mut, token::authority = creator)]
    pub creator_token_account: InterfaceAccount<'info, TokenAccount>,

    #[account(address = revenue_config.token_mint)]
    pub token_mint: InterfaceAccount<'info, Mint>,

    pub token_program: Interface<'info, TokenInterface>,
}

pub fn handler(ctx: Context<ClaimCreatorRoyalty>) -> Result<()> {
    let royalty = &mut ctx.accounts.creator_royalty;
    let claimable = royalty
        .earned
        .checked_sub(royalty.claimed)
        .ok_or(ErrorCode::MathOverflow)?;

    require!(claimable > 0, ErrorCode::NoRoyaltyAvailable);

    let bump = ctx.accounts.revenue_config.bump;
    let signer_seeds: &[&[&[u8]]] = &[&[SEED_REVENUE_CONFIG, &[bump]]];

    token_interface::transfer_checked(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.key(),
            TransferChecked {
                from: ctx.accounts.creator_vault.to_account_info(),
                mint: ctx.accounts.token_mint.to_account_info(),
                to: ctx.accounts.creator_token_account.to_account_info(),
                authority: ctx.accounts.revenue_config.to_account_info(),
            },
            signer_seeds,
        ),
        claimable,
        TOKEN_DECIMALS,
    )?;

    royalty.claimed = royalty.earned;

    emit!(RoyaltyClaimed {
        creator: ctx.accounts.creator.key(),
        amount: claimable,
    });

    Ok(())
}
