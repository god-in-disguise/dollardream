use anchor_lang::prelude::*;

/// Per-LP PDA tracking deposits and risk exposure
/// Seeds: ["lp_info", lp_pubkey.as_ref()]
#[account]
#[derive(InitSpace)]
pub struct LpInfo {
    /// LP's wallet address
    pub lp: Pubkey,
    /// Total deposited USDC
    pub principal: u64,
    /// Current stake in range (principal * risk%)
    pub stake: u64,
    /// 1-100, percentage of principal at risk
    pub risk_percentage: u8,
    /// For next round (if adjustment requested)
    pub pending_risk_percentage: u8,
    /// LP fees available to claim
    pub fees_claimable: u64,
    /// From round wins, added to principal
    pub winnings_pending: u64,
    /// Round when deposit occurred
    pub deposit_round: u64,
    /// Position is active
    pub is_active: bool,
    /// Withdrawal requested (2-step process)
    pub is_withdrawing: bool,
    /// Total fees ever earned
    pub lifetime_fees_earned: u64,
    /// Total winnings from LP wins
    pub lifetime_winnings: u64,
    /// PDA bump seed
    pub bump: u8,
}

impl LpInfo {
    pub const SEED: &'static [u8] = b"lp_info";

    /// Calculate the stake amount based on current principal and risk
    pub fn calculate_stake(&self) -> u64 {
        self.principal
            .checked_mul(self.risk_percentage as u64)
            .and_then(|v| v.checked_div(100))
            .unwrap_or(0)
    }

    /// Apply pending risk percentage for new round
    pub fn apply_pending_risk(&mut self) {
        if self.pending_risk_percentage > 0 {
            self.risk_percentage = self.pending_risk_percentage;
            self.pending_risk_percentage = 0;
        }
        self.stake = self.calculate_stake();
    }
}
