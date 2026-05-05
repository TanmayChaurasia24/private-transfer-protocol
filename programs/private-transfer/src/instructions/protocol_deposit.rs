use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount};
use anchor_spl::{associated_token::AssociatedToken, token_2022::Token2022};
use anchor_spl::token_2022::spl_token_2022::extension::confidential_transfer::instruction::deposit;

use crate::state::*;
use crate::constants::*;
use crate::events::*;
use crate::errors::ProtocolError;

#[derive(Accounts)]
pub struct ProtocolDeposit<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [CONFIG_SEED],
        bump = config.bump
    )]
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

    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = fee_vault_authority,
        associated_token::token_program = token_program,
    )]
    pub fee_vault: InterfaceAccount<'info, TokenAccount>,

    #[account(
        seeds = [FEE_VAULT_SEED, config.key().as_ref()],
        bump,
    )]
    pub fee_vault_authority: SystemAccount<'info>,

    pub token_program: Program<'info, Token2022>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn protocol_deposit(
    ctx: Context<ProtocolDeposit>,
    amount: u64,
    decimals: u8,
) -> Result<()> {
    let config = &ctx.accounts.config;

    require!(!config.paused, ProtocolError::ProtocolPaused);
    require!(
        ctx.accounts.user_registry.is_active,
        ProtocolError::UserNotRegistered
    );
    require!(amount > 0, ProtocolError::ZeroAmount);
    require!(
        amount <= config.transfer_cap,
        ProtocolError::ExceedsTransferCap
    );

    let fee_amount = (amount as u128)
        .checked_mul(config.fee_bps as u128)
        .ok_or(ProtocolError::MathOverflow)?
        .checked_div(MAX_BPS as u128)
        .ok_or(ProtocolError::MathOverflow)? as u64;

    let deposit_amount = amount
        .checked_sub(fee_amount)
        .ok_or(ProtocolError::MathOverflow)?;

    if fee_amount > 0 {
        let cpi_accounts = anchor_spl::token_interface::TransferChecked {
            from: ctx.accounts.user_token_account.to_account_info(),
            mint: ctx.accounts.mint.to_account_info(),
            to: ctx.accounts.fee_vault.to_account_info(),
            authority: ctx.accounts.user.to_account_info(),
        };

        let cpi_ctx =
            CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);

        anchor_spl::token_interface::transfer_checked(cpi_ctx, fee_amount, decimals)?;
    }

    let deposit_accounts = vec![
        ctx.accounts.user_token_account.to_account_info(),
        ctx.accounts.mint.to_account_info(),
        ctx.accounts.user.to_account_info(),
    ];

    let deposit_ix = deposit(
        ctx.accounts.token_program.key,
        &ctx.accounts.user_token_account.key(),
        &ctx.accounts.mint.key(),
        deposit_amount,
        decimals,
        ctx.accounts.user.key,
        &[],
    )
    .map_err(|_| ProtocolError::CpiError)?;

    anchor_lang::solana_program::program::invoke(&deposit_ix, &deposit_accounts)
        .map_err(|_| ProtocolError::CpiError)?;

    let registry = &mut ctx.accounts.user_registry;

    registry.deposit_count = registry
        .deposit_count
        .checked_add(1)
        .ok_or(ProtocolError::MathOverflow)?;

    registry.total_deposited = registry
        .total_deposited
        .checked_add(amount)
        .ok_or(ProtocolError::MathOverflow)?;

    let config = &mut ctx.accounts.config;
    config.total_fees_collected = config
        .total_fees_collected
        .checked_add(fee_amount)
        .ok_or(ProtocolError::MathOverflow)?;

    emit!(DepositExecuted {
        user: ctx.accounts.user.key(),
        amount,
        fee_amount,
        deposit_amount,
    });

    Ok(())
}
