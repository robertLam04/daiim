use anchor_lang::prelude::*;

use crate::{constants::*, error::ErrorCode, state::ProtocolConfig};

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Default)]
pub struct UpdateConfigParams {
    pub acceptance_period: Option<i64>,
    pub commit_period: Option<i64>,
    pub reveal_period: Option<i64>,
    pub reputation_adjustment_factor: Option<f64>,
    pub baseline_reputation: Option<u64>,
    pub minimum_stake: Option<u64>,
    pub exit_reputation_threshold_ratio: Option<f64>,
    pub slash_fraction: Option<f32>,
    pub repeat_offense_count: Option<u32>,
    pub repeat_offense_window: Option<u32>,
}

#[derive(Accounts)]
pub struct UpdateConfig<'info> {
    /// The authorized protocol configuration administrator.
    pub authority: Signer<'info>,

    /// The initialized global configuration PDA whose parameters will be updated.
    #[account(
        mut,
        seeds = [PROTOCOL_CONFIG_SEED],
        bump = config.bump,
        has_one = authority @ ErrorCode::Unauthorized
    )]
    pub config: Account<'info, ProtocolConfig>,
}

pub fn handle_update_config(ctx: Context<UpdateConfig>, params: UpdateConfigParams) -> Result<()> {
    let config = &mut ctx.accounts.config;
    let acceptance_period = params.acceptance_period.unwrap_or(config.acceptance_period);
    let commit_period = params.commit_period.unwrap_or(config.commit_period);
    let reveal_period = params.reveal_period.unwrap_or(config.reveal_period);
    let reputation_adjustment_factor = params.reputation_adjustment_factor.unwrap_or(config.reputation_adjustment_factor);
    let baseline_reputation = params.baseline_reputation.unwrap_or(config.baseline_reputation);
    let minimum_stake = params.minimum_stake.unwrap_or(config.minimum_stake);
    let exit_reputation_threshold_ratio = params.exit_reputation_threshold_ratio.unwrap_or(config.exit_reputation_threshold_ratio);
    let slash_fraction = params.slash_fraction.unwrap_or(config.slash_fraction);
    let repeat_offense_count = params.repeat_offense_count.unwrap_or(config.repeat_offense_count);
    let repeat_offense_window = params.repeat_offense_window.unwrap_or(config.repeat_offense_window);

    require!(
        acceptance_period > 0 && commit_period > 0 && reveal_period > 0,
        ErrorCode::InvalidPhaseDuration
    );
    require!(
        Clock::get()?
            .unix_timestamp
            .checked_add(acceptance_period)
            .and_then(|deadline| deadline.checked_add(commit_period))
            .and_then(|deadline| deadline.checked_add(reveal_period))
            .is_some(),
        ErrorCode::InvalidPhaseDuration
    );
    require!(
        reputation_adjustment_factor.is_finite() && reputation_adjustment_factor >= 0.0,
        ErrorCode::InvalidParameter
    );
    require!(
        (MIN_REPUTATION as u64 + 1..=MAX_REPUTATION as u64).contains(&baseline_reputation),
        ErrorCode::InvalidBaselineReputation
    );
    require!(
        (0.0..=1.0).contains(&exit_reputation_threshold_ratio)
            && (0.0..=1.0).contains(&slash_fraction),
        ErrorCode::InvalidRatio
    );
    require!(
        repeat_offense_count > 0 && repeat_offense_count <= repeat_offense_window,
        ErrorCode::InvalidRepeatOffenseSettings
    );

    config.acceptance_period = acceptance_period;
    config.commit_period = commit_period;
    config.reveal_period = reveal_period;
    config.reputation_adjustment_factor = reputation_adjustment_factor;
    config.baseline_reputation = baseline_reputation;
    config.minimum_stake = minimum_stake;
    config.exit_reputation_threshold_ratio = exit_reputation_threshold_ratio;
    config.slash_fraction = slash_fraction;
    config.repeat_offense_count = repeat_offense_count;
    config.repeat_offense_window = repeat_offense_window;

    Ok(())
}
