//! Experimental ML-DSA-65 authentication. Not independently audited.
//! Does not authorize the legacy unsigned block or persistence paths.
use crate::{AccountId, Ledger, LedgerError, block::{Hash, Transaction}};
use ml_dsa::{Generate, KeyExport, Keypair, MlDsa65, Signature, SigningKey, Verifier, VerifyingKey, Signer};
use sha3::{Digest, Sha3_256};

pub struct Wallet {
    key: SigningKey<MlDsa65>,
}
pub struct SignedTransaction {
    pub transaction: Transaction,
    pub public_key: VerifyingKey<MlDsa65>,
    pub signature: Signature<MlDsa65>,
}
fn address(key: &VerifyingKey<MlDsa65>) -> AccountId {
    let mut h = Sha3_256::new();
    h.update(b"QCY-MLDSA65-ADDRESS-V1");
    h.update(key.to_bytes());
    h.finalize().into()
}
impl Wallet {
    pub fn generate() -> Self {
        Self { key: SigningKey::<MlDsa65>::generate() }
    }
    pub fn address(&self) -> AccountId {
        address(&self.key.verifying_key())
    }
    pub fn sign(&self, chain_id: Hash, receiver: AccountId, amount: u64, nonce: u64) -> Result<SignedTransaction, ml_dsa::Error> {
        let transaction = Transaction { sender: self.address(), receiver, amount, nonce };
        let signature = self.key.try_sign(&transaction.encode(chain_id))?;
        Ok(SignedTransaction { transaction, public_key: self.key.verifying_key().clone(), signature })
    }
}
#[derive(Debug, PartialEq, Eq)]
pub enum AuthError { InvalidSignature, WrongSender, Ledger(LedgerError) }
impl SignedTransaction {
    pub fn verify(&self, chain_id: Hash) -> Result<(), AuthError> {
        if address(&self.public_key) != self.transaction.sender { return Err(AuthError::WrongSender); }
        self.public_key.verify(&self.transaction.encode(chain_id), &self.signature).map_err(|_| AuthError::InvalidSignature)
    }
}
impl Ledger {
    /// Authenticated local ledger transition. Legacy unsigned paths remain unsafe.
    pub fn apply_signed(&mut self, signed: &SignedTransaction) -> Result<(), AuthError> {
        signed.verify(self.chain_id)?;
        let t = &signed.transaction;
        self.apply_unsigned(self.chain_id, t.sender, t.receiver, t.amount, t.nonce).map_err(AuthError::Ledger)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signed_transfer_and_replay() {
        let wallet = Wallet::generate();
        let chain = [9;32];
        let mut ledger = Ledger::genesis(chain, &[(wallet.address(),100)]).unwrap();
        let signed = wallet.sign(chain,[2;32],40,0).unwrap();
        assert_eq!(ledger.apply_signed(&signed),Ok(()));
        assert_eq!(ledger.account(&[2;32]).balance,40);
        assert_eq!(ledger.apply_signed(&signed),Err(AuthError::Ledger(LedgerError::WrongNonce)));
        assert_eq!(signed.verify([8;32]),Err(AuthError::InvalidSignature));
    }
    #[test]
    fn tampering_and_sender_binding() {
        let wallet = Wallet::generate();
        let mut signed = wallet.sign([9;32],[2;32],40,0).unwrap();
        signed.transaction.amount = 41;
        assert_eq!(signed.verify([9;32]),Err(AuthError::InvalidSignature));
        signed.transaction.sender = Wallet::generate().address();
        assert_eq!(signed.verify([9;32]),Err(AuthError::WrongSender));
    }
}
