use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

use crate::state::{JackpotState, LpInfo};
use crate::errors::DollarDreamError;
use crate::utils::safe_add;

#[derive(Accounts)]
pub struct ClaimLpFees<'info> {
    #[account(
        seeds = [JackpotState::SEED],
        bump = state.bump
    )]
    pub state: Box<Account<'info, JackpotState>>,

    #[account(mut)]
    pub lp: Signer<'info>,

    #[account(
        mut,
        seeds = [LpInfo::SEED, lp.key().as_ref()],
        bump = lp_info.bump,
        has_one = lp @ DollarDreamError::InvalidLpOwner,
        constraint = lp_info.fees_claimable > 0 @ DollarDreamError::NothingToClaim
    )]
    pub lp_info: Box<Account<'info, LpInfo>>,

    /// LP's USDC token account
    #[account(
        mut,
        constraint = lp_token_account.mint == state.usdc_mint @ DollarDreamError::InvalidMint,
        constraint = lp_token_account.owner == lp.key() @ DollarDreamError::InvalidOwner
    )]
    pub lp_token_account: Box<Account<'info, TokenAccount>>,

    /// Fee vault
    #[account(
        mut,
        seeds = [b"fee_vault"],
        bump,
        constraint = fee_vault.key() == state.fee_vault @ DollarDreamError::InvalidVault
    )]
    pub fee_vault: Box<Account<'info, TokenAccount>>,

    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<ClaimLpFees>) -> Result<()> {
    let amount = ctx.accounts.lp_info.fees_claimable;

    let state_seeds = &[
        JackpotState::SEED,
        &[ctx.accounts.state.bump],
    ];
    let signer_seeds = &[&state_seeds[..]];

    // Transfer fees from fee vault to LP
    let transfer_ctx = Transfer {
        from: ctx.accounts.fee_vault.to_account_info(),
        to: ctx.accounts.lp_token_account.to_account_info(),
        authority: ctx.accounts.state.to_account_info(),
    };
    token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            transfer_ctx,
            signer_seeds,
        ),
        amount,
    )?;

    // Update LP info
    let lp_info = &mut ctx.accounts.lp_info;
    lp_info.fees_claimable = 0;
    lp_info.lifetime_fees_earned = safe_add(lp_info.lifetime_fees_earned, amount)?;

    emit!(LpFeesClaimed {
        lp: ctx.accounts.lp.key(),
        amount,
    });

    Ok(())
}

#[event]
pub struct LpFeesClaimed {
    pub lp: Pubkey,
    pub amount: u64,
}
