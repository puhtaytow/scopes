use crate::{
    errors::SimpleError, instructions::initialize_config::InitializeConfigIxData, state::PackUnpack,
};
use pinocchio::{Address, error::ProgramError};

/// Example PDA state. Replace this with the program's primary account.
#[derive(Clone, borsh::BorshDeserialize, borsh::BorshSerialize, Debug)]
pub struct Config {
    /// Authority allowed to mutate and close this PDA.
    pub authority: Address,

    /// Example mutable value.
    pub counter: u64,

    /// Canonical PDA bump.
    pub bump: u8,
}

impl Config {
    pub fn init(data: InitializeConfigIxData) -> Self {
        Self {
            authority: data.authority,
            counter: data.initial_counter,
            bump: data.bump,
        }
    }
}

impl Config {
    pub fn authority_must_match(&self, authority: &Address) -> Result<(), ProgramError> {
        (&self.authority == authority)
            .then_some(())
            .ok_or(SimpleError::AuthorityMustSign.into())
    }

    pub fn increment_checked(&mut self, amount: u64) -> Result<(), ProgramError> {
        self.counter = self
            .counter
            .checked_add(amount)
            .ok_or(ProgramError::ArithmeticOverflow)?;
        Ok(())
    }
}

impl PackUnpack for Config {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn increment_checked_updates_counter() {
        let mut config = Config {
            authority: Address::new_from_array([7; 32]),
            counter: 41,
            bump: 255,
        };

        config.increment_checked(1).unwrap();

        assert_eq!(config.counter, 42);
    }

    #[test]
    fn increment_checked_rejects_overflow() {
        let mut config = Config {
            authority: Address::new_from_array([7; 32]),
            counter: u64::MAX,
            bump: 255,
        };

        assert_eq!(
            config.increment_checked(1),
            Err(ProgramError::ArithmeticOverflow)
        );
    }
}
