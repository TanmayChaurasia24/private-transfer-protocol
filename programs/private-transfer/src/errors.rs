use anchor_lang::prelude::*;

#[error_code]
pub enum ProtocolError {
    #[msg("Protocol is paused by admin")]
    ProtocolPaused,

    #[msg("User is not registered. Call register_user first.")]
    UserNotRegistered,

    #[msg("Fee exceeds maximum allowed (500 bps = 5%)")]
    FeeTooHigh,

    #[msg("Transfer cap must be greater than zero")]
    InvalidTransferCap,

    #[msg("Amount exceeds the per-transfer cap")]
    ExceedsTransferCap,

    #[msg("Amount cannot be zero")]
    ZeroAmount,

    #[msg("Math overflow — values too large")]
    MathOverflow,

    #[msg("Unauthorized — only admin can call this")]
    Unauthorized,

    #[msg("CPI to Token-2022 failed")]
    CpiError,

    #[msg("Not enough fees collected to withdraw requested amount")]
    InsufficientFees,
}
