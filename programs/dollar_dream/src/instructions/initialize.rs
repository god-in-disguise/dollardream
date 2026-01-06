use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};

use crate::state::JackpotState;
use crate::errors::DollarDreamError;

#[derive(AnchorSerialize, AnchorDeserialize)]
pub struct InitializeParams {
    /// Price per ticket in USDC lamports (1_000_000 = 1 USDC)
    pub ticket_price: u64,
    /// LP fee in basis points (default: 2000 = 20%)
    pub lp_fee_bps: u16,
    /// Referrer fee in basis points (default: 1000 = 10%)
    pub referrer_fee_bps: u16,
    /// Protocol fee in basis points
    pub protocol_fee_bps: u16,
    /// Round duration in seconds (default: 86400 = 24 hours)
    pub round_duration: i64,
    /// Maximum number of LPs
    pub max_lp_count: u16,
    /// LP pool cap in USDC lamports
    pub lp_pool_cap: u64,
    /// Minimum LP deposit in USDC lamports (default: 250_000_000 = 250 USDC)
    pub min_lp_deposit: u64,
}

/// Step 1: Initialize the JackpotState account
#[derive(Accounts)]
pub struct InitializeState<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = 8 + JackpotState::INIT_SPACE,
        seeds = [JackpotState::SEED],
        bump
    )]
    pub state: Box<Account<'info, JackpotState>>,

    /// USDC mint address
    pub usdc_mint: Account<'info, Mint>,

    pub system_program: Program<'info, System>,
}

/// Step 2: Initialize the user pool vault
#[derive(Accounts)]
pub struct InitializeUserVault<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [JackpotState::SEED],
        bump = state.bump,
        constraint = state.authority == authority.key() @ DollarDreamError::Unauthorized,
        constraint = state.user_pool_vault == Pubkey::default() @ DollarDreamError::AlreadyInitialized
    )]
    pub state: Box<Account<'info, JackpotState>>,

    /// USDC mint address
    pub usdc_mint: Account<'info, Mint>,

    /// User pool vault for holding player tickets USDC
    #[account(
        init,
        payer = authority,
        seeds = [b"user_pool_vault"],
        bump,
        token::mint = usdc_mint,
        token::authority = state
    )]
    pub user_pool_vault: Box<Account<'info, TokenAccount>>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

/// Step 3: Initialize the LP pool vault
#[derive(Accounts)]
pub struct InitializeLpVault<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [JackpotState::SEED],
        bump = state.bump,
        constraint = state.authority == authority.key() @ DollarDreamError::Unauthorized,
        constraint = state.lp_pool_vault == Pubkey::default() @ DollarDreamError::AlreadyInitialized
    )]
    pub state: Box<Account<'info, JackpotState>>,

    /// USDC mint address
    pub usdc_mint: Account<'info, Mint>,

    /// LP pool vault for holding LP stakes
    #[account(
        init,
        payer = authority,
        seeds = [b"lp_pool_vault"],
        bump,
        token::mint = usdc_mint,
        token::authority = state
    )]
    pub lp_pool_vault: Box<Account<'info, TokenAccount>>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

/// Step 4: Initialize the fee vault
#[derive(Accounts)]
pub struct InitializeFeeVault<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [JackpotState::SEED],
        bump = state.bump,
        constraint = state.authority == authority.key() @ DollarDreamError::Unauthorized,
        constraint = state.fee_vault == Pubkey::default() @ DollarDreamError::AlreadyInitialized
    )]
    pub state: Box<Account<'info, JackpotState>>,

    /// USDC mint address
    pub usdc_mint: Account<'info, Mint>,

    /// Fee vault for holding collected fees
    #[account(
        init,
        payer = authority,
        seeds = [b"fee_vault"],
        bump,
        token::mint = usdc_mint,
        token::authority = state
    )]
    pub fee_vault: Box<Account<'info, TokenAccount>>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn handler_state(ctx: Context<InitializeState>, params: InitializeParams) -> Result<()> {
    // Validate parameters
    require!(params.ticket_price > 0, DollarDreamError::InvalidAmount);
    require!(
        params.lp_fee_bps + params.referrer_fee_bps <= 5000, // Max 50% total fees
        DollarDreamError::InvalidAmount
    );
    require!(params.round_duration >= 60, DollarDreamError::InvalidAmount); // Min 1 minute

    let state = &mut ctx.accounts.state;
    let clock = Clock::get()?;

    state.authority = ctx.accounts.authority.key();
    state.usdc_mint = ctx.accounts.usdc_mint.key();

    // Vaults will be set in subsequent instructions
    state.user_pool_vault = Pubkey::default();
    state.lp_pool_vault = Pubkey::default();
    state.fee_vault = Pubkey::default();

    // Initialize pool totals to zero
    state.user_pool_total = 0;
    state.lp_pool_total = 0;
    state.lp_fees_total = 0;
    state.referrer_fees_total = 0;

    // Set configuration
    state.ticket_price = params.ticket_price;
    state.lp_fee_bps = params.lp_fee_bps;
    state.referrer_fee_bps = params.referrer_fee_bps;
    state.protocol_fee_bps = params.protocol_fee_bps;
    state._padding = 0;

    // Set timing
    state.round_duration = params.round_duration;
    state.last_jackpot_timestamp = clock.unix_timestamp;
    state.current_round = 1;

    // Set flags
    state.is_drawing = false;
    state.is_paused = false;

    // Set limits
    state.max_lp_count = params.max_lp_count;
    state.current_lp_count = 0;
    state.lp_pool_cap = params.lp_pool_cap;
    state.min_lp_deposit = params.min_lp_deposit;

    // VRF will be set later
    state.vrf_account = Pubkey::default();
    state.pending_randomness = [0u8; 32];
    state.has_pending_randomness = false;

    // Initialize stats
    state.total_jackpots_paid = 0;
    state.total_tickets_sold = 0;

    state.bump = ctx.bumps.state;

    emit!(ProtocolInitialized {
        authority: state.authority,
        ticket_price: state.ticket_price,
        round_duration: state.round_duration,
    });

    Ok(())
}

pub fn handler_user_vault(ctx: Context<InitializeUserVault>) -> Result<()> {
    let state = &mut ctx.accounts.state;
    state.user_pool_vault = ctx.accounts.user_pool_vault.key();
    Ok(())
}

pub fn handler_lp_vault(ctx: Context<InitializeLpVault>) -> Result<()> {
    let state = &mut ctx.accounts.state;
    state.lp_pool_vault = ctx.accounts.lp_pool_vault.key();
    Ok(())
}

pub fn handler_fee_vault(ctx: Context<InitializeFeeVault>) -> Result<()> {
    let state = &mut ctx.accounts.state;
    state.fee_vault = ctx.accounts.fee_vault.key();
    Ok(())
}

#[event]
pub struct ProtocolInitialized {
    pub authority: Pubkey,
    pub ticket_price: u64,
    pub round_duration: i64,
}
