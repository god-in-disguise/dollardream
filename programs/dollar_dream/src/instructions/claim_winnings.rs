use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

use crate::state::{JackpotState, UserInfo};
use crate::errors::DollarDreamError;
use crate::utils::safe_add;

#[derive(Accounts)]
pub struct ClaimWinnings<'info> {
    #[account(
        seeds = [JackpotState::SEED],
        bump = state.bump
    )]
    pub state: Box<Account<'info, JackpotState>>,

    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [UserInfo::SEED, user.key().as_ref()],
        bump = user_info.bump,
        has_one = user @ DollarDreamError::InvalidUserOwner,
        constraint = user_info.winnings_claimable > 0 @ DollarDreamError::NothingToClaim
    )]
    pub user_info: Box<Account<'info, UserInfo>>,

    /// User's USDC token account
    #[account(
        mut,
        constraint = user_token_account.mint == state.usdc_mint @ DollarDreamError::InvalidMint,
        constraint = user_token_account.owner == user.key() @ DollarDreamError::InvalidOwner
    )]
    pub user_token_account: Box<Account<'info, TokenAccount>>,

    /// User pool vault (where jackpot funds are held)
    #[account(
        mut,
        seeds = [b"user_pool_vault"],
        bump,
        constraint = user_pool_vault.key() == state.user_pool_vault @ DollarDreamError::InvalidVault
    )]
    pub user_pool_vault: Box<Account<'info, TokenAccount>>,

    /// LP pool vault (for jackpot claims)
    #[account(
        mut,
        seeds = [b"lp_pool_vault"],
        bump,
        constraint = lp_pool_vault.key() == state.lp_pool_vault @ DollarDreamError::InvalidVault
    )]
    pub lp_pool_vault: Box<Account<'info, TokenAccount>>,

    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<ClaimWinnings>) -> Result<()> {
    let amount = ctx.accounts.user_info.winnings_claimable;

    // Determine which vault to pull from based on available balance
    // In most cases, jackpot winnings come from LP pool when user wins
    let state_seeds = &[
        JackpotState::SEED,
        &[ctx.accounts.state.bump],
    ];
    let signer_seeds = &[&state_seeds[..]];

    // Try LP pool first (jackpot wins), then user pool (high volume wins)
    let lp_vault_balance = ctx.accounts.lp_pool_vault.amount;
    let user_vault_balance = ctx.accounts.user_pool_vault.amount;

    let (source_vault, transfer_amount) = if lp_vault_balance >= amount {
        (&ctx.accounts.lp_pool_vault, amount)
    } else if user_vault_balance >= amount {
        (&ctx.accounts.user_pool_vault, amount)
    } else {
        // Split between vaults if needed
        let from_lp = std::cmp::min(lp_vault_balance, amount);
        let from_user = amount.saturating_sub(from_lp);

        if from_lp > 0 {
            let transfer_lp = Transfer {
                from: ctx.accounts.lp_pool_vault.to_account_info(),
                to: ctx.accounts.user_token_account.to_account_info(),
                authority: ctx.accounts.state.to_account_info(),
            };
            token::transfer(
                CpiContext::new_with_signer(
                    ctx.accounts.token_program.to_account_info(),
                    transfer_lp,
                    signer_seeds,
                ),
                from_lp,
            )?;
        }

        if from_user > 0 {
            let transfer_user = Transfer {
                from: ctx.accounts.user_pool_vault.to_account_info(),
                to: ctx.accounts.user_token_account.to_account_info(),
                authority: ctx.accounts.state.to_account_info(),
            };
            token::transfer(
                CpiContext::new_with_signer(
                    ctx.accounts.token_program.to_account_info(),
                    transfer_user,
                    signer_seeds,
                ),
                from_user,
            )?;
        }

        // Update user info and emit event
        let user_info = &mut ctx.accounts.user_info;
        user_info.winnings_claimable = 0;
        user_info.lifetime_winnings = safe_add(user_info.lifetime_winnings, amount)?;

        emit!(WinningsClaimed {
            user: ctx.accounts.user.key(),
            amount,
        });

        return Ok(());
    };

    // Single vault transfer
    let transfer_ctx = Transfer {
        from: source_vault.to_account_info(),
        to: ctx.accounts.user_token_account.to_account_info(),
        authority: ctx.accounts.state.to_account_info(),
    };
    token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            transfer_ctx,
            signer_seeds,
        ),
        transfer_amount,
    )?;

    // Update user info
    let user_info = &mut ctx.accounts.user_info;
    user_info.winnings_claimable = 0;
    user_info.lifetime_winnings = safe_add(user_info.lifetime_winnings, amount)?;

    emit!(WinningsClaimed {
        user: ctx.accounts.user.key(),
        amount,
    });

    Ok(())
}

#[event]
pub struct WinningsClaimed {
    pub user: Pubkey,
    pub amount: u64,
}
