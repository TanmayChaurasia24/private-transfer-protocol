use anchor_lang::prelude::*;

#[event]
pub struct ProtocolInitialized {
    pub admin: Pubkey,
    pub fee_bps: u16,
    pub transfer_cap: u64,
}

#[event]
pub struct UserRegistered {
    pub user: Pubkey,
}

#[event]
pub struct DepositExecuted {
    pub user: Pubkey,
    pub amount: u64,
    pub fee_amount: u64,
    pub deposit_amount: u64,
}

#[event]
pub struct WithdrawExecuted {
    pub user: Pubkey,
    pub amount: u64,
}

#[event]
pub struct PendingBalanceApplied {
    pub user: Pubkey,
}

#[event]
pub struct ConfigUpdated {
    pub admin: Pubkey,
    pub new_fee_bps: Option<u16>,
    pub new_transfer_cap: Option<u64>,
    pub new_paused: Option<bool>,
}

#[event]
pub struct UserDeactivated {
    pub user: Pubkey,
    pub admin: Pubkey,
}

#[event]
pub struct UserReactivated {
    pub user: Pubkey,
    pub admin: Pubkey,
}

#[event]
pub struct FeesWithdrawn {
    pub admin: Pubkey,
    pub amount: u64,
}
