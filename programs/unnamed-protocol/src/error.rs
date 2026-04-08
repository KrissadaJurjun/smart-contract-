use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    // ── General ────────────────────────────────────────────────────────────────
    #[msg("Unauthorized: signer is not the admin")]
    Unauthorized,
    #[msg("Arithmetic overflow")]
    MathOverflow,

    // ── Token ──────────────────────────────────────────────────────────────────
    #[msg("Insufficient token balance")]
    InsufficientFunds,
    #[msg("Transfer fee basis points must be <= 10 000")]
    InvalidFeeBps,

    // ── NFT Minting ────────────────────────────────────────────────────────────
    #[msg("Invalid tier index (must be 0–3)")]
    InvalidTier,
    #[msg("Minting is currently paused")]
    MintPaused,
    #[msg("Tier supply exhausted")]
    SupplyExhausted,

    // ── Staking ────────────────────────────────────────────────────────────────
    #[msg("Staking is currently paused")]
    StakingPaused,
    #[msg("Stake amount must be greater than zero")]
    ZeroStakeAmount,
    #[msg("Tokens are still locked")]
    LockActive,
    #[msg("No rewards available to claim")]
    NoRewardsAvailable,
    #[msg("Invalid lock tier index")]
    InvalidLockTier,

    // ── Revenue ────────────────────────────────────────────────────────────────
    #[msg("Revenue split percentages must sum to 10 000 bps")]
    InvalidSplitPercentage,
    #[msg("No royalty available to claim")]
    NoRoyaltyAvailable,
    #[msg("Distribution amount exceeds available balance")]
    InsufficientDistributionBalance,
}
