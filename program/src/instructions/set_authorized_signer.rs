use anchor_lang::prelude::*;
use crate::state::ProgramConfig;
use crate::errors::SpinBattlesError;

pub fn set_authorized_signer(
    ctx: Context<SetAuthorizedSigner>,
    new_signer: Pubkey,
) -> Result<()> {
    require!(
        new_signer != Pubkey::default(),
        SpinBattlesError::InvalidSigner
    );
    let old = ctx.accounts.config.authorized_signer;
    ctx.accounts.config.authorized_signer = new_signer;
    msg!("Authorized signer updated: {} -> {}", old, new_signer);
    Ok(())
}

#[derive(Accounts)]
pub struct SetAuthorizedSigner<'info> {
    #[account(
        mut,
        seeds = [b"config"],
        bump = config.bump,
        has_one = authority @ SpinBattlesError::Unauthorized
    )]
    pub config: Account<'info, ProgramConfig>,

    pub authority: Signer<'info>,
}
