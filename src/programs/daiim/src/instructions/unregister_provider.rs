use anchor_lang::prelude::*;

use crate::error::ErrorCode;

#[derive(Accounts)]
pub struct UnregisterProvider {}

pub fn handle_unregister_provider(_ctx: Context<UnregisterProvider>) -> Result<()> {
    err!(ErrorCode::NotImplemented)
}
