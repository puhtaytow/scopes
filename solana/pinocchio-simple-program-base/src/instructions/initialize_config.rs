use crate::{
    CONFIG_PDA, ID,
    errors::SimpleError,
    instructions::config_pda_check,
    state::{PackUnpack, config::Config},
};
use borsh::{BorshDeserialize, BorshSerialize};
use pinocchio::{
    AccountView, Address, ProgramResult,
    cpi::{Seed, Signer},
    error::ProgramError,
    sysvars::{Sysvar, rent::Rent},
};

/// Initialize Config
///
/// Accounts:
/// 0. [WRITE, SIGNER] authority and rent payer
/// 1. [WRITE] config PDA
/// 2. [] system program
pub struct InitializeConfigIxAccounts<'info> {
    pub authority: &'info AccountView,
    pub config: &'info AccountView,
    pub system_program: &'info AccountView,
}

impl<'info> TryFrom<&'info [AccountView]> for InitializeConfigIxAccounts<'info> {
    type Error = ProgramError;

    fn try_from(accounts: &'info [AccountView]) -> Result<Self, Self::Error> {
        let [authority, config, system_program] = accounts else {
            return Err(ProgramError::NotEnoughAccountKeys);
        };

        if !authority.is_signer() {
            return Err(SimpleError::AuthorityMustSign.into());
        }
        if !authority.is_writable() {
            return Err(SimpleError::AuthorityMustBeWritable.into());
        }
        if !config.is_writable() {
            return Err(SimpleError::ConfigMustBeWritable.into());
        }
        if !config.is_data_empty() {
            return Err(SimpleError::ConfigMustNotBeInitialized.into());
        }
        if system_program.address() != &pinocchio_system::ID {
            return Err(SimpleError::InvalidSystemProgram.into());
        }

        Ok(Self {
            authority,
            config,
            system_program,
        })
    }
}

#[derive(Clone, BorshSerialize, BorshDeserialize)]
pub struct InitializeConfigIxData {
    pub authority: Address,
    pub initial_counter: u64,
    pub bump: u8,
}

impl<'info> TryFrom<&'info [u8]> for InitializeConfigIxData {
    type Error = ProgramError;

    fn try_from(data: &'info [u8]) -> Result<Self, Self::Error> {
        borsh::from_slice::<Self>(data).map_err(|_| ProgramError::InvalidInstructionData)
    }
}

pub struct InitializeConfig<'info> {
    pub accounts: InitializeConfigIxAccounts<'info>,
    pub instruction_data: InitializeConfigIxData,
}

impl<'info> TryFrom<(&'info [AccountView], &'info [u8])> for InitializeConfig<'info> {
    type Error = ProgramError;

    fn try_from(
        (accounts, data): (&'info [AccountView], &'info [u8]),
    ) -> Result<Self, Self::Error> {
        let accounts = InitializeConfigIxAccounts::try_from(accounts)?;
        let instruction_data = InitializeConfigIxData::try_from(data)?;

        Ok(Self {
            accounts,
            instruction_data,
        })
    }
}

impl<'info> InitializeConfig<'info> {
    pub fn handler(&mut self) -> ProgramResult {
        Self::mandatory_checks(&self.instruction_data, &self.accounts)?;

        let config_bump = [self.instruction_data.bump];
        let config_seeds = [Seed::from(CONFIG_PDA), Seed::from(&config_bump)];
        let cpi_signer = Signer::from(&config_seeds);

        let (config_data, config_data_len) = Config::init(self.instruction_data.clone()).pack()?;

        pinocchio_system::instructions::CreateAccount {
            from: self.accounts.authority,
            to: self.accounts.config,
            space: config_data_len as u64,
            lamports: Rent::get()?.try_minimum_balance(config_data_len)?,
            owner: &ID,
        }
        .invoke_signed(&[cpi_signer])?;

        let mut config_account = self.accounts.config.try_borrow_mut()?;
        config_account[..config_data.len()].copy_from_slice(&config_data);

        Ok(())
    }

    #[must_use]
    fn mandatory_checks(
        ix_data: &InitializeConfigIxData,
        accounts: &InitializeConfigIxAccounts,
    ) -> Result<(), ProgramError> {
        config_pda_check(accounts.config.address(), &[ix_data.bump])?;

        if ix_data.authority != *accounts.authority.address() {
            return Err(SimpleError::AuthorityMustSign.into());
        }

        Ok(())
    }
}
