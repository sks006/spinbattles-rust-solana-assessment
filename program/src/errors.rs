use anchor_lang::prelude::*;

#[error_code]
pub enum SpinBattlesError {
    #[msg("Invalid backend signature")]
    InvalidBackendSignature,

    #[msg("Reward already claimed")]
    AlreadyClaimed,

    #[msg("Invalid authorized signer pubkey")]
    InvalidSigner,

    #[msg("Vault account does not match config")]
    InvalidVault,

    #[msg("Unauthorized")]
    Unauthorized,

    #[msg("Invalid claim amount")]
    InvalidAmount,

    #[msg("Invalid player token account")]
    InvalidPlayerTokenAccount,
}
