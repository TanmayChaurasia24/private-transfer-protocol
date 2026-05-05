use anchor_lang::prelude::*;
use crate::state::*;
use crate::constants::*;
use crate::events::*;
use crate::errors::ProtocolError;

#[derive(Accounts)]
pub struct RegisterUser<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        seeds = [CONFIG_SEED],
        bump = config.bump
    )]
    pub config: Account<'info, Config>,

    #[account(
        init,
        payer = user,
        space = UserRegistry::LEN,
        seeds = [USER_REGISTRY_SEED, user.key().as_ref()],
        bump,
    )]
    pub user_registry: Account<'info, UserRegistry>,

    pub system_program: Program<'info, System>,
}

pub fn register_user(ctx: Context<RegisterUser>) -> Result<()> {
    require!(!ctx.accounts.config.paused, ProtocolError::ProtocolPaused);

    let registry = &mut ctx.accounts.user_registry;

    registry.owner = ctx.accounts.user.key();
    registry.deposit_count = 0;
    registry.total_deposited = 0;
    registry.total_withdrawn = 0;
    registry.is_active = true;
    registry.bump = ctx.bumps.user_registry;

    emit!(UserRegistered {
        user: ctx.accounts.user.key(),
    });

    Ok(())
}
