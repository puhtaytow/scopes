/// Allows for dynamic dispatch with invoke signed; up to 20 arbitrary accounts
#[macro_export]
macro_rules! invoke_signed_dynamic {
    ($instruction:expr, $account_infos:expr, $signers:expr) => {{
        macro_rules! try_invoke {
            ($n:expr) => {
                if $account_infos.len() == $n {
                    let arr: &[&pinocchio::AccountView; $n] =
                        $account_infos.as_slice().try_into().unwrap();
                    break invoke_signed($instruction, arr, $signers);
                }
            };
        }

        loop {
            try_invoke!(1);
            try_invoke!(2);
            try_invoke!(3);
            try_invoke!(4);
            try_invoke!(5);
            try_invoke!(6);
            try_invoke!(7);
            try_invoke!(8);
            try_invoke!(9);
            try_invoke!(10);
            try_invoke!(11);
            try_invoke!(12);
            try_invoke!(13);
            try_invoke!(14);
            try_invoke!(15);
            try_invoke!(16);
            try_invoke!(17);
            try_invoke!(18);
            try_invoke!(19);
            try_invoke!(20);
            break Err(ProgramError::InvalidArgument.into());
        }
    }};
}
