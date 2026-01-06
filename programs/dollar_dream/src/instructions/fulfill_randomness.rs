use anchor_lang::prelude::*;
use anchor_spl::token::{Token, TokenAccount};

use crate::state::{JackpotState, UserInfo, LpInfo, RoundHistory};
use crate::errors::DollarDreamError;
use crate::utils::{safe_add, safe_div, safe_mul};
use crate::instructions::request_randomness::ORAO_VRF_PROGRAM_ID;

#[derive(Accounts)]
pub struct FulfillRandomness<'info> {
    #[account(
        mut,
        seeds = [JackpotState::SEED],
        bump = state.bump,
        constraint = state.is_drawing @ DollarDreamError::NotInDrawingState
    )]
    pub state: Box<Account<'info, JackpotState>>,

    /// CHECK: Randomness account from VRF - must match state.vrf_account
    #[account(
        constraint = randomness_account.key() == state.vrf_account @ DollarDreamError::InvalidVrfProgram
    )]
    pub randomness_account: AccountInfo<'info>,

    /// CHECK: ORAO VRF program
    #[account(address = ORAO_VRF_PROGRAM_ID @ DollarDreamError::InvalidVrfProgram)]
    pub vrf_program: AccountInfo<'info>,

    /// User pool vault
    #[account(
        mut,
        seeds = [b"user_pool_vault"],
        bump,
        constraint = user_pool_vault.key() == state.user_pool_vault @ DollarDreamError::InvalidVault
    )]
    pub user_pool_vault: Box<Account<'info, TokenAccount>>,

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

/// Remaining accounts should contain:
/// - For user pool iteration: All UserInfo accounts with tickets in current round
/// - For LP pool iteration: All active LpInfo accounts
/// Order: [UserInfo accounts...] [LpInfo accounts...]
pub fn handler(ctx: Context<FulfillRandomness>, user_count: u32, lp_count: u32) -> Result<()> {
    // Extract random value from VRF account
    // In production, this would deserialize the ORAO randomness account
    // For now, we use a placeholder pattern

    let randomness_data = ctx.accounts.randomness_account.try_borrow_data()?;

    // ORAO returns 64 bytes of randomness, we use first 32
    // Skip discriminator (8 bytes) and other fields to get to randomness
    // This offset may vary based on ORAO account structure
    let randomness: [u8; 32] = if randomness_data.len() >= 72 {
        randomness_data[40..72].try_into().unwrap_or([0u8; 32])
    } else {
        return err!(DollarDreamError::RandomnessNotFulfilled);
    };

    // Verify randomness is not empty
    require!(
        randomness != [0u8; 32],
        DollarDreamError::RandomnessNotFulfilled
    );

    let state = &ctx.accounts.state;

    // Calculate ticket pools
    let user_tickets_bps = safe_div(
        safe_mul(state.user_pool_total, 10000)?,
        state.ticket_price,
    )?;

    let lp_tickets_bps = safe_div(
        safe_mul(state.lp_pool_total, 10000)?,
        state.ticket_price,
    )?;

    // Total tickets is the max of user and LP tickets (for probability calculation)
    let total_tickets_bps = std::cmp::max(user_tickets_bps, lp_tickets_bps);

    if total_tickets_bps == 0 {
        // Edge case: no tickets at all (shouldn't happen if we have user_pool > 0)
        let state = &mut ctx.accounts.state;
        state.is_drawing = false;
        state.current_round = state.current_round.saturating_add(1);
        state.last_jackpot_timestamp = Clock::get()?.unix_timestamp;
        return Ok(());
    }

    // Generate winning ticket index
    let random_u64 = u64::from_le_bytes(randomness[0..8].try_into().unwrap());
    let winning_ticket = random_u64 % total_tickets_bps;

    // Parse remaining accounts
    let remaining_accounts = &ctx.remaining_accounts;
    let user_accounts = &remaining_accounts[0..(user_count as usize)];
    let lp_accounts = &remaining_accounts[(user_count as usize)..((user_count + lp_count) as usize)];

    // Determine outcome and process
    let clock = Clock::get()?;
    let round = state.current_round;
    let user_pool = state.user_pool_total;
    let lp_pool = state.lp_pool_total;

    if user_tickets_bps > lp_tickets_bps {
        // CASE 1: High volume - player guaranteed to win
        // Winner gets entire user pool
        let winner = find_winning_user(user_accounts, winning_ticket % user_tickets_bps, round)?;

        emit!(RoundCompleted {
            round,
            outcome: "USER_WIN_HIGH_VOLUME".to_string(),
            winner: Some(winner),
            jackpot_amount: user_pool,
            user_pool_total: user_pool,
            lp_pool_total: lp_pool,
            winning_ticket,
            randomness,
        });

        // Mark winner's claimable amount (actual transfer happens in claim_winnings)
        // This would be done via a separate instruction or remaining accounts iteration

    } else if winning_ticket < user_tickets_bps {
        // CASE 2: Player wins jackpot (LP pool)
        let winner = find_winning_user(user_accounts, winning_ticket, round)?;

        emit!(RoundCompleted {
            round,
            outcome: "USER_WIN_JACKPOT".to_string(),
            winner: Some(winner),
            jackpot_amount: lp_pool,
            user_pool_total: user_pool,
            lp_pool_total: lp_pool,
            winning_ticket,
            randomness,
        });

        // Winner gets LP pool, LPs get user pool as compensation

    } else {
        // CASE 3: LPs win - distribute user pool proportionally
        emit!(RoundCompleted {
            round,
            outcome: "LP_WIN".to_string(),
            winner: None,
            jackpot_amount: user_pool,
            user_pool_total: user_pool,
            lp_pool_total: lp_pool,
            winning_ticket,
            randomness,
        });

        // Distribute user pool to LPs proportionally (done via separate process)
    }

    // Reset state for next round
    let state = &mut ctx.accounts.state;
    state.pending_randomness = randomness;
    state.has_pending_randomness = true;
    state.user_pool_total = 0;
    state.lp_fees_total = 0;
    state.referrer_fees_total = 0;
    state.current_round = state.current_round.saturating_add(1);
    state.last_jackpot_timestamp = clock.unix_timestamp;
    state.is_drawing = false;
    state.total_jackpots_paid = safe_add(
        state.total_jackpots_paid,
        std::cmp::max(user_pool, lp_pool),
    )?;

    Ok(())
}

/// Find the winning user based on ticket index
fn find_winning_user(
    user_accounts: &[AccountInfo],
    winning_ticket: u64,
    current_round: u64,
) -> Result<Pubkey> {
    let mut cumulative_tickets: u64 = 0;

    for account in user_accounts {
        let data = account.try_borrow_data()?;
        if data.len() < 8 + UserInfo::INIT_SPACE {
            continue;
        }

        // Deserialize UserInfo (skip 8-byte discriminator)
        let user_info = UserInfo::try_deserialize(&mut &data[..])?;

        // Only count active users in current round
        if user_info.is_active && user_info.current_round == current_round {
            let next_cumulative = cumulative_tickets
                .checked_add(user_info.tickets_purchased_bps)
                .ok_or(error!(DollarDreamError::MathOverflow))?;

            if winning_ticket >= cumulative_tickets && winning_ticket < next_cumulative {
                return Ok(user_info.user);
            }

            cumulative_tickets = next_cumulative;
        }
    }

    // If we get here, something went wrong with the iteration
    err!(DollarDreamError::MathOverflow)
}

#[event]
pub struct RoundCompleted {
    pub round: u64,
    pub outcome: String,
    pub winner: Option<Pubkey>,
    pub jackpot_amount: u64,
    pub user_pool_total: u64,
    pub lp_pool_total: u64,
    pub winning_ticket: u64,
    pub randomness: [u8; 32],
}
