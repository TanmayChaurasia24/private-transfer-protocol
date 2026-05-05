pub mod constants;
pub mod errors;
pub mod events;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;
use instructions::*;

declare_id!("8tnbE2fgmbVujaY9UBQg3j9WXGKH5w8TtdTdocWtDuWV");

#[program]
pub mod private_transfer {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, fee_bps: u16, transfer_cap: u64) -> Result<()> {
        instructions::initialize::initialize(ctx, fee_bps, transfer_cap)
    }

    pub fn register_user(ctx: Context<RegisterUser>) -> Result<()> {
        instructions::register_user::register_user(ctx)
    }

    pub fn protocol_deposit(
        ctx: Context<ProtocolDeposit>,
        amount: u64,
        decimals: u8,
    ) -> Result<()> {
        instructions::protocol_deposit::protocol_deposit(ctx, amount, decimals)
    }

    pub fn protocol_withdraw(
        ctx: Context<ProtocolWithdraw>,
        amount: u64,
        decimals: u8,
    ) -> Result<()> {
        instructions::protocol_withdraw::protocol_withdraw(
            ctx,
            amount,
            decimals,
        )
    }

    pub fn apply_pending(ctx: Context<ApplyPending>) -> Result<()> {
        instructions::apply_pending::apply_pending(ctx)
    }

    pub fn update_config(
        ctx: Context<UpdateConfig>,
        new_fee_bps: Option<u16>,
        new_transfer_cap: Option<u64>,
        new_paused: Option<bool>,
    ) -> Result<()> {
        instructions::update_config::update_config(ctx, new_fee_bps, new_transfer_cap, new_paused)
    }

    pub fn deactivate_user(ctx: Context<AdminUserAction>) -> Result<()> {
        instructions::admin_actions::deactivate_user(ctx)
    }

    pub fn reactivate_user(ctx: Context<AdminUserAction>) -> Result<()> {
        instructions::admin_actions::reactivate_user(ctx)
    }

    pub fn withdraw_fees(
        ctx: Context<WithdrawFees>,
        amount: u64,
        decimals: u8,
    ) -> Result<()> {
        instructions::withdraw_fees::withdraw_fees(ctx, amount, decimals)
    }
}

