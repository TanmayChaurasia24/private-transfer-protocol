use anchor_lang::prelude::*;

#[account]
#[derive(Default)]
pub struct Config {
    pub admin: Pubkey,

    pub fee_bps: u16,

    pub transfer_cap: u64,

    pub paused: bool,

    pub total_fees_collected: u64,
    
    pub bump: u8,
}

impl Config {
    pub const LEN: usize = 8 + 32 + 2 + 8 + 1 + 8 + 1;
}

#[account]
pub struct UserRegistry {
    pub owner: Pubkey,

    pub deposit_count: u64,

    pub total_deposited: u64,

    pub total_withdrawn: u64,

    pub is_active: bool,

    pub bump: u8,
}

impl UserRegistry {
    pub const LEN: usize = 8 + 32 + 8 + 8 + 8 + 1 + 1;
}
