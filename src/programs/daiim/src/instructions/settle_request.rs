use anchor_lang::prelude::*;

use crate::error::ErrorCode;

#[derive(Accounts)]
pub struct SettleRequest {}

pub fn handle_settle_request(_ctx: Context<SettleRequest>) -> Result<()> {
    err!(ErrorCode::NotImplemented)
}
