use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::{ProgramConfig, ClaimRecord};
use crate::errors::SpinBattlesError;
use crate::utils::verify_ed25519_signature;

pub fn claim_reward(
    ctx: Context<ClaimReward>,
    battle_id_hash: [u8; 32],
    amount: u64,
    signature: [u8; 64],
) -> Result<()> {
    let config = &ctx.accounts.config;
    let player = ctx.accounts.player.key();

    require!(amount > 0, SpinBattlesError::InvalidAmount);

    // Verify the backend authorized this exact claim
    // Message layout: player_pubkey (32) || battle_id_hash (32) || amount LE (8)
    let mut message = Vec::with_capacity(72);
    message.extend_from_slice(player.as_ref());
    message.extend_from_slice(&battle_id_hash);
    message.extend_from_slice(&amount.to_le_bytes());

    let valid = verify_ed25519_signature(
        &ctx.accounts.instructions.to_account_info(),
        &config.authorized_signer.to_bytes(),
        &message,
        &signature,
    );
    require!(valid, SpinBattlesError::InvalidBackendSignature);
    require!(
        ctx.accounts.player_token_account.owner == player,
        SpinBattlesError::InvalidPlayerTokenAccount
    );
    require!(
        ctx.accounts.player_token_account.mint == ctx.accounts.vault.mint,
        SpinBattlesError::InvalidPlayerTokenAccount
    );

    // Prevent double-claiming
    let claim_record = &mut ctx.accounts.claim_record;
    require!(!claim_record.claimed, SpinBattlesError::AlreadyClaimed);

    // Mark as claimed before transfer (checks-effects-interactions)
    claim_record.claimed = true;
    claim_record.player = player;
    claim_record.battle_id_hash = battle_id_hash;
    claim_record.amount = amount;
    claim_record.claimed_at = Clock::get()?.unix_timestamp;

    // Transfer tokens from vault to player
    let seeds = &[b"config".as_ref(), &[config.bump]];
    let signer_seeds = &[&seeds[..]];

    token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.vault.to_account_info(),
                to: ctx.accounts.player_token_account.to_account_info(),
                authority: ctx.accounts.config.to_account_info(),
            },
            signer_seeds,
        ),
        amount,
    )?;

    emit!(RewardClaimed {
        player,
        battle_id_hash,
        amount,
    });

    Ok(())
}

#[derive(Accounts)]
#[instruction(battle_id_hash: [u8; 32])]
pub struct ClaimReward<'info> {
    #[account(seeds = [b"config"], bump = config.bump)]
    pub config: Account<'info, ProgramConfig>,

    #[account(
        init,
        payer = player,
        space = 8 + ClaimRecord::LEN,
        seeds = [b"claim", player.key().as_ref(), &battle_id_hash],
        bump
    )]
    pub claim_record: Account<'info, ClaimRecord>,

    #[account(
        mut,
        constraint = vault.key() == config.vault @ SpinBattlesError::InvalidVault
    )]
    pub vault: Account<'info, TokenAccount>,

    #[account(mut)]
    pub player_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub player: Signer<'info>,

    /// CHECK: constrained to the Solana instructions sysvar account.
    #[account(address = anchor_lang::solana_program::sysvar::instructions::ID)]
    pub instructions: UncheckedAccount<'info>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[event]
pub struct RewardClaimed {
    pub player: Pubkey,
    pub battle_id_hash: [u8; 32],
    pub amount: u64,
}
