pub mod errors;
pub mod instructions;
pub mod state;

use crate::instructions::{
    Instruction, close_config::CloseConfig, increment_counter::IncrementCounter,
    initialize_config::InitializeConfig,
};
use pinocchio::{AccountView, Address, ProgramResult, error::ProgramError, program_entrypoint};
use solana_program::{custom_heap_default, custom_panic_default};

custom_heap_default!();
custom_panic_default!();
program_entrypoint!(process_instruction);

// Replace this with the deployed program id before building a real program.
pub const ID_BYTES: [u8; 32] = [
    0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef, 0x10, 0x32, 0x54, 0x76, 0x98, 0xba, 0xdc, 0xfe,
    0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0x00,
];
pub const ID: Address = Address::new_from_array(ID_BYTES);

/// Seed of the example config PDA.
pub const CONFIG_PDA: &[u8] = b"config";

pub fn process_instruction(
    program_id: &Address,
    accounts: &[AccountView],
    instruction_data: &[u8],
) -> ProgramResult {
    mandatory_checks(program_id)?;

    let (opcode, data) = instruction_data
        .split_first()
        .ok_or(ProgramError::InvalidInstructionData)?;

    match Instruction::try_from(opcode)? {
        Instruction::InitializeConfig => InitializeConfig::try_from((accounts, data))?.handler(),
        Instruction::IncrementCounter => IncrementCounter::try_from((accounts, data))?.handler(),
        Instruction::CloseConfig => CloseConfig::try_from((accounts, data))?.handler(),
    }
}

#[must_use]
fn mandatory_checks(program_id: &Address) -> Result<(), ProgramError> {
    if program_id != &ID {
        return Err(ProgramError::IncorrectProgramId);
    }
    Ok(())
}
