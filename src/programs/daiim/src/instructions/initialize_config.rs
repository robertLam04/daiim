use anchor_lang::prelude::*;

use crate::{constants::*, error::ErrorCode, program::Daiim, state::ProtocolConfig};

#[derive(Accounts)]
pub struct InitializeConfig<'info> {
    /// Pays for initialization and becomes the protocol config authority.
    #[account(mut)]
    pub authority: Signer<'info>,

    /// daiim program public address, executable flag and ref to program data account. Required to verify that the supplied ProgramData account belongs to the daiim program.
    #[account(
        constraint = program.programdata_address()? == Some(program_data.key()) @ ErrorCode::Unauthorized
    )]
    pub program: Program<'info, Daiim>,

    /// Compiled daiim program bytecode, deployment slot and upgrade authority address. Required to confirm the signer is the program's upgrade authority.
    #[account(
        constraint = program_data.upgrade_authority_address == Some(authority.key()) @ ErrorCode::Unauthorized
    )]
    pub program_data: Account<'info, ProgramData>,

    /// The PDA storing the global protocol parameters. Initialized with this instruction.
    #[account(
        init,
        payer = authority,
        space = 8 + ProtocolConfig::INIT_SPACE,
        seeds = [PROTOCOL_CONFIG_SEED],
        bump
    )]
    pub config: Account<'info, ProtocolConfig>,

    /// Required to create and allocates storage for the newly created PDA.
    pub system_program: Program<'info, System>,
}

pub fn handle_initialize_config(ctx: Context<InitializeConfig>) -> Result<()> {
    let config = &mut ctx.accounts.config;
    config.authority = ctx.accounts.authority.key();
    config.acceptance_period = DEFAULT_ACCEPTANCE_PERIOD;
    config.commit_period = DEFAULT_COMMIT_PERIOD;
    config.reveal_period = DEFAULT_REVEAL_PERIOD;
    config.reputation_adjustment_factor = DEFAULT_REPUTATION_ADJUSTMENT_FACTOR;
    config.baseline_reputation = DEFAULT_BASELINE_REPUTATION;
    config.minimum_stake = DEFAULT_MINIMUM_STAKE;
    config.exit_reputation_threshold_ratio = DEFAULT_EXIT_REPUTATION_THRESHOLD_RATIO;
    config.slash_fraction = DEFAULT_SLASH_FRACTION;
    config.repeat_offense_count = DEFAULT_REPEAT_OFFENSE_COUNT;
    config.repeat_offense_window = DEFAULT_REPEAT_OFFENSE_WINDOW;
    config.bump = ctx.bumps.config;

    Ok(())
}
