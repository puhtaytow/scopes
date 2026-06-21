if new_signing_len != signing_current_account_size {
    let rent = Rent::get()?;
    let new_minimum_balance = rent.try_minimum_balance(new_signing_len)?;
    let current_lamports = self.accounts.signing_session.lamports();

    // top-up missing rent
    if current_lamports < new_minimum_balance {
        pinocchio_system::instructions::Transfer {
            from: self.accounts.payer,
            to: self.accounts.signing_session,
            lamports: new_minimum_balance - current_lamports,
        }
        .invoke()?;
    }
    self.accounts.signing_session.resize(new_signing_len)?;

    let mut signing_account = self.accounts.signing_session.try_borrow_mut()?;
    signing_account[..new_signing_len].copy_from_slice(&signing);
}
