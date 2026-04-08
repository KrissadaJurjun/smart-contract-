use anchor_lang::prelude::*;

use crate::constants::*;
use crate::cpi::mpl_core::create_collection_cpi;
use crate::state::{MintConfig, TierConfig};

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct InitMintConfigArgs {
    pub tiers: [TierConfig; NUM_TIERS],
    pub collection_name: String,
    pub collection_uri: String,
}

#[derive(Accounts)]
pub struct InitializeMintConfig<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        init,
        payer = admin,
        space = 8 + MintConfig::INIT_SPACE,
        seeds = [SEED_MINT_CONFIG],
        bump,
    )]
    pub mint_config: Account<'info, MintConfig>,

    /// New keypair for the Metaplex Core collection.
    #[account(mut)]
    pub collection: Signer<'info>,

    /// $RICH mint treasury that receives mint payments.
    /// CHECK: validated by the caller; stored in config.
    pub treasury: UncheckedAccount<'info>,

    /// $RICH Token-2022 mint.
    /// CHECK: stored in config.
    pub token_mint: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<InitializeMintConfig>, args: InitMintConfigArgs) -> Result<()> {
    let mint_config = &mut ctx.accounts.mint_config;
    let bump = ctx.bumps.mint_config;

    // CPI to Metaplex Core: create collection owned by mint_config PDA
    create_collection_cpi(
        &ctx.accounts.collection.to_account_info(),
        &mint_config.to_account_info(),
        &ctx.accounts.admin.to_account_info(),
        &ctx.accounts.system_program.to_account_info(),
        &args.collection_name,
        &args.collection_uri,
        &[&[SEED_MINT_CONFIG, &[bump]]],
    )?;

    mint_config.admin = ctx.accounts.admin.key();
    mint_config.collection = ctx.accounts.collection.key();
    mint_config.treasury = ctx.accounts.treasury.key();
    mint_config.token_mint = ctx.accounts.token_mint.key();
    mint_config.tiers = args.tiers;
    mint_config.total_minted = 0;
    mint_config.paused = false;
    mint_config.bump = bump;

    Ok(())
}
