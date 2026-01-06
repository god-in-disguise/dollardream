use anchor_lang::prelude::*;

use crate::state::JackpotState;
use crate::errors::DollarDreamError;

#[derive(Accounts)]
pub struct Pause<'info> {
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
}

/// Pause the protocol - stops all ticket purchases and LP deposits
pub fn pause(ctx: Context<Pause>) -> Result<()> {
    let state = &mut ctx.accounts.state;

    require!(!state.is_paused, DollarDreamError::ProtocolPaused);

    state.is_paused = true;

    emit!(ProtocolPaused {
        authority: ctx.accounts.authority.key(),
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}

/// Unpause the protocol - resumes normal operations
pub fn unpause(ctx: Context<Pause>) -> Result<()> {
    let state = &mut ctx.accounts.state;

    require!(state.is_paused, DollarDreamError::InvalidAmount); // Not paused error

    state.is_paused = false;

    emit!(ProtocolUnpaused {
        authority: ctx.accounts.authority.key(),
        timestamp: Clock::get()?.unix_timestamp,
    });

    Ok(())
}

#[event]
pub struct ProtocolPaused {
    pub authority: Pubkey,
    pub timestamp: i64,
}

#[event]
pub struct ProtocolUnpaused {
    pub authority: Pubkey,
    pub timestamp: i64,
}
