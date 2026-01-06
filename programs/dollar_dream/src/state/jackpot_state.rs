use anchor_lang::prelude::*;

/// Global state account storing all protocol-wide configuration and round state
/// Seeds: ["jackpot_state"]
#[account]
#[derive(InitSpace)]
pub struct JackpotState {
    /// Admin authority
    pub authority: Pubkey,
    /// USDC token mint
    pub usdc_mint: Pubkey,
    /// PDA holding user USDC
    pub user_pool_vault: Pubkey,
    /// PDA holding LP USDC
    pub lp_pool_vault: Pubkey,
    /// PDA holding collected fees
    pub fee_vault: Pubkey,

    // Pool totals (in USDC lamports, 6 decimals)
    /// Total net user entries
    pub user_pool_total: u64,
    /// Total LP stake in range
    pub lp_pool_total: u64,
    /// Accumulated LP fees this round
    pub lp_fees_total: u64,
    /// Accumulated referrer fees
    pub referrer_fees_total: u64,

    // Configuration (in basis points, 10000 = 100%)
    /// Price per ticket (1_000_000 = 1 USDC)
    pub ticket_price: u64,
    /// LP fee percentage (default: 2000 = 20%)
    pub lp_fee_bps: u16,
    /// Referrer fee percentage (default: 1000 = 10%)
    pub referrer_fee_bps: u16,
    /// Protocol fee (only if LP fees > threshold)
    pub protocol_fee_bps: u16,
    /// Padding for alignment
    pub _padding: u16,

    // Timing
    /// Seconds between drawings (default: 86400)
    pub round_duration: i64,
    /// Unix timestamp of last drawing
    pub last_jackpot_timestamp: i64,
    /// Monotonically increasing round number
    pub current_round: u64,

    // Limits
    /// Max number of LPs (gas limit protection)
    pub max_lp_count: u16,
    /// Current number of active LPs
    pub current_lp_count: u16,
    /// Max total LP stake
    pub lp_pool_cap: u64,
    /// Minimum LP deposit (250 USDC default = 250_000_000)
    pub min_lp_deposit: u64,

    // VRF
    /// VRF account for randomness requests
    pub vrf_account: Pubkey,
    /// Pending random value (32 bytes, all zeros if not pending)
    pub pending_randomness: [u8; 32],
    /// Whether randomness is pending
    pub has_pending_randomness: bool,

    // State flags
    /// True during VRF request/callback
    pub is_drawing: bool,
    /// Emergency pause flag
    pub is_paused: bool,

    // Stats
    /// Lifetime jackpots paid
    pub total_jackpots_paid: u64,
    /// Lifetime tickets sold
    pub total_tickets_sold: u64,

    /// PDA bump seed
    pub bump: u8,
}

impl JackpotState {
    pub const SEED: &'static [u8] = b"jackpot_state";

    /// Check if round has ended based on timestamp
    pub fn is_round_ended(&self, current_timestamp: i64) -> bool {
        let elapsed = current_timestamp - self.last_jackpot_timestamp;
        elapsed >= self.round_duration
    }

    /// Get the effective jackpot amount (max of user pool and LP pool)
    pub fn get_jackpot_amount(&self) -> u64 {
        std::cmp::max(self.user_pool_total, self.lp_pool_total)
    }
}
