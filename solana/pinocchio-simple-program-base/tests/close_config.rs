mod common;

use {
    borsh::to_vec,
    common::*,
    mollusk_svm::{Mollusk, result::Check},
};

use pinocchio_simple_program_base::instructions::{
    Instruction as ProgramIx, close_config::CloseConfigIxData,
};
use solana_sdk::{
    account::ReadableAccount,
    instruction::{AccountMeta, Instruction},
};

#[test]
#[ignore = "requires SBF build: NO_DNA=1 cargo build-sbf"]
fn test_close_config() {
    let mollusk = Mollusk::new(&PROGRAM_ID, SIMPLE_BINARY_PATH);
    let (system_program, _) = mollusk_svm::program::keyed_account_for_system_program();

    let authority = solana_sdk::pubkey::Pubkey::new_unique();
    let authority_account = funded_system_account(&system_program);
    let (config_pda, _config_bump, _config, _serialized, config_account) =
        prepare_config(&mollusk, authority, 41);

    let authority_initial_lamports = authority_account.lamports();
    let config_initial_lamports = config_account.lamports();

    let ix_data = CloseConfigIxData {};
    let data = [
        vec![ProgramIx::CloseConfig as u8],
        to_vec(&ix_data).unwrap(),
    ]
    .concat();

    let instruction = Instruction::new_with_bytes(
        PROGRAM_ID,
        &data,
        vec![
            AccountMeta::new(authority, true),
            AccountMeta::new(config_pda, false),
        ],
    );

    let result = mollusk.process_and_validate_instruction(
        &instruction,
        &[
            (authority, authority_account.into()),
            (config_pda, config_account.into()),
        ],
        &[Check::success()],
    );

    let updated_authority = result.get_account(&authority).unwrap();
    let updated_config = result.get_account(&config_pda).unwrap();

    assert_eq!(
        updated_authority.lamports,
        authority_initial_lamports + config_initial_lamports
    );
    assert_eq!(updated_config.lamports, 0);
    assert!(updated_config.data.is_empty());
}
