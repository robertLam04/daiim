use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("This instruction is not implemented")]
    NotImplemented,
    #[msg("Account not found")]
    AccountNotFound,
    #[msg("Insufficient balance")]
    InsufficientBalance,
    #[msg("Maximum number of providers reached")]
    MaxProvidersReached,
    #[msg("Provider is not registered for this task")]
    ProviderNotRegistered,
    #[msg("Provider is already registered for this task")]
    ProviderAlreadyRegistered,
    #[msg("Account belongs to a different task")]
    TaskMismatch,
    #[msg("Request has already been finalized")]
    RequestAlreadyFinalized,
    #[msg("Provider submitted more than one prediction")]
    DuplicatePrediction,
    #[msg("Insufficient eligible predictions to settle the request")]
    InsufficientPredictions,
    #[msg("Prediction must be finite")]
    InvalidPrediction,
    #[msg("Reputation must be finite, between 0 and 100, and positive for aggregation")]
    InvalidReputation,
    #[msg("Reputation adjustment factor must be finite and non-negative")]
    InvalidParameter,
    #[msg("Arithmetic operation failed")]
    ArithmeticError,
    #[msg("Action is not allowed in the current request phase")]
    WrongPhase,
    #[msg("Request phase deadline has expired")]
    DeadlineExpired,
    #[msg("Provider did not accept this request")]
    ProviderNotAccepted,
    #[msg("Provider already accepted this request")]
    DuplicateAcceptance,
    #[msg("Provider already committed for this request")]
    DuplicateCommitment,
    #[msg("Provider already revealed for this request")]
    DuplicateReveal,
    #[msg("Provider has no commitment for this request")]
    MissingCommitment,
    #[msg("Reveal does not match the stored commitment")]
    CommitmentMismatch,
    #[msg("Task requires at least two providers and a maximum no less than the minimum")]
    InvalidTaskSettings,

    // Account relationships and on-chain validation
    #[msg("Signer is not authorized to perform this action")]
    Unauthorized,
    #[msg("Participation belongs to a different request")]
    RequestMismatch,
    #[msg("Participation or registration belongs to a different provider")]
    ProviderMismatch,
    #[msg("Task description exceeds the maximum allowed length")]
    InvalidTaskDescription,
    #[msg("Provider accounts are missing, duplicated, or do not match the accepted providers")]
    InvalidProviderAccounts,
    #[msg("Invalid request payment amount")]
    InvalidPayment,
    #[msg("Provider stake is below the required minimum")]
    InsufficientStake,
    #[msg("Phase durations must be positive and fit within a Unix timestamp")]
    InvalidPhaseDuration,
    #[msg("Baseline reputation must be between 1 and 100")]
    InvalidBaselineReputation,
    #[msg("Exit reputation threshold ratio and slash fraction must be between 0 and 1")]
    InvalidRatio,
    #[msg("Repeat-offense count must be positive and no greater than the window")]
    InvalidRepeatOffenseSettings,
}
