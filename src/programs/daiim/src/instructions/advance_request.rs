use anchor_lang::prelude::*;

use crate::error::ErrorCode;

#[derive(Accounts)]
pub struct AdvanceRequest {}

pub fn handle_advance_request(_ctx: Context<AdvanceRequest>) -> Result<()> {
    err!(ErrorCode::NotImplemented)
}
