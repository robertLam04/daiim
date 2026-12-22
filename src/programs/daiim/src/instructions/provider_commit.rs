use anchor_lang::prelude::*;

use crate::error::ErrorCode;

#[derive(Accounts)]
pub struct ProviderCommit {}

pub fn handle_provider_commit(_ctx: Context<ProviderCommit>, _commitment: [u8; 32]) -> Result<()> {
    err!(ErrorCode::NotImplemented)
}
