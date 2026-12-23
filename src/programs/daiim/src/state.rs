use crate::constants::MAX_TASK_DESCRIPTION_LEN;
use anchor_lang::prelude::*;

#[derive(AnchorSerialize, AnchorDeserialize, InitSpace, Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestStatus {
    Accepting,
    Committing,
    Revealing,
    Ready,
    Settled,
    Cancelled,
}

#[derive(AnchorSerialize, AnchorDeserialize, InitSpace, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Regression,
}

#[derive(AnchorSerialize, AnchorDeserialize, InitSpace, Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvaluationMetric {
    Accuracy,
}

/// Global protocol configuration, stored at a singleton PDA using PROTOCOL_CONFIG_SEED.
#[account]
#[derive(InitSpace)]
pub struct ProtocolConfig {
    pub authority: Pubkey,
    pub acceptance_period: i64,
    pub commit_period: i64,
    pub reveal_period: i64,
    pub reputation_adjustment_factor: f64,
    pub baseline_reputation: u64,
    pub minimum_stake: u64,
    pub exit_reputation_threshold_ratio: f64,
    pub slash_fraction: f32,
    pub repeat_offense_count: u32,
    pub repeat_offense_window: u32,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Task {
    pub id: u32,
    pub creator: Pubkey,
    #[max_len(MAX_TASK_DESCRIPTION_LEN)]
    pub description: String,
    pub category: Category,
    pub evaluation_metric: EvaluationMetric,
    pub min_providers: u32,
    pub max_providers: u32,
    pub provider_count: u32,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Provider {
    pub task: Pubkey,
    pub address: Pubkey,
    pub reputation: f64,
    pub stake: u64,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct Request {
    pub id: u32,
    pub task: Pubkey,
    pub input: f64,
    pub requester: Pubkey,
    pub status: RequestStatus,
    pub payment: u64,
    // Allocate room for the task's max_providers using Request::space.
    #[max_len(0)]
    pub accepted_providers: Vec<Pubkey>,
    pub committed_provider_count: u32,
    pub revealed_provider_count: u32,
    pub included_prediction_count: u32,
    pub phase_deadline: i64,
    pub last_accept_time: Option<i64>,
    pub last_commit_time: Option<i64>,
    pub aggregated_prediction: Option<f64>,
    pub bump: u8,
}

impl Request {
    /// Account space for a request with room for the task's maximum provider count.
    pub fn space(max_providers: u32) -> usize {
        Self::DISCRIMINATOR.len() + Self::INIT_SPACE + 32 * max_providers as usize
    }
}

#[account]
#[derive(InitSpace)]
pub struct ProviderParticipation {
    pub request: Pubkey,
    pub provider: Pubkey,
    pub commitment: Option<[u8; 32]>,
    pub prediction: Option<f64>,
    pub salt: Option<[u8; 32]>,
    pub included_reputation: Option<f64>,
    pub bump: u8,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::*;

    fn assert_account_space<T: AccountSerialize + Discriminator + Space>(account: &T) {
        let mut data = Vec::new();
        account.try_serialize(&mut data).unwrap();
        assert_eq!(data.len(), T::DISCRIMINATOR.len() + T::INIT_SPACE);
    }

    #[test]
    fn marketplace_accounts_fit_their_allocated_space() {
        assert_account_space(&ProtocolConfig {
            authority: Pubkey::new_unique(),
            acceptance_period: DEFAULT_ACCEPTANCE_PERIOD,
            commit_period: DEFAULT_COMMIT_PERIOD,
            reveal_period: DEFAULT_REVEAL_PERIOD,
            reputation_adjustment_factor: DEFAULT_REPUTATION_ADJUSTMENT_FACTOR,
            baseline_reputation: DEFAULT_BASELINE_REPUTATION,
            minimum_stake: DEFAULT_MINIMUM_STAKE,
            exit_reputation_threshold_ratio: DEFAULT_EXIT_REPUTATION_THRESHOLD_RATIO,
            slash_fraction: DEFAULT_SLASH_FRACTION,
            repeat_offense_count: DEFAULT_REPEAT_OFFENSE_COUNT,
            repeat_offense_window: DEFAULT_REPEAT_OFFENSE_WINDOW,
            bump: 255,
        });

        assert_account_space(&Task {
            id: 1,
            creator: Pubkey::new_unique(),
            description: "a".repeat(MAX_TASK_DESCRIPTION_LEN as usize),
            category: Category::Regression,
            evaluation_metric: EvaluationMetric::Accuracy,
            min_providers: 2,
            max_providers: 7,
            provider_count: 7,
            bump: 255,
        });

        assert_account_space(&Provider {
            task: Pubkey::new_unique(),
            address: Pubkey::new_unique(),
            reputation: 10.0,
            stake: 50,
            bump: 255,
        });

        let request = Request {
            id: 1,
            task: Pubkey::new_unique(),
            input: 42.0,
            requester: Pubkey::new_unique(),
            status: RequestStatus::Settled,
            payment: 100,
            accepted_providers: (0..7).map(|_| Pubkey::new_unique()).collect(),
            committed_provider_count: 7,
            revealed_provider_count: 7,
            included_prediction_count: 7,
            phase_deadline: 180,
            last_accept_time: Some(30),
            last_commit_time: Some(90),
            aggregated_prediction: Some(87.0),
            bump: 255,
        };
        let mut data = Vec::new();
        request.try_serialize(&mut data).unwrap();
        assert_eq!(data.len(), Request::space(7));

        assert_account_space(&ProviderParticipation {
            request: Pubkey::new_unique(),
            provider: Pubkey::new_unique(),
            commitment: Some([1; 32]),
            prediction: Some(87.0),
            salt: Some([2; 32]),
            included_reputation: Some(10.0),
            bump: 255,
        });
    }
}
