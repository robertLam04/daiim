use anchor_lang::prelude::*;

use crate::error::ErrorCode;

#[derive(Accounts)]
pub struct ProviderAccept {}

pub fn handle_provider_accept(_ctx: Context<ProviderAccept>) -> Result<()> {
    err!(ErrorCode::NotImplemented)
}
