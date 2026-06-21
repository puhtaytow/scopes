mod common;

use {
    borsh::to_vec,
    common::*,
    mollusk_svm::{Mollusk, result::Check},
};

use pinocchio_simple_program_base::{
    errors::SimpleError,
    instructions::{Instruction as ProgramIx, increment_counter::IncrementCounterIxData},
};
use solana_sdk::{
    instruction::{AccountMeta, Instruction},
    program_error::ProgramError,
};

#[test]
#[ignore = "requires SBF build: NO_DNA=1 cargo build-sbf"]
fn test_increment_counter_authority_is_not_signer_failure() {
    let mollusk = Mollusk::new(&PROGRAM_ID, SIMPLE_BINARY_PATH);
    let (system_program, _) = mollusk_svm::program::keyed_account_for_system_program();

    let authority = solana_sdk::pubkey::Pubkey::new_unique();
    let authority_account = funded_system_account(&system_program);
    let (config_pda, _config_bump, _config, _serialized, config_account) =
        prepare_config(&mollusk, authority, 41);

    let ix_data = IncrementCounterIxData { amount: 1 };
    let data = [
        vec![ProgramIx::IncrementCounter as u8],
        to_vec(&ix_data).unwrap(),
    ]
    .concat();

    let instruction = Instruction::new_with_bytes(
        PROGRAM_ID,
        &data,
        vec![
            AccountMeta::new_readonly(authority, false),
            AccountMeta::new(config_pda, false),
        ],
    );

    mollusk.process_and_validate_instruction(
        &instruction,
        &[
            (authority, authority_account.into()),
            (config_pda, config_account.into()),
        ],
        &[Check::err(ProgramError::Custom(
            SimpleError::AuthorityMustSign as u32,
        ))],
    );
}

#[test]
#[ignore = "requires SBF build: NO_DNA=1 cargo build-sbf"]
fn test_increment_counter_config_not_writable_failure() {
    let mollusk = Mollusk::new(&PROGRAM_ID, SIMPLE_BINARY_PATH);
    let (system_program, _) = mollusk_svm::program::keyed_account_for_system_program();

    let authority = solana_sdk::pubkey::Pubkey::new_unique();
    let authority_account = funded_system_account(&system_program);
    let (config_pda, _config_bump, _config, _serialized, config_account) =
        prepare_config(&mollusk, authority, 41);

    let ix_data = IncrementCounterIxData { amount: 1 };
    let data = [
        vec![ProgramIx::IncrementCounter as u8],
        to_vec(&ix_data).unwrap(),
    ]
    .concat();

    let instruction = Instruction::new_with_bytes(
        PROGRAM_ID,
        &data,
        vec![
            AccountMeta::new_readonly(authority, true),
            AccountMeta::new_readonly(config_pda, false),
        ],
    );

    mollusk.process_and_validate_instruction(
        &instruction,
        &[
            (authority, authority_account.into()),
            (config_pda, config_account.into()),
        ],
        &[Check::err(ProgramError::Custom(
            SimpleError::ConfigMustBeWritable as u32,
        ))],
    );
}
