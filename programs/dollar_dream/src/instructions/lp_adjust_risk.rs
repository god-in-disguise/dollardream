use anchor_lang::prelude::*;

use crate::state::{JackpotState, LpInfo};
use crate::errors::DollarDreamError;
use crate::utils::{safe_add, calculate_stake};

#[derive(Accounts)]
pub struct LpAdjustRisk<'info> {
    #[account(
        mut,
        seeds = [JackpotState::SEED],
        bump = state.bump,
        constraint = !state.is_paused @ DollarDreamError::ProtocolPaused
    )]
    pub state: Box<Account<'info, JackpotState>>,

    pub lp: Signer<'info>,

    #[account(
        mut,
        seeds = [LpInfo::SEED, lp.key().as_ref()],
        bump = lp_info.bump,
        has_one = lp @ DollarDreamError::InvalidLpOwner,
        constraint = lp_info.is_active @ DollarDreamError::InvalidLpOwner
    )]
    pub lp_info: Box<Account<'info, LpInfo>>,
}

pub fn handler(ctx: Context<LpAdjustRisk>, new_risk_percentage: u8) -> Result<()> {
    // Validate risk percentage (1-100)
    require!(
        new_risk_percentage >= 1 && new_risk_percentage <= 100,
        DollarDreamError::InvalidRiskPercentage
    );

    let state = &ctx.accounts.state;
    let lp_info = &ctx.accounts.lp_info;

    // Calculate new stake
    let new_stake = calculate_stake(lp_info.principal, new_risk_percentage)?;

    // Check LP pool cap with new stake
    let current_pool_without_lp = state.lp_pool_total.saturating_sub(lp_info.stake);
    let new_pool_total = safe_add(current_pool_without_lp, new_stake)?;
    require!(
        new_pool_total <= state.lp_pool_cap,
        DollarDreamError::LpPoolCapExceeded
    );

    // If drawing is in progress, set pending risk for next round
    // Otherwise, apply immediately
    let state = &mut ctx.accounts.state;
    let lp_info = &mut ctx.accounts.lp_info;

    if state.is_drawing {
        // Risk change will be applied after current round completes
        lp_info.pending_risk_percentage = new_risk_percentage;

        emit!(LpRiskAdjustmentPending {
            lp: lp_info.lp,
            current_risk: lp_info.risk_percentage,
            pending_risk: new_risk_percentage,
        });
    } else {
        // Apply immediately
        let old_stake = lp_info.stake;
        lp_info.risk_percentage = new_risk_percentage;
        lp_info.stake = new_stake;
        lp_info.pending_risk_percentage = 0;

        // Update LP pool total
        state.lp_pool_total = state.lp_pool_total.saturating_sub(old_stake);
        state.lp_pool_total = safe_add(state.lp_pool_total, new_stake)?;

        emit!(LpRiskAdjusted {
            lp: lp_info.lp,
            old_risk: lp_info.risk_percentage,
            new_risk: new_risk_percentage,
            new_stake,
        });
    }

    Ok(())
}

#[event]
pub struct LpRiskAdjusted {
    pub lp: Pubkey,
    pub old_risk: u8,
    pub new_risk: u8,
    pub new_stake: u64,
}

#[event]
pub struct LpRiskAdjustmentPending {
    pub lp: Pubkey,
    pub current_risk: u8,
    pub pending_risk: u8,
}
