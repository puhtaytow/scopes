mod common;

use {
    borsh::to_vec,
    common::*,
    mollusk_svm::{Mollusk, result::Check},
};

use pinocchio_simple_program_base::{
    CONFIG_PDA,
    instructions::{Instruction as ProgramIx, initialize_config::InitializeConfigIxData},
    state::config::Config,
};
use solana_sdk::{
    account::AccountSharedData,
    instruction::{AccountMeta, Instruction},
};

#[test]
#[ignore = "requires SBF build: NO_DNA=1 cargo build-sbf"]
fn test_initialize_config() {
    let mollusk = Mollusk::new(&PROGRAM_ID, SIMPLE_BINARY_PATH);
    let (system_program, system_account) = mollusk_svm::program::keyed_account_for_system_program();

    let authority = solana_sdk::pubkey::Pubkey::new_unique();
    let authority_account = funded_system_account(&system_program);

    let (config_pda, config_bump) =
        solana_sdk::pubkey::Pubkey::find_program_address(&[CONFIG_PDA], &PROGRAM_ID);
    let config_account = AccountSharedData::new(0, 0, &system_program);

    let ix_data = InitializeConfigIxData {
        authority: pinocchio_address(&authority),
        initial_counter: 41,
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

    let result = mollusk.process_and_validate_instruction(
        &instruction,
        &[
            (authority, authority_account.into()),
            (config_pda, config_account.into()),
            (system_program, system_account),
        ],
        &[
            Check::success(),
            Check::account(&config_pda).owner(&PROGRAM_ID).build(),
        ],
    );

    let updated_config_account = result.get_account(&config_pda).unwrap();
    let parsed_config = borsh::from_slice::<Config>(&updated_config_account.data).unwrap();

    assert_eq!(parsed_config.authority, pinocchio_address(&authority));
    assert_eq!(parsed_config.counter, 41);
    assert_eq!(parsed_config.bump, config_bump);
}
