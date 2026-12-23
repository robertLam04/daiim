pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use instructions::*;
pub use state::*;

declare_id!("CzVgHcqvCLeMZzvj9w2kkCvwLuyBzqA1ruN8q1VqMETk");

#[program]
pub mod daiim {
    use super::*;

    pub fn initialize_config(ctx: Context<InitializeConfig>) -> Result<()> {
        instructions::initialize_config::handle_initialize_config(ctx)
    }

    pub fn update_config(ctx: Context<UpdateConfig>, params: UpdateConfigParams) -> Result<()> {
        instructions::update_config::handle_update_config(ctx, params)
    }

    pub fn create_task(
        ctx: Context<CreateTask>,
        task_id: u32,
        description: String,
        category: Category,
        evaluation_metric: EvaluationMetric,
        min_providers: u32,
        max_providers: u32,
    ) -> Result<()> {
        instructions::create_task::handle_create_task(
            ctx,
            task_id,
            description,
            category,
            evaluation_metric,
            min_providers,
            max_providers,
        )
    }

    pub fn register_provider(ctx: Context<RegisterProvider>) -> Result<()> {
        instructions::register_provider::handle_register_provider(ctx)
    }

    pub fn unregister_provider(ctx: Context<UnregisterProvider>) -> Result<()> {
        instructions::unregister_provider::handle_unregister_provider(ctx)
    }

    pub fn create_request(
        ctx: Context<CreateRequest>,
        request_id: u32,
        input: f64,
        payment: u64,
    ) -> Result<()> {
        instructions::create_request::handle_create_request(ctx, request_id, input, payment)
    }

    pub fn provider_accept(ctx: Context<ProviderAccept>) -> Result<()> {
        instructions::provider_accept::handle_provider_accept(ctx)
    }

    pub fn provider_commit(ctx: Context<ProviderCommit>, commitment: [u8; 32]) -> Result<()> {
        instructions::provider_commit::handle_provider_commit(ctx, commitment)
    }

    pub fn provider_reveal(
        ctx: Context<ProviderReveal>,
        prediction: f64,
        salt: [u8; 32],
    ) -> Result<()> {
        instructions::provider_reveal::handle_provider_reveal(ctx, prediction, salt)
    }

    pub fn advance_request(ctx: Context<AdvanceRequest>) -> Result<()> {
        instructions::advance_request::handle_advance_request(ctx)
    }

    pub fn settle_request(ctx: Context<SettleRequest>) -> Result<()> {
        instructions::settle_request::handle_settle_request(ctx)
    }
}
