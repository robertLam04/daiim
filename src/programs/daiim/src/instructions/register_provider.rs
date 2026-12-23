use anchor_lang::prelude::*;

use crate::error::ErrorCode;

#[derive(Accounts)]
pub struct RegisterProvider {}

pub fn handle_register_provider(_ctx: Context<RegisterProvider>) -> Result<()> {
    err!(ErrorCode::NotImplemented)
}
