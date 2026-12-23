use anchor_lang::prelude::*;

// PDA seed prefixes
#[constant]
pub const PROTOCOL_CONFIG_SEED: &[u8] = b"protocol_config";

#[constant]
pub const TASK_SEED: &[u8] = b"task";

#[constant]
pub const PROVIDER_SEED: &[u8] = b"provider";

#[constant]
pub const REQUEST_SEED: &[u8] = b"request";

#[constant]
pub const PARTICIPATION_SEED: &[u8] = b"participation";

// Protocol limits
#[constant]
pub const MIN_TASK_PROVIDERS: u32 = 2;

#[constant]
pub const MAX_TASK_DESCRIPTION_LEN: u32 = 100;

#[constant]
pub const MIN_REPUTATION: f64 = 0.0;

#[constant]
pub const MAX_REPUTATION: f64 = 100.0;

// Request phase durations in seconds, matching the Clock sysvar's i64 timestamps.
#[constant]
pub const DEFAULT_ACCEPTANCE_PERIOD: i64 = 60;

#[constant]
pub const DEFAULT_COMMIT_PERIOD: i64 = 60;

#[constant]
pub const DEFAULT_REVEAL_PERIOD: i64 = 60;

// Default protocol parameters
#[constant]
pub const DEFAULT_REPUTATION_ADJUSTMENT_FACTOR: f64 = 1.0;

#[constant]
pub const DEFAULT_BASELINE_REPUTATION: u64 = 10;

#[constant]
pub const DEFAULT_MINIMUM_STAKE: u64 = 50;

#[constant]
pub const DEFAULT_EXIT_REPUTATION_THRESHOLD_RATIO: f64 = 0.5;

#[constant]
pub const DEFAULT_SLASH_FRACTION: f32 = 0.10;

#[constant]
pub const DEFAULT_REPEAT_OFFENSE_COUNT: u32 = 3;

#[constant]
pub const DEFAULT_REPEAT_OFFENSE_WINDOW: u32 = 10;
