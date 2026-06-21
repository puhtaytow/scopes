use crate::{
    ID,
    errors::SimpleError,
    instructions::config_pda_check,
    state::{PackUnpack, config::Config},
};
use borsh::{BorshDeserialize, BorshSerialize};
use pinocchio::{AccountView, ProgramResult, error::ProgramError};

/// Close Config
///
/// Accounts:
/// 0. [WRITE, SIGNER] authority and lamport recipient
/// 1. [WRITE] config PDA
pub struct CloseConfigIxAccounts<'info> {
    pub authority: &'info AccountView,
    pub config: &'info AccountView,
}

impl<'info> TryFrom<&'info [AccountView]> for CloseConfigIxAccounts<'info> {
    type Error = ProgramError;

    fn try_from(accounts: &'info [AccountView]) -> Result<Self, Self::Error> {
        let [authority, config] = accounts else {
            return Err(ProgramError::NotEnoughAccountKeys);
        };

        if !authority.is_signer() {
            return Err(SimpleError::AuthorityMustSign.into());
        }
        if !authority.is_writable() {
            return Err(SimpleError::AuthorityMustBeWritable.into());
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
        if authority.address() == config.address() {
            return Err(SimpleError::InvalidCloseRecipient.into());
        }

        Ok(Self { authority, config })
    }
}

#[derive(Clone, Copy, BorshSerialize, BorshDeserialize)]
pub struct CloseConfigIxData {}

impl<'info> TryFrom<&'info [u8]> for CloseConfigIxData {
    type Error = ProgramError;

    fn try_from(data: &'info [u8]) -> Result<Self, Self::Error> {
        borsh::from_slice::<Self>(data).map_err(|_| ProgramError::InvalidInstructionData)
    }
}

pub struct CloseConfig<'info> {
    pub accounts: CloseConfigIxAccounts<'info>,
    pub instruction_data: CloseConfigIxData,
}

impl<'info> TryFrom<(&'info [AccountView], &'info [u8])> for CloseConfig<'info> {
    type Error = ProgramError;

    fn try_from(
        (accounts, data): (&'info [AccountView], &'info [u8]),
    ) -> Result<Self, Self::Error> {
        let accounts = CloseConfigIxAccounts::try_from(accounts)?;
        let instruction_data = CloseConfigIxData::try_from(data)?;

        Ok(Self {
            accounts,
            instruction_data,
        })
    }
}

impl<'info> CloseConfig<'info> {
    pub fn handler(&mut self) -> ProgramResult {
        let config_data = {
            let config_account = self.accounts.config.try_borrow()?;
            Config::unpack(&config_account)?
        };

        config_pda_check(self.accounts.config.address(), &[config_data.bump])?;
        Self::mandatory_checks(&config_data, self.accounts.authority.address())?;

        let config_lamports = self.accounts.config.lamports();
        let authority_new_lamports = self
            .accounts
            .authority
            .lamports()
            .checked_add(config_lamports)
            .ok_or(ProgramError::ArithmeticOverflow)?;

        self.accounts.authority.set_lamports(authority_new_lamports);
        self.accounts.config.close()?;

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
