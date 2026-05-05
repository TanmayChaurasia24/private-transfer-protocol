use anchor_lang::prelude::*;
use crate::state::*;
use crate::constants::*;
use crate::events::*;
use crate::errors::ProtocolError;

#[derive(Accounts)]
pub struct AdminUserAction<'info> {
    #[account(
        constraint = admin.key() == config.admin @ ProtocolError::Unauthorized
    )]
    pub admin: Signer<'info>,

    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,

    #[account(mut)]
    pub user_registry: Account<'info, UserRegistry>,
}

pub fn deactivate_user(ctx: Context<AdminUserAction>) -> Result<()> {
    ctx.accounts.user_registry.is_active = false;
    emit!(UserDeactivated {
        user: ctx.accounts.user_registry.owner,
        admin: ctx.accounts.admin.key(),
    });
    Ok(())
}

pub fn reactivate_user(ctx: Context<AdminUserAction>) -> Result<()> {
    ctx.accounts.user_registry.is_active = true;
    emit!(UserReactivated {
        user: ctx.accounts.user_registry.owner,
        admin: ctx.accounts.admin.key(),
    });
    Ok(())
}
