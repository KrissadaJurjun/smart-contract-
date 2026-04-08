//! CPI helpers for Metaplex Core — layouts match `mpl-core` v0.11.x kinobi codegen
//! (`CreateCollectionV1`, `CreateV1`). See crate sources under `generated/instructions/`.

use anchor_lang::prelude::*;
use anchor_lang::solana_program::{
    instruction::{AccountMeta, Instruction},
    program::invoke_signed,
};
use crate::constants::MPL_CORE_PROGRAM_ID;

fn push_borsh_string(buf: &mut Vec<u8>, s: &str) {
    let bytes = s.as_bytes();
    buf.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    buf.extend_from_slice(bytes);
}

/// Serialize `CreateCollectionV1` / `CreateV1` args: `plugins: None` → single `0` byte (Borsh).
fn push_option_plugins_none(buf: &mut Vec<u8>) {
    buf.push(0);
}

/// `CreateCollectionV1InstructionData { discriminator: 1 }` + `CreateCollectionV1InstructionArgs`.
pub fn create_collection_cpi<'info>(
    collection: &AccountInfo<'info>,
    update_authority: &AccountInfo<'info>,
    payer: &AccountInfo<'info>,
    system_program: &AccountInfo<'info>,
    name: &str,
    uri: &str,
    signer_seeds: &[&[&[u8]]],
) -> Result<()> {
    let mut data = vec![1u8];
    push_borsh_string(&mut data, name);
    push_borsh_string(&mut data, uri);
    push_option_plugins_none(&mut data);

    let accounts = vec![
        AccountMeta::new(*collection.key, true),
        AccountMeta::new_readonly(*update_authority.key, false),
        AccountMeta::new(*payer.key, true),
        AccountMeta::new_readonly(*system_program.key, false),
    ];

    let ix = Instruction {
        program_id: MPL_CORE_PROGRAM_ID,
        accounts,
        data,
    };

    invoke_signed(
        &ix,
        &[
            collection.clone(),
            update_authority.clone(),
            payer.clone(),
            system_program.clone(),
        ],
        signer_seeds,
    )?;
    Ok(())
}

/// `CreateV1InstructionData { discriminator: 0 }` + `CreateV1InstructionArgs`.
pub fn create_asset_cpi<'info>(
    asset: &AccountInfo<'info>,
    collection: &AccountInfo<'info>,
    authority: &AccountInfo<'info>,
    payer: &AccountInfo<'info>,
    owner: &AccountInfo<'info>,
    update_authority: &AccountInfo<'info>,
    system_program: &AccountInfo<'info>,
    log_wrapper_placeholder: &AccountInfo<'info>,
    name: &str,
    uri: &str,
    signer_seeds: &[&[&[u8]]],
) -> Result<()> {
    // `CreateV1InstructionData` (discriminator 0) + `DataState::AccountState` (0) + args
    let mut data = vec![0u8, 0u8];
    push_borsh_string(&mut data, name);
    push_borsh_string(&mut data, uri);
    push_option_plugins_none(&mut data);

    let accounts = vec![
        AccountMeta::new(*asset.key, true),
        AccountMeta::new(*collection.key, false),
        AccountMeta::new_readonly(*authority.key, true),
        AccountMeta::new(*payer.key, true),
        AccountMeta::new_readonly(*owner.key, false),
        AccountMeta::new_readonly(*update_authority.key, false),
        AccountMeta::new_readonly(*system_program.key, false),
        AccountMeta::new_readonly(*log_wrapper_placeholder.key, false),
    ];

    let ix = Instruction {
        program_id: MPL_CORE_PROGRAM_ID,
        accounts,
        data,
    };

    invoke_signed(
        &ix,
        &[
            asset.clone(),
            collection.clone(),
            authority.clone(),
            payer.clone(),
            owner.clone(),
            update_authority.clone(),
            system_program.clone(),
            log_wrapper_placeholder.clone(),
        ],
        signer_seeds,
    )?;
    Ok(())
}
