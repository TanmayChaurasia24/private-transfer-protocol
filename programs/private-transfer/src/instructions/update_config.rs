use anchor_lang::prelude::*;
use crate::state::*;
use crate::constants::*;
use crate::events::*;
use crate::errors::ProtocolError;

#[derive(Accounts)]
pub struct UpdateConfig<'info> {
    #[account(
        constraint = admin.key() == config.admin @ ProtocolError::Unauthorized
    )]
    pub admin: Signer<'info>,

    #[account(mut, seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
}

pub fn update_config(
    ctx: Context<UpdateConfig>,
    new_fee_bps: Option<u16>,
    new_transfer_cap: Option<u64>,
    new_paused: Option<bool>,
) -> Result<()> {
    let config = &mut ctx.accounts.config;

    if let Some(fee) = new_fee_bps {
        require!(fee <= MAX_FEE_BPS, ProtocolError::FeeTooHigh);
        config.fee_bps = fee;
    }
    if let Some(cap) = new_transfer_cap {
        require!(cap > 0, ProtocolError::InvalidTransferCap);
        config.transfer_cap = cap;
    }
    if let Some(paused) = new_paused {
        config.paused = paused;
    }

    emit!(ConfigUpdated {
        admin: ctx.accounts.admin.key(),
        new_fee_bps,
        new_transfer_cap,
        new_paused,
    });

    Ok(())
}
