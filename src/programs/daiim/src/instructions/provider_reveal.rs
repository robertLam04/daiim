use anchor_lang::prelude::*;

use crate::error::ErrorCode;

#[derive(Accounts)]
pub struct ProviderReveal {}

pub fn handle_provider_reveal(
    _ctx: Context<ProviderReveal>,
    _prediction: f64,
    _salt: [u8; 32],
) -> Result<()> {
    err!(ErrorCode::NotImplemented)
}
