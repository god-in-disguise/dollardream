use anchor_lang::prelude::*;

/// Per-referrer PDA tracking referral fees
/// Seeds: ["referrer_info", referrer_pubkey.as_ref()]
#[account]
#[derive(InitSpace)]
pub struct ReferrerInfo {
    /// Referrer's wallet address
    pub referrer: Pubkey,
    /// Fees available to claim
    pub fees_claimable: u64,
    /// Total fees ever earned
    pub lifetime_fees: u64,
    /// Count of tickets referred
    pub lifetime_referrals: u64,
    /// PDA bump seed
    pub bump: u8,
}

impl ReferrerInfo {
    pub const SEED: &'static [u8] = b"referrer_info";
}
