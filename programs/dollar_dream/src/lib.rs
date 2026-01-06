use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;
pub mod utils;

use instructions::*;

declare_id!("B4n2YuZaFbyRP6FfZdeH8sW6JwQ2xkPqgTBUJ5AC3NtD");

#[program]
pub mod dollar_dream {
    use super::*;

    /// Initialize the jackpot protocol state (Step 1)
    pub fn initialize_state(ctx: Context<InitializeState>, params: InitializeParams) -> Result<()> {
        instructions::initialize::handler_state(ctx, params)
    }

    /// Initialize the user pool vault (Step 2)
    pub fn initialize_user_vault(ctx: Context<InitializeUserVault>) -> Result<()> {
        instructions::initialize::handler_user_vault(ctx)
    }

    /// Initialize the LP pool vault (Step 3)
    pub fn initialize_lp_vault(ctx: Context<InitializeLpVault>) -> Result<()> {
        instructions::initialize::handler_lp_vault(ctx)
    }

    /// Initialize the fee vault (Step 4)
    pub fn initialize_fee_vault(ctx: Context<InitializeFeeVault>) -> Result<()> {
        instructions::initialize::handler_fee_vault(ctx)
    }

    /// Purchase lottery tickets (without referrer)
    pub fn purchase_tickets(ctx: Context<PurchaseTickets>, amount: u64) -> Result<()> {
        instructions::purchase_tickets::handler(ctx, amount)
    }

    /// Purchase lottery tickets with a referrer
    pub fn purchase_tickets_with_referrer(ctx: Context<PurchaseTicketsWithReferrer>, amount: u64) -> Result<()> {
        instructions::purchase_tickets::handler_with_referrer(ctx, amount)
    }

    /// Deposit as a Liquidity Provider
    pub fn lp_deposit(
        ctx: Context<LpDeposit>,
        amount: u64,
        risk_percentage: u8,
    ) -> Result<()> {
        instructions::lp_deposit::handler(ctx, amount, risk_percentage)
    }

    /// Adjust LP risk percentage
    pub fn lp_adjust_risk(ctx: Context<LpAdjustRisk>, new_risk_percentage: u8) -> Result<()> {
        instructions::lp_adjust_risk::handler(ctx, new_risk_percentage)
    }

    /// Initiate or complete LP withdrawal (2-step process)
    pub fn lp_withdraw(ctx: Context<LpWithdraw>) -> Result<()> {
        instructions::lp_withdraw::handler(ctx)
    }

    /// Request VRF randomness to determine winner
    pub fn request_randomness(ctx: Context<RequestRandomness>) -> Result<()> {
        instructions::request_randomness::handler(ctx)
    }

    /// Process VRF callback and settle the round
    pub fn fulfill_randomness(
        ctx: Context<FulfillRandomness>,
        user_count: u32,
        lp_count: u32,
    ) -> Result<()> {
        instructions::fulfill_randomness::handler(ctx, user_count, lp_count)
    }

    /// Claim jackpot winnings
    pub fn claim_winnings(ctx: Context<ClaimWinnings>) -> Result<()> {
        instructions::claim_winnings::handler(ctx)
    }

    /// Claim LP fees
    pub fn claim_lp_fees(ctx: Context<ClaimLpFees>) -> Result<()> {
        instructions::claim_lp_fees::handler(ctx)
    }

    /// Claim referrer fees
    pub fn claim_referrer_fees(ctx: Context<ClaimReferrerFees>) -> Result<()> {
        instructions::claim_referrer_fees::handler(ctx)
    }

    /// Update protocol configuration (admin only)
    pub fn update_config(ctx: Context<UpdateConfig>, params: UpdateConfigParams) -> Result<()> {
        instructions::update_config::handler(ctx, params)
    }

    /// Transfer authority to new address (admin only)
    pub fn transfer_authority(ctx: Context<TransferAuthority>) -> Result<()> {
        instructions::update_config::transfer_authority(ctx)
    }

    /// Pause the protocol (admin only)
    pub fn pause(ctx: Context<Pause>) -> Result<()> {
        instructions::pause::pause(ctx)
    }

    /// Unpause the protocol (admin only)
    pub fn unpause(ctx: Context<Pause>) -> Result<()> {
        instructions::pause::unpause(ctx)
    }

    /// Register as a referrer (creates ReferrerInfo account)
    pub fn register_referrer(ctx: Context<RegisterReferrer>) -> Result<()> {
        let referrer_info = &mut ctx.accounts.referrer_info;
        referrer_info.referrer = ctx.accounts.referrer.key();
        referrer_info.fees_claimable = 0;
        referrer_info.lifetime_fees = 0;
        referrer_info.lifetime_referrals = 0;
        referrer_info.bump = ctx.bumps.referrer_info;

        emit!(ReferrerRegistered {
            referrer: ctx.accounts.referrer.key(),
        });

        Ok(())
    }

    /// Set winner's claimable amount (internal use after fulfill_randomness)
    pub fn set_winner(ctx: Context<SetWinner>, amount: u64) -> Result<()> {
        let user_info = &mut ctx.accounts.user_info;
        user_info.winnings_claimable = utils::safe_add(user_info.winnings_claimable, amount)?;

        emit!(WinnerSet {
            winner: user_info.user,
            amount,
            round: ctx.accounts.state.current_round.saturating_sub(1),
        });

        Ok(())
    }

    /// Distribute LP fees after a round (called for each LP)
    pub fn distribute_lp_fees(ctx: Context<DistributeLpFees>, amount: u64) -> Result<()> {
        let lp_info = &mut ctx.accounts.lp_info;
        lp_info.fees_claimable = utils::safe_add(lp_info.fees_claimable, amount)?;

        Ok(())
    }

    /// Distribute winnings to LP after LP pool win (called for each LP)
    pub fn distribute_lp_winnings(ctx: Context<DistributeLpWinnings>, amount: u64) -> Result<()> {
        let lp_info = &mut ctx.accounts.lp_info;
        lp_info.winnings_pending = utils::safe_add(lp_info.winnings_pending, amount)?;
        lp_info.lifetime_winnings = utils::safe_add(lp_info.lifetime_winnings, amount)?;

        Ok(())
    }
}

// Additional account contexts

#[derive(Accounts)]
pub struct RegisterReferrer<'info> {
    #[account(mut)]
    pub referrer: Signer<'info>,

    #[account(
        init,
        payer = referrer,
        space = 8 + state::ReferrerInfo::INIT_SPACE,
        seeds = [state::ReferrerInfo::SEED, referrer.key().as_ref()],
        bump
    )]
    pub referrer_info: Account<'info, state::ReferrerInfo>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SetWinner<'info> {
    #[account(
        seeds = [state::JackpotState::SEED],
        bump = state.bump,
        constraint = authority.key() == state.authority @ errors::DollarDreamError::Unauthorized
    )]
    pub state: Account<'info, state::JackpotState>,

    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [state::UserInfo::SEED, user_info.user.as_ref()],
        bump = user_info.bump
    )]
    pub user_info: Account<'info, state::UserInfo>,
}

#[derive(Accounts)]
pub struct DistributeLpFees<'info> {
    #[account(
        seeds = [state::JackpotState::SEED],
        bump = state.bump,
        constraint = authority.key() == state.authority @ errors::DollarDreamError::Unauthorized
    )]
    pub state: Account<'info, state::JackpotState>,

    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [state::LpInfo::SEED, lp_info.lp.as_ref()],
        bump = lp_info.bump
    )]
    pub lp_info: Account<'info, state::LpInfo>,
}

#[derive(Accounts)]
pub struct DistributeLpWinnings<'info> {
    #[account(
        seeds = [state::JackpotState::SEED],
        bump = state.bump,
        constraint = authority.key() == state.authority @ errors::DollarDreamError::Unauthorized
    )]
    pub state: Account<'info, state::JackpotState>,

    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [state::LpInfo::SEED, lp_info.lp.as_ref()],
        bump = lp_info.bump
    )]
    pub lp_info: Account<'info, state::LpInfo>,
}

#[event]
pub struct ReferrerRegistered {
    pub referrer: Pubkey,
}

#[event]
pub struct WinnerSet {
    pub winner: Pubkey,
    pub amount: u64,
    pub round: u64,
}
