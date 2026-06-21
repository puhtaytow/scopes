use pinocchio::{Address, error::ProgramError};

use crate::{CONFIG_PDA, ID};

pub mod close_config;
pub mod increment_counter;
pub mod initialize_config;

#[repr(u8)]
pub enum Instruction {
    InitializeConfig,
    IncrementCounter,
    CloseConfig,
}

impl TryFrom<&u8> for Instruction {
    type Error = ProgramError;

    fn try_from(value: &u8) -> Result<Self, Self::Error> {
        match *value {
            0 => Ok(Instruction::InitializeConfig),
            1 => Ok(Instruction::IncrementCounter),
            2 => Ok(Instruction::CloseConfig),
            _ => Err(ProgramError::InvalidInstructionData),
        }
    }
}

/// Checks if the provided config PDA address matches the stored bump.
pub fn config_pda_check(key: &Address, bump: &[u8]) -> Result<(), ProgramError> {
    check_pda(key, &[CONFIG_PDA, bump])
}

fn check_pda(key: &Address, seeds: &[&[u8]]) -> Result<(), ProgramError> {
    let found_pda =
        Address::create_program_address(seeds, &ID).map_err(|_| ProgramError::InvalidSeeds)?;
    if key != &found_pda {
        return Err(ProgramError::InvalidAccountData);
    }
    Ok(())
}
