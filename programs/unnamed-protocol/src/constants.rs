use anchor_lang::prelude::*;

// ── PDA Seeds ──────────────────────────────────────────────────────────────────
pub const SEED_TOKEN_CONFIG: &[u8] = b"token_config";
pub const SEED_MINT_CONFIG: &[u8] = b"mint_config";
pub const SEED_CREATOR_PROFILE: &[u8] = b"creator_profile";
pub const SEED_STAKE_POOL: &[u8] = b"stake_pool";
pub const SEED_STAKE_ACCOUNT: &[u8] = b"stake_account";
pub const SEED_REVENUE_CONFIG: &[u8] = b"revenue_config";
pub const SEED_CREATOR_ROYALTY: &[u8] = b"creator_royalty";

// ── Token-2022 ($RICH) ────────────────────────────────────────────────────────
pub const TOKEN_DECIMALS: u8 = 9;
pub const TOTAL_SUPPLY: u64 = 1_000_000_000 * 10u64.pow(TOKEN_DECIMALS as u32); // 1B tokens
pub const INITIAL_TRANSFER_FEE_BPS: u16 = 100; // 1%

// ── NFT Tier Defaults ──────────────────────────────────────────────────────────
pub const NUM_TIERS: usize = 4;
pub const DEFAULT_TIER_PRICES: [u64; NUM_TIERS] = [
    100 * 10u64.pow(TOKEN_DECIMALS as u32),   // Bronze  – 100 $RICH
    500 * 10u64.pow(TOKEN_DECIMALS as u32),   // Silver  – 500 $RICH
    2_000 * 10u64.pow(TOKEN_DECIMALS as u32), // Gold    – 2,000 $RICH
    10_000 * 10u64.pow(TOKEN_DECIMALS as u32),// Diamond – 10,000 $RICH
];
pub const DEFAULT_TIER_SUPPLY: [u32; NUM_TIERS] = [10_000, 5_000, 2_000, 500];

// ── Staking ────────────────────────────────────────────────────────────────────
pub const NUM_LOCK_TIERS: usize = 4;
pub const DEFAULT_LOCK_DURATIONS: [i64; NUM_LOCK_TIERS] = [
    0,           // No lock
    30 * 86_400, // 30 days
    90 * 86_400, // 90 days
    180 * 86_400,// 180 days
];
pub const DEFAULT_LOCK_MULTIPLIERS_BPS: [u16; NUM_LOCK_TIERS] = [
    10_000, // 1.0×
    15_000, // 1.5×
    20_000, // 2.0×
    30_000, // 3.0×
];

// ── Reward Math ────────────────────────────────────────────────────────────────
pub const REWARD_PRECISION: u128 = 1_000_000_000; // 1e9
pub const BPS_DENOMINATOR: u64 = 10_000;

// ── Metaplex Core ──────────────────────────────────────────────────────────────
#[constant]
pub const MPL_CORE_PROGRAM_ID: Pubkey =
    pubkey!("CoREENxT6tW1HoK8ypY1SxRMZTcVPm7R94rH4PZNhX7d");
