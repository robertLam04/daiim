use anchor_lang::prelude::*;

use crate::{
    error::ErrorCode,
    state::{Category, EvaluationMetric},
};

#[derive(Accounts)]
pub struct CreateTask {}

pub fn handle_create_task(
    _ctx: Context<CreateTask>,
    _task_id: u32,
    _description: String,
    _category: Category,
    _evaluation_metric: EvaluationMetric,
    _min_providers: u32,
    _max_providers: u32,
) -> Result<()> {
    err!(ErrorCode::NotImplemented)
}
