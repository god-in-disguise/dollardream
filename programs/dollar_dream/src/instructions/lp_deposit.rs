use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

use crate::state::{JackpotState, LpInfo};
use crate::errors::DollarDreamError;
use crate::utils::{safe_add, calculate_stake};

#[derive(Accounts)]
pub struct LpDeposit<'info> {
    #[account(
        mut,
        seeds = [JackpotState::SEED],
        bump = state.bump,
        constraint = !state.is_paused @ DollarDreamError::ProtocolPaused
    )]
    pub state: Box<Account<'info, JackpotState>>,

    #[account(mut)]
    pub lp: Signer<'info>,

    /// LP's USDC token account
    #[account(
        mut,
        constraint = lp_token_account.mint == state.usdc_mint @ DollarDreamError::InvalidMint,
        constraint = lp_token_account.owner == lp.key() @ DollarDreamError::InvalidOwner
    )]
    pub lp_token_account: Box<Account<'info, TokenAccount>>,

    /// LP info PDA
    #[account(
        init_if_needed,
        payer = lp,
        space = 8 + LpInfo::INIT_SPACE,
        seeds = [LpInfo::SEED, lp.key().as_ref()],
        bump
    )]
    pub lp_info: Box<Account<'info, LpInfo>>,

    /// LP pool vault
    #[account(
        mut,
        seeds = [b"lp_pool_vault"],
        bump,
        constraint = lp_pool_vault.key() == state.lp_pool_vault @ DollarDreamError::InvalidVault
    )]
    pub lp_pool_vault: Box<Account<'info, TokenAccount>>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<LpDeposit>, amount: u64, risk_percentage: u8) -> Result<()> {
    let state = &ctx.accounts.state;

    // Validate deposit amount
    require!(
        amount >= state.min_lp_deposit,
        DollarDreamError::BelowMinDeposit
    );

    // Validate risk percentage (1-100)
    require!(
        risk_percentage >= 1 && risk_percentage <= 100,
        DollarDreamError::InvalidRiskPercentage
    );

    // Check if new LP and LP count limit
    let is_new_lp = !ctx.accounts.lp_info.is_active;
    if is_new_lp {
        require!(
            state.current_lp_count < state.max_lp_count,
            DollarDreamError::MaxLpCountReached
        );
    }

    // Calculate new stake
    let lp_info = &ctx.accounts.lp_info;
    let new_principal = safe_add(lp_info.principal, amount)?;
    let new_stake = calculate_stake(new_principal, risk_percentage)?;

    // Check LP pool cap
    let current_pool_without_lp = if lp_info.is_active {
        state.lp_pool_total.saturating_sub(lp_info.stake)
    } else {
        state.lp_pool_total
    };
    let new_pool_total = safe_add(current_pool_without_lp, new_stake)?;
    require!(
        new_pool_total <= state.lp_pool_cap,
        DollarDreamError::LpPoolCapExceeded
    );

    // Check LP has sufficient balance
    require!(
        ctx.accounts.lp_token_account.amount >= amount,
        DollarDreamError::InsufficientFunds
    );

    // Transfer USDC to LP pool vault
    let transfer_ctx = Transfer {
        from: ctx.accounts.lp_token_account.to_account_info(),
        to: ctx.accounts.lp_pool_vault.to_account_info(),
        authority: ctx.accounts.lp.to_account_info(),
    };
    token::transfer(
        CpiContext::new(ctx.accounts.token_program.to_account_info(), transfer_ctx),
        amount,
    )?;

    // Update state
    let state = &mut ctx.accounts.state;

    // Update LP pool total
    if ctx.accounts.lp_info.is_active {
        state.lp_pool_total = state.lp_pool_total.saturating_sub(ctx.accounts.lp_info.stake);
    } else {
        state.current_lp_count = state.current_lp_count.saturating_add(1);
    }
    state.lp_pool_total = safe_add(state.lp_pool_total, new_stake)?;

    // Update LP info
    let lp_info = &mut ctx.accounts.lp_info;
    lp_info.lp = ctx.accounts.lp.key();
    lp_info.principal = new_principal;
    lp_info.stake = new_stake;
    lp_info.risk_percentage = risk_percentage;
    lp_info.pending_risk_percentage = 0;
    lp_info.deposit_round = state.current_round;
    lp_info.is_active = true;
    lp_info.is_withdrawing = false;
    lp_info.bump = ctx.bumps.lp_info;

    emit!(LpDeposited {
        lp: ctx.accounts.lp.key(),
        amount,
        risk_percentage,
        total_stake: new_stake,
        round: state.current_round,
    });

    Ok(())
}

#[event]
pub struct LpDeposited {
    pub lp: Pubkey,
    pub amount: u64,
    pub risk_percentage: u8,
    pub total_stake: u64,
    pub round: u64,
}
