mod common;

use {
    borsh::to_vec,
    common::*,
    mollusk_svm::{Mollusk, result::Check},
};

use pinocchio_simple_program_base::{
    CONFIG_PDA,
    errors::SimpleError,
    instructions::{Instruction as ProgramIx, initialize_config::InitializeConfigIxData},
};
use solana_sdk::{
    account::AccountSharedData,
    instruction::{AccountMeta, Instruction},
    program_error::ProgramError,
};

#[test]
#[ignore = "requires SBF build: NO_DNA=1 cargo build-sbf"]
fn test_initialize_config_not_writable_failure() {
    let mollusk = Mollusk::new(&PROGRAM_ID, SIMPLE_BINARY_PATH);
    let (system_program, system_account) = mollusk_svm::program::keyed_account_for_system_program();

    let authority = solana_sdk::pubkey::Pubkey::new_unique();
    let authority_account = funded_system_account(&system_program);

    let (config_pda, config_bump) =
        solana_sdk::pubkey::Pubkey::find_program_address(&[CONFIG_PDA], &PROGRAM_ID);
    let config_account = AccountSharedData::new(0, 0, &system_program);

    let ix_data = InitializeConfigIxData {
        authority: pinocchio_address(&authority),
        initial_counter: 0,
        bump: config_bump,
    };
    let data = [
        vec![ProgramIx::InitializeConfig as u8],
        to_vec(&ix_data).unwrap(),
    ]
    .concat();

    let instruction = Instruction::new_with_bytes(
        PROGRAM_ID,
        &data,
        vec![
            AccountMeta::new(authority, true),
            AccountMeta::new_readonly(config_pda, false),
            AccountMeta::new_readonly(system_program, false),
        ],
    );

    mollusk.process_and_validate_instruction(
        &instruction,
        &[
            (authority, authority_account.into()),
            (config_pda, config_account.into()),
            (system_program, system_account),
        ],
        &[Check::err(ProgramError::Custom(
            SimpleError::ConfigMustBeWritable as u32,
        ))],
    );
}

#[test]
#[ignore = "requires SBF build: NO_DNA=1 cargo build-sbf"]
fn test_initialize_config_authority_is_not_signer_failure() {
    let mollusk = Mollusk::new(&PROGRAM_ID, SIMPLE_BINARY_PATH);
    let (system_program, system_account) = mollusk_svm::program::keyed_account_for_system_program();

    let authority = solana_sdk::pubkey::Pubkey::new_unique();
    let authority_account = funded_system_account(&system_program);

    let (config_pda, config_bump) =
        solana_sdk::pubkey::Pubkey::find_program_address(&[CONFIG_PDA], &PROGRAM_ID);
    let config_account = AccountSharedData::new(0, 0, &system_program);

    let ix_data = InitializeConfigIxData {
        authority: pinocchio_address(&authority),
        initial_counter: 0,
        bump: config_bump,
    };
    let data = [
        vec![ProgramIx::InitializeConfig as u8],
        to_vec(&ix_data).unwrap(),
    ]
    .concat();

    let instruction = Instruction::new_with_bytes(
        PROGRAM_ID,
        &data,
        vec![
            AccountMeta::new(authority, false),
            AccountMeta::new(config_pda, false),
            AccountMeta::new_readonly(system_program, false),
        ],
    );

    mollusk.process_and_validate_instruction(
        &instruction,
        &[
            (authority, authority_account.into()),
            (config_pda, config_account.into()),
            (system_program, system_account),
        ],
        &[Check::err(ProgramError::Custom(
            SimpleError::AuthorityMustSign as u32,
        ))],
    );
}

#[test]
#[ignore = "requires SBF build: NO_DNA=1 cargo build-sbf"]
fn test_re_initialize_config_failure() {
    let mollusk = Mollusk::new(&PROGRAM_ID, SIMPLE_BINARY_PATH);
    let (system_program, system_account) = mollusk_svm::program::keyed_account_for_system_program();

    let authority = solana_sdk::pubkey::Pubkey::new_unique();
    let authority_account = funded_system_account(&system_program);
    let (config_pda, config_bump, _config, _serialized, config_account) =
        prepare_config(&mollusk, authority, 7);

    let ix_data = InitializeConfigIxData {
        authority: pinocchio_address(&authority),
        initial_counter: 0,
        bump: config_bump,
    };
    let data = [
        vec![ProgramIx::InitializeConfig as u8],
        to_vec(&ix_data).unwrap(),
    ]
    .concat();

    let instruction = Instruction::new_with_bytes(
        PROGRAM_ID,
        &data,
        vec![
            AccountMeta::new(authority, true),
            AccountMeta::new(config_pda, false),
            AccountMeta::new_readonly(system_program, false),
        ],
    );

    mollusk.process_and_validate_instruction(
        &instruction,
        &[
            (authority, authority_account.into()),
            (config_pda, config_account.into()),
            (system_program, system_account),
        ],
        &[Check::err(ProgramError::Custom(
            SimpleError::ConfigMustNotBeInitialized as u32,
        ))],
    );
}
