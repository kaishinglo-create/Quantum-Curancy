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

pub const SIGNED_BYTES: usize = 5381;
impl SignedTransaction {
    pub fn encode(&self, chain: Hash) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(SIGNED_BYTES);
        bytes.extend_from_slice(&self.transaction.encode(chain));
        bytes.extend_from_slice(&self.public_key.to_bytes());
        bytes.extend_from_slice(&self.signature.encode());
        bytes
    }
    pub fn decode(bytes: &[u8], chain: Hash) -> Option<Self> {
        if bytes.len() != SIGNED_BYTES { return None; }
        let transaction = Transaction::decode(&bytes[..120], chain)?;
        let public_key = VerifyingKey::<MlDsa65>::decode(&bytes[120..2072].try_into().ok()?);
        let signature = Signature::<MlDsa65>::try_from(&bytes[2072..]).ok()?;
        let signed = Self { transaction, public_key, signature };
        signed.verify(chain).ok()?;
        Some(signed)
    }
}

/// Authenticated block history, separate from the legacy unsigned prototype.
/// Each block commits to its parent, height and complete signed payloads.
pub struct SignedChain {
    ledger: Ledger,
    blocks: Vec<Vec<Vec<u8>>>,
    tip: Hash,
    genesis: Hash,
}
impl SignedChain {
    pub fn genesis(chain: Hash, allocations: &[(AccountId,u64)]) -> Result<Self, LedgerError> {
        let ledger = Ledger::genesis(chain, allocations)?;
        let mut h = Sha3_256::new();
        h.update(b"QCY-SIGNED-GENESIS-V1");
        h.update(chain);
        for (id,a) in &ledger.accounts {
            h.update(id);
            h.update(a.balance.to_be_bytes());
        }
        let genesis = h.finalize().into();
        Ok(Self { ledger, blocks: Vec::new(), tip: genesis, genesis })
    }
    pub fn tip(&self) -> Hash { self.tip }
    pub fn ledger(&self) -> &Ledger { &self.ledger }
    pub fn append(&mut self, parent: Hash, payloads: Vec<Vec<u8>>) -> Result<Hash, AuthError> {
        if parent != self.tip || payloads.len() > 1024 { return Err(AuthError::InvalidSignature); }
        let mut next = self.ledger.clone();
        let mut h = Sha3_256::new();
        h.update(b"QCY-SIGNED-BLOCK-V1");
        h.update(parent);
        h.update((self.blocks.len() as u64 + 1).to_be_bytes());
        h.update((payloads.len() as u64).to_be_bytes());
        for bytes in &payloads {
            let tx = SignedTransaction::decode(bytes, next.chain_id).ok_or(AuthError::InvalidSignature)?;
            next.apply_signed(&tx)?;
            h.update(bytes);
        }
        self.tip = h.finalize().into();
        self.ledger = next;
        self.blocks.push(payloads);
        Ok(self.tip)
    }
    /// Export signed history; trusted genesis allocations must be supplied separately.
    pub fn snapshot(&self) -> Vec<u8> {
        let mut out = b"QCYSDB01".to_vec();
        out.extend_from_slice(&self.genesis);
        out.extend_from_slice(&(self.blocks.len() as u64).to_be_bytes());
        for block in &self.blocks {
            out.extend_from_slice(&(block.len() as u64).to_be_bytes());
            for tx in block { out.extend_from_slice(tx); }
        }
        out.extend_from_slice(&self.tip);
        let checksum = Sha3_256::digest(&out);
        out.extend_from_slice(&checksum);
        out
    }
    pub fn restore(chain: Hash, allocations: &[(AccountId,u64)], bytes: &[u8]) -> Option<Self> {
        if bytes.len() < 112 || bytes.len() > 64*1024*1024 || &bytes[..8] != b"QCYSDB01" { return None; }
        let end = bytes.len()-32;
        if Sha3_256::digest(&bytes[..end])[..] != bytes[end..] { return None; }
        let mut result = Self::genesis(chain, allocations).ok()?;
        if bytes[8..40] != result.genesis { return None; }
        let count = u64::from_be_bytes(bytes[40..48].try_into().ok()?);
        let mut rest = &bytes[48..end-32];
        if count > (rest.len()/8) as u64 { return None; }
        for _ in 0..count {
            let n = u64::from_be_bytes(rest.get(..8)?.try_into().ok()?);
            rest = rest.get(8..)?;
            if n > 1024 || n > (rest.len()/SIGNED_BYTES) as u64 { return None; }
            let size = n as usize * SIGNED_BYTES;
            let txs = rest[..size].chunks_exact(SIGNED_BYTES).map(|x| x.to_vec()).collect();
            result.append(result.tip, txs).ok()?;
            rest = &rest[size..];
        }
        if !rest.is_empty() || bytes[end-32..end] != result.tip { return None; }
        Some(result)
    }
}
#[cfg(test)]
mod signed_chain_tests {
    use super::*;
    #[test]
    fn signed_history_roundtrip() {
        let w = Wallet::generate();
        let allocations = [(w.address(),100)];
        let mut c = SignedChain::genesis([9;32], &allocations).unwrap();
        let tx = w.sign([9;32],[2;32],20,0).unwrap().encode([9;32]);
        assert_eq!(tx.len(), SIGNED_BYTES);
        c.append(c.tip(),vec![tx.clone()]).unwrap();
        assert!(c.append(c.tip(),vec![tx]).is_err());
        assert!(c.append(c.tip(),vec![vec![0;120]]).is_err());
        let snapshot = c.snapshot();
        let restored = SignedChain::restore([9;32], &allocations, &snapshot).unwrap();
        assert_eq!(restored.tip(),c.tip());
        assert_eq!(restored.ledger(),c.ledger());
    }
}
