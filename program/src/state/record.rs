use anchor_lang::prelude::*;

#[account]
pub struct ClaimRecord {
    pub claimed: bool,
    pub player: Pubkey,
    pub battle_id_hash: [u8; 32],
    pub amount: u64,
    pub claimed_at: i64,
}

impl ClaimRecord {
    pub const LEN: usize = 1 + 32 + 32 + 8 + 8;
}
