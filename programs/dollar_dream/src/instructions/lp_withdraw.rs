use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

use crate::state::{JackpotState, LpInfo};
use crate::errors::DollarDreamError;
use crate::utils::safe_add;

#[derive(Accounts)]
pub struct LpWithdraw<'info> {
    #[account(
        mut,
        seeds = [JackpotState::SEED],
        bump = state.bump,
        constraint = !state.is_paused @ DollarDreamError::ProtocolPaused
    )]
    pub state: Box<Account<'info, JackpotState>>,

    #[account(mut)]
    pub lp: Signer<'info>,

    #[account(
        mut,
        seeds = [LpInfo::SEED, lp.key().as_ref()],
        bump = lp_info.bump,
        has_one = lp @ DollarDreamError::InvalidLpOwner,
        constraint = lp_info.is_active @ DollarDreamError::InvalidLpOwner
    )]
    pub lp_info: Box<Account<'info, LpInfo>>,

    /// LP's USDC token account
    #[account(
        mut,
        constraint = lp_token_account.mint == state.usdc_mint @ DollarDreamError::InvalidMint,
        constraint = lp_token_account.owner == lp.key() @ DollarDreamError::InvalidOwner
    )]
    pub lp_token_account: Box<Account<'info, TokenAccount>>,

    /// LP pool vault
    #[account(
        mut,
        seeds = [b"lp_pool_vault"],
        bump,
        constraint = lp_pool_vault.key() == state.lp_pool_vault @ DollarDreamError::InvalidVault
    )]
    pub lp_pool_vault: Box<Account<'info, TokenAccount>>,

    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<LpWithdraw>) -> Result<()> {
    let lp_info = &ctx.accounts.lp_info;
    let state = &ctx.accounts.state;

    if !lp_info.is_withdrawing {
        // Step 1: Initiate withdrawal
        // Mark as withdrawing, stake will be removed from pool after current round

        // Cannot initiate withdrawal during drawing
        require!(!state.is_drawing, DollarDreamError::DrawingInProgress);

        let lp_info = &mut ctx.accounts.lp_info;
        lp_info.is_withdrawing = true;
        lp_info.pending_risk_percentage = 0; // Set to 0 for next round

        // Remove stake from LP pool immediately since not in drawing
        let state = &mut ctx.accounts.state;
        state.lp_pool_total = state.lp_pool_total.saturating_sub(lp_info.stake);
        lp_info.stake = 0;

        emit!(WithdrawalInitiated {
            lp: lp_info.lp,
            principal: lp_info.principal,
        });

        Ok(())
    } else {
        // Step 2: Complete withdrawal - stake must be zero
        require!(lp_info.stake == 0, DollarDreamError::StakeStillActive);

        let amount_to_withdraw = safe_add(lp_info.principal, lp_info.winnings_pending)?;

        if amount_to_withdraw == 0 {
            // Nothing to withdraw, just clean up
            let lp_info = &mut ctx.accounts.lp_info;
            lp_info.is_withdrawing = false;
            lp_info.is_active = false;

            let state = &mut ctx.accounts.state;
            state.current_lp_count = state.current_lp_count.saturating_sub(1);

            return Ok(());
        }

        // Transfer funds back to LP
        let state_seeds = &[
            JackpotState::SEED,
            &[ctx.accounts.state.bump],
        ];
        let signer_seeds = &[&state_seeds[..]];

        let transfer_ctx = Transfer {
            from: ctx.accounts.lp_pool_vault.to_account_info(),
            to: ctx.accounts.lp_token_account.to_account_info(),
            authority: ctx.accounts.state.to_account_info(),
        };
        token::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                transfer_ctx,
                signer_seeds,
            ),
            amount_to_withdraw,
        )?;

        // Update LP info
        let withdrawn_principal = lp_info.principal;
        let withdrawn_winnings = lp_info.winnings_pending;

        let lp_info = &mut ctx.accounts.lp_info;
        lp_info.principal = 0;
        lp_info.winnings_pending = 0;
        lp_info.is_withdrawing = false;
        lp_info.is_active = false;

        // Update state
        let state = &mut ctx.accounts.state;
        state.current_lp_count = state.current_lp_count.saturating_sub(1);

        emit!(WithdrawalCompleted {
            lp: ctx.accounts.lp.key(),
            principal_withdrawn: withdrawn_principal,
            winnings_withdrawn: withdrawn_winnings,
        });

        Ok(())
    }
}

#[event]
pub struct WithdrawalInitiated {
    pub lp: Pubkey,
    pub principal: u64,
}

#[event]
pub struct WithdrawalCompleted {
    pub lp: Pubkey,
    pub principal_withdrawn: u64,
    pub winnings_withdrawn: u64,
}
