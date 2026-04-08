pub mod constants;
pub mod cpi;
pub mod error;
pub mod events;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;

declare_id!("4LLopw2GS5Q4seW8Ug5FAqYyySeyGKNmgFE4Q8ZZNQ9H");

#[program]
pub mod unnamed_protocol {
    use super::*;

    // ── Token-2022 ($RICH) ─────────────────────────────────────────────────
    pub fn initialize_token(
        ctx: Context<InitializeToken>,
        args: InitializeTokenArgs,
    ) -> Result<()> {
        instructions::initialize_token::handler(ctx, args)
    }

    pub fn transfer_with_fee(
        ctx: Context<TransferWithFee>,
        args: TransferArgs,
    ) -> Result<()> {
        instructions::transfer_with_fee::handler(ctx, args)
    }

    pub fn update_transfer_fee(
        ctx: Context<UpdateTransferFee>,
        args: UpdateTransferFeeArgs,
    ) -> Result<()> {
        instructions::update_transfer_fee::handler(ctx, args)
    }

    // ── NFT Minting (Metaplex Core) ────────────────────────────────────────
    pub fn initialize_mint_config(
        ctx: Context<InitializeMintConfig>,
        args: InitMintConfigArgs,
    ) -> Result<()> {
        instructions::initialize_mint_config::handler(ctx, args)
    }

    pub fn mint_prompt_nft(
        ctx: Context<MintPromptNft>,
        args: MintPromptNftArgs,
    ) -> Result<()> {
        instructions::mint_prompt_nft::handler(ctx, args)
    }

    pub fn update_mint_config(
        ctx: Context<UpdateMintConfig>,
        args: UpdateMintConfigArgs,
    ) -> Result<()> {
        instructions::update_mint_config::handler(ctx, args)
    }

    // ── Staking ────────────────────────────────────────────────────────────
    pub fn initialize_stake_pool(
        ctx: Context<InitializeStakePool>,
        args: InitStakePoolArgs,
    ) -> Result<()> {
        instructions::initialize_stake_pool::handler(ctx, args)
    }

    pub fn stake(ctx: Context<Stake>, args: StakeArgs) -> Result<()> {
        instructions::stake::handler(ctx, args)
    }

    pub fn unstake(ctx: Context<Unstake>) -> Result<()> {
        instructions::unstake::handler(ctx)
    }

    pub fn claim_rewards(ctx: Context<ClaimRewards>) -> Result<()> {
        instructions::claim_rewards::handler(ctx)
    }

    pub fn update_stake_pool(
        ctx: Context<UpdateStakePool>,
        args: UpdateStakePoolArgs,
    ) -> Result<()> {
        instructions::update_stake_pool::handler(ctx, args)
    }

    // ── Revenue & Royalties ────────────────────────────────────────────────
    pub fn initialize_revenue_config(
        ctx: Context<InitializeRevenueConfig>,
        args: InitRevenueConfigArgs,
    ) -> Result<()> {
        instructions::initialize_revenue_config::handler(ctx, args)
    }

    pub fn distribute_revenue(
        ctx: Context<DistributeRevenue>,
        args: DistributeRevenueArgs,
    ) -> Result<()> {
        instructions::distribute_revenue::handler(ctx, args)
    }

    pub fn claim_creator_royalty(ctx: Context<ClaimCreatorRoyalty>) -> Result<()> {
        instructions::claim_creator_royalty::handler(ctx)
    }

    pub fn update_revenue_config(
        ctx: Context<UpdateRevenueConfig>,
        args: UpdateRevenueConfigArgs,
    ) -> Result<()> {
        instructions::update_revenue_config::handler(ctx, args)
    }
}
