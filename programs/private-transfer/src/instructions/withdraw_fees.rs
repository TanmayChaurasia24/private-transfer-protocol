use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount};
use anchor_spl::{associated_token::AssociatedToken, token_2022::Token2022};

use crate::state::*;
use crate::constants::*;
use crate::events::*;
use crate::errors::ProtocolError;

#[derive(Accounts)]
pub struct WithdrawFees<'info> {
    #[account(
        constraint = admin.key() == config.admin @ ProtocolError::Unauthorized
    )]
    pub admin: Signer<'info>,

    #[account(mut, seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,

    pub mint: InterfaceAccount<'info, Mint>,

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

    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = admin,
        associated_token::token_program = token_program,
    )]
    pub destination: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Program<'info, Token2022>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn withdraw_fees(
    ctx: Context<WithdrawFees>,
    amount: u64,
    decimals: u8,
) -> Result<()> {
    require!(amount > 0, ProtocolError::ZeroAmount);
    require!(
        amount <= ctx.accounts.config.total_fees_collected,
        ProtocolError::InsufficientFees
    );

    let config_key = ctx.accounts.config.key();
    let seeds: &[&[u8]] = &[
        FEE_VAULT_SEED,
        config_key.as_ref(),
        &[ctx.accounts.config.bump],
    ];
    let signer_seeds = &[seeds];

    let cpi_accounts = anchor_spl::token_interface::TransferChecked {
        from: ctx.accounts.fee_vault.to_account_info(),
        mint: ctx.accounts.mint.to_account_info(),
        to: ctx.accounts.destination.to_account_info(),
        authority: ctx.accounts.fee_vault_authority.to_account_info(),
    };
    let cpi_ctx = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        cpi_accounts,
        signer_seeds,
    );
    anchor_spl::token_interface::transfer_checked(cpi_ctx, amount, decimals)?;

    ctx.accounts.config.total_fees_collected = ctx.accounts.config.total_fees_collected
        .checked_sub(amount)
        .ok_or(ProtocolError::MathOverflow)?;

    emit!(FeesWithdrawn {
        admin: ctx.accounts.admin.key(),
        amount,
    });

    Ok(())
}
