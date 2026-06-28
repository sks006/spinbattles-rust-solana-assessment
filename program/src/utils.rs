use anchor_lang::prelude::*;
use anchor_lang::solana_program::{
    ed25519_program,
    instruction::Instruction,
    sysvar::instructions::{load_current_index_checked, load_instruction_at_checked},
};

/// Verifies backend signature by checking a prior Ed25519 program instruction.
///
/// The transaction must prepend an Ed25519 verify instruction that validates:
/// `signature(pubkey_bytes, message)`.
pub fn verify_ed25519_signature(
    instructions_sysvar: &AccountInfo,
    pubkey_bytes: &[u8; 32],
    message: &[u8],
    signature_bytes: &[u8; 64],
) -> bool {
    let current_index = match load_current_index_checked(instructions_sysvar) {
        Ok(v) => v as usize,
        Err(_) => return false,
    };
    if current_index == 0 {
        return false;
    }

    for index in 0..current_index {
        let instruction = match load_instruction_at_checked(index, instructions_sysvar) {
            Ok(v) => v,
            Err(_) => continue,
        };
        if !is_matching_ed25519_ix(&instruction, pubkey_bytes, message, signature_bytes) {
            continue;
        }
        return true;
    }
    false
}

fn is_matching_ed25519_ix(
    ix: &Instruction,
    expected_pubkey: &[u8; 32],
    expected_message: &[u8],
    expected_signature: &[u8; 64],
) -> bool {
    if ix.program_id != ed25519_program::id() {
        return false;
    }
    parse_ed25519_ix_data(&ix.data)
        .map(|(sig, pubkey, message)| {
            sig == expected_signature.as_slice()
                && pubkey == expected_pubkey.as_slice()
                && message == expected_message
        })
        .unwrap_or(false)
}

fn parse_ed25519_ix_data(data: &[u8]) -> Option<(&[u8], &[u8], &[u8])> {
    const HEADER_LEN: usize = 2;
    const OFFSETS_LEN: usize = 14;
    const SELF_IX_INDEX: u16 = u16::MAX;

    if data.len() < HEADER_LEN + OFFSETS_LEN || data[0] != 1 {
        return None;
    }

    let offsets = &data[HEADER_LEN..HEADER_LEN + OFFSETS_LEN];
    let signature_offset = read_u16(offsets, 0)? as usize;
    let signature_ix_index = read_u16(offsets, 2)?;
    let pubkey_offset = read_u16(offsets, 4)? as usize;
    let pubkey_ix_index = read_u16(offsets, 6)?;
    let message_offset = read_u16(offsets, 8)? as usize;
    let message_size = read_u16(offsets, 10)? as usize;
    let message_ix_index = read_u16(offsets, 12)?;

    if signature_ix_index != SELF_IX_INDEX
        || pubkey_ix_index != SELF_IX_INDEX
        || message_ix_index != SELF_IX_INDEX
    {
        return None;
    }

    let signature = data.get(signature_offset..signature_offset + 64)?;
    let pubkey = data.get(pubkey_offset..pubkey_offset + 32)?;
    let message = data.get(message_offset..message_offset + message_size)?;
    Some((signature, pubkey, message))
}

fn read_u16(bytes: &[u8], offset: usize) -> Option<u16> {
    let slice = bytes.get(offset..offset + 2)?;
    Some(u16::from_le_bytes([slice[0], slice[1]]))
}
