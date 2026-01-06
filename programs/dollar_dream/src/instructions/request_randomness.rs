use anchor_lang::prelude::*;

use crate::state::JackpotState;
use crate::errors::DollarDreamError;

/// ORAO VRF Program ID (mainnet) - VRFzZoJdhFWL8rkvu87LpKM3RbcVezpMEc6X5GVDr7y
/// Base58 decoded to bytes
pub const ORAO_VRF_PROGRAM_ID: Pubkey = Pubkey::new_from_array([
    0x09, 0xb2, 0xc1, 0x66, 0x21, 0x7a, 0x96, 0x30,
    0x8d, 0x19, 0x5f, 0x8a, 0x45, 0x9e, 0x58, 0x8c,
    0x5e, 0x94, 0x63, 0x4c, 0xc1, 0x4c, 0x14, 0xa4,
    0x38, 0xfa, 0x8f, 0x35, 0x2f, 0xf1, 0x4c, 0x1f,
]);

#[derive(Accounts)]
pub struct RequestRandomness<'info> {
    #[account(
        mut,
        seeds = [JackpotState::SEED],
        bump = state.bump,
        constraint = !state.is_paused @ DollarDreamError::ProtocolPaused,
        constraint = !state.is_drawing @ DollarDreamError::DrawingInProgress
    )]
    pub state: Box<Account<'info, JackpotState>>,

    #[account(mut)]
    pub payer: Signer<'info>,

    /// CHECK: VRF network state account
    #[account(mut)]
    pub network_state: AccountInfo<'info>,

    /// CHECK: VRF treasury account
    #[account(mut)]
    pub treasury: AccountInfo<'info>,

    /// CHECK: Randomness request account (will be initialized by VRF program)
    #[account(mut)]
    pub randomness_account: AccountInfo<'info>,

    /// CHECK: ORAO VRF program
    #[account(address = ORAO_VRF_PROGRAM_ID @ DollarDreamError::InvalidVrfProgram)]
    pub vrf_program: AccountInfo<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<RequestRandomness>) -> Result<()> {
    let clock = Clock::get()?;
    let state = &ctx.accounts.state;

    // Validate round has ended
    require!(
        state.is_round_ended(clock.unix_timestamp),
        DollarDreamError::RoundNotComplete
    );

    // Handle edge case: no tickets purchased
    if state.user_pool_total == 0 {
        // Skip drawing - no winner, just advance round
        let state = &mut ctx.accounts.state;
        state.current_round = state.current_round.saturating_add(1);
        state.last_jackpot_timestamp = clock.unix_timestamp;

        emit!(RoundSkipped {
            round: state.current_round.saturating_sub(1),
            reason: "No tickets purchased".to_string(),
        });

        return Ok(());
    }

    // Lock the round for drawing
    let state = &mut ctx.accounts.state;
    state.is_drawing = true;
    state.vrf_account = ctx.accounts.randomness_account.key();

    // Request randomness via CPI to ORAO VRF
    // Note: In production, you would use the actual ORAO SDK CPI call here
    // This is a placeholder showing the pattern

    /*
    use orao_solana_vrf::cpi::{accounts::RequestV2, request_v2};

    let cpi_accounts = RequestV2 {
        payer: ctx.accounts.payer.to_account_info(),
        network_state: ctx.accounts.network_state.to_account_info(),
        treasury: ctx.accounts.treasury.to_account_info(),
        request: ctx.accounts.randomness_account.to_account_info(),
        system_program: ctx.accounts.system_program.to_account_info(),
    };

    let cpi_ctx = CpiContext::new(
        ctx.accounts.vrf_program.to_account_info(),
        cpi_accounts,
    );

    request_v2(cpi_ctx, [0u8; 32])?;
    */

    emit!(RandomnessRequested {
        round: state.current_round,
        timestamp: clock.unix_timestamp,
        user_pool: state.user_pool_total,
        lp_pool: state.lp_pool_total,
    });

    Ok(())
}

#[event]
pub struct RandomnessRequested {
    pub round: u64,
    pub timestamp: i64,
    pub user_pool: u64,
    pub lp_pool: u64,
}

#[event]
pub struct RoundSkipped {
    pub round: u64,
    pub reason: String,
}
