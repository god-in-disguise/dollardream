use anchor_lang::prelude::*;

use crate::state::JackpotState;
use crate::errors::DollarDreamError;

#[derive(AnchorSerialize, AnchorDeserialize, Default)]
pub struct UpdateConfigParams {
    /// New ticket price (None to keep current)
    pub ticket_price: Option<u64>,
    /// New LP fee in basis points (None to keep current)
    pub lp_fee_bps: Option<u16>,
    /// New referrer fee in basis points (None to keep current)
    pub referrer_fee_bps: Option<u16>,
    /// New protocol fee in basis points (None to keep current)
    pub protocol_fee_bps: Option<u16>,
    /// New round duration in seconds (None to keep current)
    pub round_duration: Option<i64>,
    /// New max LP count (None to keep current)
    pub max_lp_count: Option<u16>,
    /// New LP pool cap (None to keep current)
    pub lp_pool_cap: Option<u64>,
    /// New minimum LP deposit (None to keep current)
    pub min_lp_deposit: Option<u64>,
}

#[derive(Accounts)]
pub struct UpdateConfig<'info> {
    #[account(
        mut,
        seeds = [JackpotState::SEED],
        bump = state.bump,
        constraint = !state.is_drawing @ DollarDreamError::DrawingInProgress
    )]
    pub state: Box<Account<'info, JackpotState>>,

    #[account(
        constraint = authority.key() == state.authority @ DollarDreamError::Unauthorized
    )]
    pub authority: Signer<'info>,
}

pub fn handler(ctx: Context<UpdateConfig>, params: UpdateConfigParams) -> Result<()> {
    let state = &mut ctx.accounts.state;

    // Update ticket price
    if let Some(ticket_price) = params.ticket_price {
        require!(ticket_price > 0, DollarDreamError::InvalidAmount);
        state.ticket_price = ticket_price;
    }

    // Update LP fee
    if let Some(lp_fee_bps) = params.lp_fee_bps {
        let referrer_fee = params.referrer_fee_bps.unwrap_or(state.referrer_fee_bps);
        require!(
            lp_fee_bps + referrer_fee <= 5000,
            DollarDreamError::InvalidAmount
        );
        state.lp_fee_bps = lp_fee_bps;
    }

    // Update referrer fee
    if let Some(referrer_fee_bps) = params.referrer_fee_bps {
        let lp_fee = params.lp_fee_bps.unwrap_or(state.lp_fee_bps);
        require!(
            lp_fee + referrer_fee_bps <= 5000,
            DollarDreamError::InvalidAmount
        );
        state.referrer_fee_bps = referrer_fee_bps;
    }

    // Update protocol fee
    if let Some(protocol_fee_bps) = params.protocol_fee_bps {
        require!(protocol_fee_bps <= 1000, DollarDreamError::InvalidAmount); // Max 10%
        state.protocol_fee_bps = protocol_fee_bps;
    }

    // Update round duration
    if let Some(round_duration) = params.round_duration {
        require!(round_duration >= 60, DollarDreamError::InvalidAmount); // Min 1 minute
        state.round_duration = round_duration;
    }

    // Update max LP count
    if let Some(max_lp_count) = params.max_lp_count {
        require!(
            max_lp_count >= state.current_lp_count,
            DollarDreamError::InvalidAmount
        );
        state.max_lp_count = max_lp_count;
    }

    // Update LP pool cap
    if let Some(lp_pool_cap) = params.lp_pool_cap {
        require!(
            lp_pool_cap >= state.lp_pool_total,
            DollarDreamError::InvalidAmount
        );
        state.lp_pool_cap = lp_pool_cap;
    }

    // Update minimum LP deposit
    if let Some(min_lp_deposit) = params.min_lp_deposit {
        state.min_lp_deposit = min_lp_deposit;
    }

    emit!(ConfigUpdated {
        authority: ctx.accounts.authority.key(),
        ticket_price: state.ticket_price,
        lp_fee_bps: state.lp_fee_bps,
        referrer_fee_bps: state.referrer_fee_bps,
        round_duration: state.round_duration,
    });

    Ok(())
}

/// Transfer authority to a new address
#[derive(Accounts)]
pub struct TransferAuthority<'info> {
    #[account(
        mut,
        seeds = [JackpotState::SEED],
        bump = state.bump
    )]
    pub state: Box<Account<'info, JackpotState>>,

    #[account(
        constraint = authority.key() == state.authority @ DollarDreamError::Unauthorized
    )]
    pub authority: Signer<'info>,

    /// CHECK: New authority address
    pub new_authority: AccountInfo<'info>,
}

pub fn transfer_authority(ctx: Context<TransferAuthority>) -> Result<()> {
    let state = &mut ctx.accounts.state;
    let old_authority = state.authority;
    state.authority = ctx.accounts.new_authority.key();

    emit!(AuthorityTransferred {
        old_authority,
        new_authority: state.authority,
    });

    Ok(())
}

#[event]
pub struct ConfigUpdated {
    pub authority: Pubkey,
    pub ticket_price: u64,
    pub lp_fee_bps: u16,
    pub referrer_fee_bps: u16,
    pub round_duration: i64,
}

#[event]
pub struct AuthorityTransferred {
    pub old_authority: Pubkey,
    pub new_authority: Pubkey,
}
