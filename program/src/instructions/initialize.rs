use anchor_lang::prelude::*;
use anchor_spl::token::{Token, TokenAccount};
use crate::state::ProgramConfig;
use crate::errors::SpinBattlesError;

pub fn initialize(ctx: Context<Initialize>, authorized_signer: Pubkey) -> Result<()> {
    require!(
        authorized_signer != Pubkey::default(),
        SpinBattlesError::InvalidSigner
    );

    let config = &mut ctx.accounts.config;
    config.authority = ctx.accounts.authority.key();
    config.authorized_signer = authorized_signer;
    config.vault = ctx.accounts.vault.key();
    config.bump = ctx.bumps.config;

    msg!(
        "SpinBattles program initialized. Authorized signer: {}",
        authorized_signer
    );
    Ok(())
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = authority,
        space = 8 + ProgramConfig::LEN,
        seeds = [b"config"],
        bump
    )]
    pub config: Account<'info, ProgramConfig>,

    /// CHECK: the account is checked for vault owner by the config account
    #[account(
        mut,
        constraint = vault.owner == config.key() @ SpinBattlesError::InvalidVault
    )]
    pub vault: Account<'info, TokenAccount>,

    #[account(mut)]
    pub authority: Signer<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
}
