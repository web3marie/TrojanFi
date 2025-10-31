pub mod encrypted_lp;
pub mod encrypted_loan;
pub mod zk_proofs;

pub use encrypted_lp::*;
pub use encrypted_loan::*;
pub use zk_proofs::*;

use anchor_lang::prelude::*;
pub use arcium_anchor::prelude::ComputationOutputs;

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct EncryptedMetadata {
    pub ciphertext: [u8; 32],
    pub nonce: u128,
    pub public_key: [u8; 32],
}

pub fn queue_encrypted_computation<T: anchor_lang::Bumps>(
    _ctx: Context<T>,
    computation_offset: u64,
    encrypted_args: Vec<u8>,
) -> Result<()> {
    msg!("Queueing encrypted computation");
    msg!("Computation offset: {}", computation_offset);
    msg!("Args length: {}", encrypted_args.len());

    Ok(())
}
