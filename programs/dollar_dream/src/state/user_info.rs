use anchor_lang::prelude::*;

/// Per-user PDA tracking ticket purchases and winnings
/// Seeds: ["user_info", user_pubkey.as_ref()]
#[account]
#[derive(InitSpace)]
pub struct UserInfo {
    /// User's wallet address
    pub user: Pubkey,
    /// Tickets * 10000 (for precision)
    pub tickets_purchased_bps: u64,
    /// USDC winnings available to claim
    pub winnings_claimable: u64,
    /// Round these tickets belong to
    pub current_round: u64,
    /// Total tickets ever purchased
    pub lifetime_tickets: u64,
    /// Total winnings ever claimed
    pub lifetime_winnings: u64,
    /// Has tickets in current round
    pub is_active: bool,
    /// PDA bump seed
    pub bump: u8,
}

impl UserInfo {
    pub const SEED: &'static [u8] = b"user_info";

    /// Reset user's round-specific data for a new round
    pub fn reset_for_new_round(&mut self, new_round: u64) {
        if self.current_round != new_round {
            self.tickets_purchased_bps = 0;
            self.current_round = new_round;
            self.is_active = false;
        }
    }
}
