use anchor_lang::prelude::*;
use crate::state::*;
use crate::constants::*;
use crate::events::*;
use crate::errors::ProtocolError;

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        init,
        payer = admin,
        space = Config::LEN,
        seeds = [CONFIG_SEED],
        bump,
    )]
    pub config: Account<'info, Config>,

    pub system_program: Program<'info, System>,
}

pub fn initialize(ctx: Context<Initialize>, fee_bps: u16, transfer_cap: u64) -> Result<()> {
    msg!("Initializing Private Transfer Program");

    require!(fee_bps <= MAX_FEE_BPS, ProtocolError::FeeTooHigh);
    require!(transfer_cap > 0, ProtocolError::InvalidTransferCap);

    let config = &mut ctx.accounts.config;

    config.admin = ctx.accounts.admin.key();
    config.fee_bps = fee_bps;
    config.transfer_cap = transfer_cap;
    config.paused = false;
    config.total_fees_collected = 0;
    config.bump = ctx.bumps.config;

    emit!(ProtocolInitialized {
        admin: ctx.accounts.admin.key(),
        fee_bps,
        transfer_cap,
    });

    Ok(())
}
