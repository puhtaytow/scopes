#![allow(dead_code)]

use mollusk_svm::Mollusk;
use pinocchio::Address;
use pinocchio_simple_program_base::{
    CONFIG_PDA, ID_BYTES,
    state::{PackUnpack, config::Config},
};
use solana_sdk::{account::AccountSharedData, native_token::LAMPORTS_PER_SOL, pubkey::Pubkey};

pub const PROGRAM_ID: Pubkey = Pubkey::new_from_array(ID_BYTES);
pub const SIMPLE_BINARY_PATH: &str = "./target/deploy/pinocchio_simple_program_base";

pub fn funded_system_account(owner: &Pubkey) -> AccountSharedData {
    AccountSharedData::new(LAMPORTS_PER_SOL, 0, owner)
}

pub fn pinocchio_address(pubkey: &Pubkey) -> Address {
    Address::new_from_array(pubkey.to_bytes())
}

pub fn prepare_config(
    mollusk: &Mollusk,
    authority: Pubkey,
    counter: u64,
) -> (Pubkey, u8, Config, Vec<u8>, AccountSharedData) {
    let (config_pda, bump) =
        solana_sdk::pubkey::Pubkey::find_program_address(&[CONFIG_PDA], &PROGRAM_ID);

    let config = Config {
        authority: pinocchio_address(&authority),
        counter,
        bump,
    };
    let (serialized, size) = config.pack().unwrap();
    let rent = mollusk.sysvars.rent.minimum_balance(size);

    let mut account = AccountSharedData::new(rent, size, &PROGRAM_ID);
    account.set_data_from_slice(&serialized);

    (config_pda, bump, config, serialized, account)
}
