use crate::{
    ID,
    errors::SimpleError,
    instructions::config_pda_check,
    state::{PackUnpack, config::Config},
};
use borsh::{BorshDeserialize, BorshSerialize};
use pinocchio::{AccountView, ProgramResult, error::ProgramError};

/// Increment Counter
///
/// Accounts:
/// 0. [SIGNER] authority
/// 1. [WRITE] config PDA
pub struct IncrementCounterIxAccounts<'info> {
    pub authority: &'info AccountView,
    pub config: &'info AccountView,
}

impl<'info> TryFrom<&'info [AccountView]> for IncrementCounterIxAccounts<'info> {
    type Error = ProgramError;

    fn try_from(accounts: &'info [AccountView]) -> Result<Self, Self::Error> {
        let [authority, config] = accounts else {
            return Err(ProgramError::NotEnoughAccountKeys);
        };

        if !authority.is_signer() {
            return Err(SimpleError::AuthorityMustSign.into());
        }
        if !config.owned_by(&ID) {
            return Err(SimpleError::ConfigIncorrectOwner.into());
        }
        if !config.is_writable() {
            return Err(SimpleError::ConfigMustBeWritable.into());
        }
        if config.is_data_empty() {
            return Err(SimpleError::ConfigMustBeInitialized.into());
        }

        Ok(Self { authority, config })
    }
}

#[derive(Clone, Copy, BorshSerialize, BorshDeserialize)]
pub struct IncrementCounterIxData {
    pub amount: u64,
}

impl<'info> TryFrom<&'info [u8]> for IncrementCounterIxData {
    type Error = ProgramError;

    fn try_from(data: &'info [u8]) -> Result<Self, Self::Error> {
        borsh::from_slice::<Self>(data).map_err(|_| ProgramError::InvalidInstructionData)
    }
}

pub struct IncrementCounter<'info> {
    pub accounts: IncrementCounterIxAccounts<'info>,
    pub instruction_data: IncrementCounterIxData,
}

impl<'info> TryFrom<(&'info [AccountView], &'info [u8])> for IncrementCounter<'info> {
    type Error = ProgramError;

    fn try_from(
        (accounts, data): (&'info [AccountView], &'info [u8]),
    ) -> Result<Self, Self::Error> {
        let accounts = IncrementCounterIxAccounts::try_from(accounts)?;
        let instruction_data = IncrementCounterIxData::try_from(data)?;

        Ok(Self {
            accounts,
            instruction_data,
        })
    }
}

impl<'info> IncrementCounter<'info> {
    pub fn handler(&mut self) -> ProgramResult {
        let mut config_data = {
            let config_account = self.accounts.config.try_borrow()?;
            Config::unpack(&config_account)?
        };

        config_pda_check(self.accounts.config.address(), &[config_data.bump])?;
        Self::mandatory_checks(&config_data, self.accounts.authority.address())?;

        config_data.increment_checked(self.instruction_data.amount)?;
        let (serialized_data, serialized_len) = config_data.pack()?;

        let mut config_account = self.accounts.config.try_borrow_mut()?;
        config_account[..serialized_len].copy_from_slice(&serialized_data);

        Ok(())
    }

    #[must_use]
    fn mandatory_checks(
        config: &Config,
        authority: &pinocchio::Address,
    ) -> Result<(), ProgramError> {
        config.authority_must_match(authority)?;
        Ok(())
    }
}
