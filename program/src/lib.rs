use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod state;
pub mod utils;

use instructions::*;

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod spinbattles_program {
    use super::*;

    /// Initialize the reward vault and set the authorized backend signer.
    pub fn initialize(ctx: Context<Initialize>, authorized_signer: Pubkey) -> Result<()> {
        instructions::initialize(ctx, authorized_signer)
    }

    /// Claim a battle reward.
    pub fn claim_reward(
        ctx: Context<ClaimReward>,
        battle_id_hash: [u8; 32],
        amount: u64,
        signature: [u8; 64],
    ) -> Result<()> {
        instructions::claim_reward(ctx, battle_id_hash, amount, signature)
    }

    /// Update the authorized signer (authority only).
    pub fn set_authorized_signer(
        ctx: Context<SetAuthorizedSigner>,
        new_signer: Pubkey,
    ) -> Result<()> {
        instructions::set_authorized_signer(ctx, new_signer)
    }
}
