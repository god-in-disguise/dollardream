use anchor_lang::prelude::*;

/// Historical record of a completed round
/// Seeds: ["round_history", round_number.to_le_bytes()]
#[account]
#[derive(InitSpace)]
pub struct RoundHistory {
    /// Round number
    pub round_number: u64,
    /// Winner address (None if LPs won)
    pub winner: Option<Pubkey>,
    /// Amount won
    pub jackpot_amount: u64,
    /// Total user pool at drawing
    pub user_pool_total: u64,
    /// Total LP pool at drawing
    pub lp_pool_total: u64,
    /// Total tickets sold
    pub total_tickets: u64,
    /// VRF random value used
    pub random_value: [u8; 32],
    /// Unix timestamp of drawing
    pub timestamp: i64,
    /// PDA bump seed
    pub bump: u8,
}

impl RoundHistory {
    pub const SEED: &'static [u8] = b"round_history";
}
