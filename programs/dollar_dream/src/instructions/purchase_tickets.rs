use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

use crate::state::{JackpotState, UserInfo, ReferrerInfo};
use crate::errors::DollarDreamError;
use crate::utils::{calculate_fee, safe_add, safe_sub, calculate_tickets};

#[derive(Accounts)]
pub struct PurchaseTickets<'info> {
    #[account(
        mut,
        seeds = [JackpotState::SEED],
        bump = state.bump,
        constraint = !state.is_paused @ DollarDreamError::ProtocolPaused,
        constraint = !state.is_drawing @ DollarDreamError::DrawingInProgress
    )]
    pub state: Box<Account<'info, JackpotState>>,

    #[account(mut)]
    pub user: Signer<'info>,

    /// User's USDC token account
    #[account(
        mut,
        constraint = user_token_account.mint == state.usdc_mint @ DollarDreamError::InvalidMint,
        constraint = user_token_account.owner == user.key() @ DollarDreamError::InvalidOwner
    )]
    pub user_token_account: Box<Account<'info, TokenAccount>>,

    /// User info PDA
    #[account(
        init_if_needed,
        payer = user,
        space = 8 + UserInfo::INIT_SPACE,
        seeds = [UserInfo::SEED, user.key().as_ref()],
        bump
    )]
    pub user_info: Box<Account<'info, UserInfo>>,

    /// User pool vault
    #[account(
        mut,
        seeds = [b"user_pool_vault"],
        bump,
        constraint = user_pool_vault.key() == state.user_pool_vault @ DollarDreamError::InvalidVault
    )]
    pub user_pool_vault: Box<Account<'info, TokenAccount>>,

    /// Fee vault
    #[account(
        mut,
        seeds = [b"fee_vault"],
        bump,
        constraint = fee_vault.key() == state.fee_vault @ DollarDreamError::InvalidVault
    )]
    pub fee_vault: Box<Account<'info, TokenAccount>>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

/// Separate context for purchasing with a referrer
#[derive(Accounts)]
pub struct PurchaseTicketsWithReferrer<'info> {
    #[account(
        mut,
        seeds = [JackpotState::SEED],
        bump = state.bump,
        constraint = !state.is_paused @ DollarDreamError::ProtocolPaused,
        constraint = !state.is_drawing @ DollarDreamError::DrawingInProgress
    )]
    pub state: Box<Account<'info, JackpotState>>,

    #[account(mut)]
    pub user: Signer<'info>,

    /// User's USDC token account
    #[account(
        mut,
        constraint = user_token_account.mint == state.usdc_mint @ DollarDreamError::InvalidMint,
        constraint = user_token_account.owner == user.key() @ DollarDreamError::InvalidOwner
    )]
    pub user_token_account: Box<Account<'info, TokenAccount>>,

    /// User info PDA
    #[account(
        init_if_needed,
        payer = user,
        space = 8 + UserInfo::INIT_SPACE,
        seeds = [UserInfo::SEED, user.key().as_ref()],
        bump
    )]
    pub user_info: Box<Account<'info, UserInfo>>,

    /// User pool vault
    #[account(
        mut,
        seeds = [b"user_pool_vault"],
        bump,
        constraint = user_pool_vault.key() == state.user_pool_vault @ DollarDreamError::InvalidVault
    )]
    pub user_pool_vault: Box<Account<'info, TokenAccount>>,

    /// Fee vault
    #[account(
        mut,
        seeds = [b"fee_vault"],
        bump,
        constraint = fee_vault.key() == state.fee_vault @ DollarDreamError::InvalidVault
    )]
    pub fee_vault: Box<Account<'info, TokenAccount>>,

    /// Referrer info - must be initialized beforehand
    #[account(
        mut,
        seeds = [ReferrerInfo::SEED, referrer_info.referrer.as_ref()],
        bump = referrer_info.bump,
        constraint = referrer_info.referrer != user.key() @ DollarDreamError::SelfReferral
    )]
    pub referrer_info: Box<Account<'info, ReferrerInfo>>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<PurchaseTickets>, amount: u64) -> Result<()> {
    let state = &ctx.accounts.state;

    // Validate amount
    require!(amount > 0, DollarDreamError::InvalidAmount);
    require!(
        amount % state.ticket_price == 0,
        DollarDreamError::AmountNotMultiple
    );

    // Check user has sufficient balance
    require!(
        ctx.accounts.user_token_account.amount >= amount,
        DollarDreamError::InsufficientFunds
    );

    // Calculate fees - no referrer, so referrer fee goes to LPs
    let lp_fee = calculate_fee(amount, state.lp_fee_bps)?;
    let extra_lp_fee = calculate_fee(amount, state.referrer_fee_bps)?;
    let total_fees = safe_add(lp_fee, extra_lp_fee)?;
    let net_amount = safe_sub(amount, total_fees)?;

    // Calculate tickets (with 10000x precision)
    let tickets = calculate_tickets(net_amount, state.ticket_price)?;

    // Transfer net amount to user pool vault
    let transfer_to_pool = Transfer {
        from: ctx.accounts.user_token_account.to_account_info(),
        to: ctx.accounts.user_pool_vault.to_account_info(),
        authority: ctx.accounts.user.to_account_info(),
    };
    token::transfer(
        CpiContext::new(ctx.accounts.token_program.to_account_info(), transfer_to_pool),
        net_amount,
    )?;

    // Transfer fees to fee vault
    if total_fees > 0 {
        let transfer_fees = Transfer {
            from: ctx.accounts.user_token_account.to_account_info(),
            to: ctx.accounts.fee_vault.to_account_info(),
            authority: ctx.accounts.user.to_account_info(),
        };
        token::transfer(
            CpiContext::new(ctx.accounts.token_program.to_account_info(), transfer_fees),
            total_fees,
        )?;
    }

    // Update state
    let state = &mut ctx.accounts.state;
    state.user_pool_total = safe_add(state.user_pool_total, net_amount)?;
    state.lp_fees_total = safe_add(state.lp_fees_total, total_fees)?;
    state.total_tickets_sold = safe_add(state.total_tickets_sold, tickets)?;

    // Update user info
    let user_info = &mut ctx.accounts.user_info;

    // Reset if from a previous round
    if user_info.current_round != state.current_round {
        user_info.tickets_purchased_bps = 0;
        user_info.current_round = state.current_round;
    }

    user_info.user = ctx.accounts.user.key();
    user_info.tickets_purchased_bps = safe_add(user_info.tickets_purchased_bps, tickets)?;
    user_info.lifetime_tickets = safe_add(user_info.lifetime_tickets, tickets)?;
    user_info.is_active = true;
    user_info.bump = ctx.bumps.user_info;

    emit!(TicketsPurchased {
        user: ctx.accounts.user.key(),
        amount,
        tickets,
        round: state.current_round,
        referrer: None,
    });

    Ok(())
}

pub fn handler_with_referrer(ctx: Context<PurchaseTicketsWithReferrer>, amount: u64) -> Result<()> {
    let state = &ctx.accounts.state;

    // Validate amount
    require!(amount > 0, DollarDreamError::InvalidAmount);
    require!(
        amount % state.ticket_price == 0,
        DollarDreamError::AmountNotMultiple
    );

    // Check user has sufficient balance
    require!(
        ctx.accounts.user_token_account.amount >= amount,
        DollarDreamError::InsufficientFunds
    );

    // Calculate fees with referrer
    let lp_fee = calculate_fee(amount, state.lp_fee_bps)?;
    let referrer_fee = calculate_fee(amount, state.referrer_fee_bps)?;
    let total_fees = safe_add(lp_fee, referrer_fee)?;
    let net_amount = safe_sub(amount, total_fees)?;

    // Calculate tickets (with 10000x precision)
    let tickets = calculate_tickets(net_amount, state.ticket_price)?;

    // Transfer net amount to user pool vault
    let transfer_to_pool = Transfer {
        from: ctx.accounts.user_token_account.to_account_info(),
        to: ctx.accounts.user_pool_vault.to_account_info(),
        authority: ctx.accounts.user.to_account_info(),
    };
    token::transfer(
        CpiContext::new(ctx.accounts.token_program.to_account_info(), transfer_to_pool),
        net_amount,
    )?;

    // Transfer fees to fee vault
    if total_fees > 0 {
        let transfer_fees = Transfer {
            from: ctx.accounts.user_token_account.to_account_info(),
            to: ctx.accounts.fee_vault.to_account_info(),
            authority: ctx.accounts.user.to_account_info(),
        };
        token::transfer(
            CpiContext::new(ctx.accounts.token_program.to_account_info(), transfer_fees),
            total_fees,
        )?;
    }

    // Update state
    let state = &mut ctx.accounts.state;
    state.user_pool_total = safe_add(state.user_pool_total, net_amount)?;
    state.lp_fees_total = safe_add(state.lp_fees_total, lp_fee)?;
    state.referrer_fees_total = safe_add(state.referrer_fees_total, referrer_fee)?;
    state.total_tickets_sold = safe_add(state.total_tickets_sold, tickets)?;

    // Update user info
    let user_info = &mut ctx.accounts.user_info;

    // Reset if from a previous round
    if user_info.current_round != state.current_round {
        user_info.tickets_purchased_bps = 0;
        user_info.current_round = state.current_round;
    }

    user_info.user = ctx.accounts.user.key();
    user_info.tickets_purchased_bps = safe_add(user_info.tickets_purchased_bps, tickets)?;
    user_info.lifetime_tickets = safe_add(user_info.lifetime_tickets, tickets)?;
    user_info.is_active = true;
    user_info.bump = ctx.bumps.user_info;

    // Update referrer info
    let referrer_info = &mut ctx.accounts.referrer_info;
    referrer_info.fees_claimable = safe_add(referrer_info.fees_claimable, referrer_fee)?;
    referrer_info.lifetime_fees = safe_add(referrer_info.lifetime_fees, referrer_fee)?;
    referrer_info.lifetime_referrals = safe_add(referrer_info.lifetime_referrals, tickets)?;

    emit!(TicketsPurchased {
        user: ctx.accounts.user.key(),
        amount,
        tickets,
        round: state.current_round,
        referrer: Some(referrer_info.referrer),
    });

    Ok(())
}

#[event]
pub struct TicketsPurchased {
    pub user: Pubkey,
    pub amount: u64,
    pub tickets: u64,
    pub round: u64,
    pub referrer: Option<Pubkey>,
}
