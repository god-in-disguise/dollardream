use anchor_lang::prelude::*;
use crate::errors::DollarDreamError;

/// Calculate fee amount from a given amount and basis points
/// 10000 basis points = 100%
pub fn calculate_fee(amount: u64, bps: u16) -> Result<u64> {
    amount
        .checked_mul(bps as u64)
        .ok_or(error!(DollarDreamError::MathOverflow))?
        .checked_div(10000)
        .ok_or(error!(DollarDreamError::MathOverflow))
}

/// Safe addition
pub fn safe_add(a: u64, b: u64) -> Result<u64> {
    a.checked_add(b)
        .ok_or(error!(DollarDreamError::MathOverflow))
}

/// Safe subtraction
pub fn safe_sub(a: u64, b: u64) -> Result<u64> {
    a.checked_sub(b)
        .ok_or(error!(DollarDreamError::MathUnderflow))
}

/// Safe multiplication
pub fn safe_mul(a: u64, b: u64) -> Result<u64> {
    a.checked_mul(b)
        .ok_or(error!(DollarDreamError::MathOverflow))
}

/// Safe division
pub fn safe_div(a: u64, b: u64) -> Result<u64> {
    a.checked_div(b)
        .ok_or(error!(DollarDreamError::MathOverflow))
}

/// Calculate tickets from USDC amount (10000 tickets per ticket_price for precision)
pub fn calculate_tickets(amount: u64, ticket_price: u64) -> Result<u64> {
    let base_tickets = safe_div(amount, ticket_price)?;
    safe_mul(base_tickets, 10000)
}

/// Calculate stake amount from principal and risk percentage
pub fn calculate_stake(principal: u64, risk_percentage: u8) -> Result<u64> {
    principal
        .checked_mul(risk_percentage as u64)
        .ok_or(error!(DollarDreamError::MathOverflow))?
        .checked_div(100)
        .ok_or(error!(DollarDreamError::MathOverflow))
}

/// Calculate proportional share for LP distribution
pub fn calculate_proportional_share(
    total_amount: u64,
    lp_stake: u64,
    total_lp_pool: u64,
) -> Result<u64> {
    if total_lp_pool == 0 {
        return Ok(0);
    }

    // (total_amount * lp_stake) / total_lp_pool
    let numerator = safe_mul(total_amount, lp_stake)?;
    safe_div(numerator, total_lp_pool)
}
