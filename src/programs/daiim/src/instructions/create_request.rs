use anchor_lang::prelude::*;

use crate::error::ErrorCode;

#[derive(Accounts)]
pub struct CreateRequest {}

pub fn handle_create_request(
    _ctx: Context<CreateRequest>,
    _request_id: u32,
    _input: f64,
    _payment: u64,
) -> Result<()> {
    err!(ErrorCode::NotImplemented)
}
