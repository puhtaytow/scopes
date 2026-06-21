use pinocchio::error::ProgramError;

#[derive(Debug, Clone, PartialEq)]
pub enum SimpleError {
    AuthorityMustSign = 6000,
    AuthorityMustBeWritable,
    ConfigMustBeWritable,
    ConfigMustBeInitialized,
    ConfigMustNotBeInitialized,
    ConfigIncorrectOwner,
    InvalidSystemProgram,
    InvalidCloseRecipient,
}

impl std::fmt::Display for SimpleError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            SimpleError::AuthorityMustSign => write!(f, "authority must sign"),
            SimpleError::AuthorityMustBeWritable => write!(f, "authority account must be writable"),
            SimpleError::ConfigMustBeWritable => write!(f, "config account must be writable"),
            SimpleError::ConfigMustBeInitialized => write!(f, "config account must be initialized"),
            SimpleError::ConfigMustNotBeInitialized => {
                write!(f, "config account must not be initialized")
            }
            SimpleError::ConfigIncorrectOwner => write!(f, "config account owner is incorrect"),
            SimpleError::InvalidSystemProgram => write!(f, "system program account is incorrect"),
            SimpleError::InvalidCloseRecipient => {
                write!(f, "close recipient cannot be the account being closed")
            }
        }
    }
}

impl From<SimpleError> for ProgramError {
    fn from(error: SimpleError) -> ProgramError {
        ProgramError::Custom(error as u32)
    }
}
