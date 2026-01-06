use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

use crate::state::{JackpotState, ReferrerInfo};
use crate::errors::DollarDreamError;
use crate::utils::safe_add;

#[derive(Accounts)]
pub struct ClaimReferrerFees<'info> {
    #[account(
        seeds = [JackpotState::SEED],
        bump = state.bump
    )]
    pub state: Box<Account<'info, JackpotState>>,

    #[account(mut)]
    pub referrer: Signer<'info>,

    #[account(
        mut,
        seeds = [ReferrerInfo::SEED, referrer.key().as_ref()],
        bump = referrer_info.bump,
        has_one = referrer @ DollarDreamError::Unauthorized,
        constraint = referrer_info.fees_claimable > 0 @ DollarDreamError::NothingToClaim
    )]
    pub referrer_info: Box<Account<'info, ReferrerInfo>>,

    /// Referrer's USDC token account
    #[account(
        mut,
        constraint = referrer_token_account.mint == state.usdc_mint @ DollarDreamError::InvalidMint,
        constraint = referrer_token_account.owner == referrer.key() @ DollarDreamError::InvalidOwner
    )]
    pub referrer_token_account: Box<Account<'info, TokenAccount>>,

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

pub fn handler(ctx: Context<ClaimReferrerFees>) -> Result<()> {
    let amount = ctx.accounts.referrer_info.fees_claimable;

    let state_seeds = &[
        JackpotState::SEED,
        &[ctx.accounts.state.bump],
    ];
    let signer_seeds = &[&state_seeds[..]];

    // Transfer fees from fee vault to referrer
    let transfer_ctx = Transfer {
        from: ctx.accounts.fee_vault.to_account_info(),
        to: ctx.accounts.referrer_token_account.to_account_info(),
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

    // Update referrer info
    let referrer_info = &mut ctx.accounts.referrer_info;
    referrer_info.fees_claimable = 0;
    referrer_info.lifetime_fees = safe_add(referrer_info.lifetime_fees, amount)?;

    emit!(ReferrerFeesClaimed {
        referrer: ctx.accounts.referrer.key(),
        amount,
    });

    Ok(())
}

#[event]
pub struct ReferrerFeesClaimed {
    pub referrer: Pubkey,
    pub amount: u64,
}
