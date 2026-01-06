use anchor_lang::prelude::*;

#[error_code]
pub enum DollarDreamError {
    // General
    #[msg("Protocol is paused")]
    ProtocolPaused,
    #[msg("Drawing in progress")]
    DrawingInProgress,
    #[msg("Math overflow")]
    MathOverflow,
    #[msg("Math underflow")]
    MathUnderflow,

    // Access Control
    #[msg("Unauthorized")]
    Unauthorized,
    #[msg("Invalid LP owner")]
    InvalidLpOwner,
    #[msg("Invalid user owner")]
    InvalidUserOwner,

    // Validation
    #[msg("Invalid amount")]
    InvalidAmount,
    #[msg("Amount must be multiple of ticket price")]
    AmountNotMultiple,
    #[msg("Insufficient funds")]
    InsufficientFunds,
    #[msg("Risk percentage must be 1-100")]
    InvalidRiskPercentage,
    #[msg("Deposit below minimum")]
    BelowMinDeposit,
    #[msg("LP pool cap exceeded")]
    LpPoolCapExceeded,
    #[msg("Max LP count reached")]
    MaxLpCountReached,
    #[msg("Cannot self-refer")]
    SelfReferral,

    // VRF
    #[msg("Invalid VRF program")]
    InvalidVrfProgram,
    #[msg("Randomness not fulfilled")]
    RandomnessNotFulfilled,
    #[msg("Not in drawing state")]
    NotInDrawingState,
    #[msg("Round not complete")]
    RoundNotComplete,
    #[msg("VRF request still pending")]
    VrfStillPending,

    // Withdrawal
    #[msg("Stake still active")]
    StakeStillActive,
    #[msg("Nothing to claim")]
    NothingToClaim,
    #[msg("Withdrawal not initiated")]
    WithdrawalNotInitiated,

    // Account Validation
    #[msg("Invalid mint")]
    InvalidMint,
    #[msg("Invalid owner")]
    InvalidOwner,
    #[msg("Invalid vault")]
    InvalidVault,
    #[msg("Invalid token program")]
    InvalidTokenProgram,
    #[msg("Invalid account type")]
    InvalidAccountType,
    #[msg("Duplicate accounts")]
    DuplicateAccounts,

    // Round
    #[msg("Round mismatch - tickets from previous round")]
    RoundMismatch,
    #[msg("Already initialized")]
    AlreadyInitialized,
}
