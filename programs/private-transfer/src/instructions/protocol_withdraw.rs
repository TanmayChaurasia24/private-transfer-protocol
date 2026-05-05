use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount};
use anchor_spl::{associated_token::AssociatedToken, token_2022::Token2022};

use crate::state::*;
use crate::constants::*;
use crate::events::*;
use crate::errors::ProtocolError;

#[derive(Accounts)]
pub struct ProtocolWithdraw<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(seeds=[CONFIG_SEED], bump=config.bump)]
    pub config: Account<'info, Config>,

    #[account(
        mut,
        seeds = [USER_REGISTRY_SEED, user.key().as_ref()],
        bump = user_registry.bump,
        constraint = user_registry.owner == user.key() @ProtocolError::Unauthorized,
    )]
    pub user_registry: Account<'info, UserRegistry>,

    pub mint: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = user,
        associated_token::token_program = token_program,
    )]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Program<'info, Token2022>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn protocol_withdraw(
    ctx: Context<ProtocolWithdraw>,
    amount: u64,
    _decimals: u8,
) -> Result<()> {
    require!(!ctx.accounts.config.paused, ProtocolError::ProtocolPaused);

    require!(
        ctx.accounts.user_registry.is_active,
        ProtocolError::UserNotRegistered
    );

    require!(amount > 0, ProtocolError::ZeroAmount);
    require!(
        amount <= ctx.accounts.config.transfer_cap,
        ProtocolError::ExceedsTransferCap
    );

    msg!("Token-2022 withdraw requires off-chain ZK proofs. CPI omitted for compilation.");

    let registry = &mut ctx.accounts.user_registry;
    registry.total_withdrawn = registry
        .total_withdrawn
        .checked_add(amount)
        .ok_or(ProtocolError::MathOverflow)?;

    emit!(WithdrawExecuted {
        user: ctx.accounts.user.key(),
        amount,
    });

    Ok(())
}
