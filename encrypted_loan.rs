use anchor_lang::prelude::*;
use super::*;

#[derive(Accounts)]
pub struct EncryptLoanAmount<'info> {
    #[account(mut)]
    pub loan_account: Account<'info, crate::state::LoanAccount>,

    pub borrower: Signer<'info>,
}

pub fn process_encrypted_loan(
    _ctx: Context<ProcessEncryptedLoan>,
    _outputs: ComputationOutputs<u64>
) -> Result<()> {
    msg!("Encrypted loan repayment calculated");
    // TODO: Process outputs with proper Arcium API
    Ok(())
}

#[derive(Accounts)]
pub struct ProcessEncryptedLoan<'info> {
    #[account(mut)]
    pub loan_account: Account<'info, crate::state::LoanAccount>,

    pub comp_def_account: AccountInfo<'info>,

    pub instructions_sysvar: AccountInfo<'info>,
}
