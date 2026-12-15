//! Network Engine v0.3 foundation: local ingress only, no transport or consensus.
use crate::{AccountId, quantum::{AuthError, Checkpoint, SignedChain, SignedTransaction, SIGNED_BYTES}};
use std::collections::BTreeMap;

pub const MAX_PENDING: usize = 256;

#[derive(Debug, PartialEq, Eq)]
pub enum AdmissionError {
    StaleCheckpoint,
    InvalidEnvelope,
    SenderAlreadyPending,
    Capacity,
    Ledger(AuthError),
}

/// Bounded local pool with at most one pending transaction per sender.
/// Recreate the pool after a chain-tip change. No networking or finality.
pub struct Mempool {
    checkpoint: Checkpoint,
    pending: BTreeMap<AccountId, Vec<u8>>,
}
impl Mempool {
    pub fn new(chain: &SignedChain) -> Self {
        Self { checkpoint: chain.checkpoint(), pending: BTreeMap::new() }
    }
    pub fn len(&self) -> usize { self.pending.len() }
    pub fn is_empty(&self) -> bool { self.pending.is_empty() }
    pub fn admit(&mut self, chain: &SignedChain, bytes: &[u8]) -> Result<(), AdmissionError> {
        if self.checkpoint != chain.checkpoint() { return Err(AdmissionError::StaleCheckpoint); }
        if bytes.len() != SIGNED_BYTES { return Err(AdmissionError::InvalidEnvelope); }
        if self.pending.len() >= MAX_PENDING { return Err(AdmissionError::Capacity); }
        let tx = SignedTransaction::decode(bytes, chain.ledger().chain_id).ok_or(AdmissionError::InvalidEnvelope)?;
        let sender = tx.transaction.sender;
        if self.pending.contains_key(&sender) { return Err(AdmissionError::SenderAlreadyPending); }
        let mut next = chain.ledger().clone();
        next.apply_signed(&tx).map_err(AdmissionError::Ledger)?;
        self.pending.insert(sender, bytes.to_vec());
        Ok(())
    }
    /// Candidate payloads in deterministic sender order, not an accepted block.
    pub fn candidates(&self) -> impl Iterator<Item = &[u8]> {
        self.pending.values().map(Vec::as_slice)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::quantum::Wallet;
    #[test]
    fn rejects_unsigned_duplicates_invalid_balance_and_stale_tip() {
        let w = Wallet::generate();
        let other = Wallet::generate();
        let mut c = SignedChain::genesis([9;32],&[(w.address(),100),(other.address(),10)]).unwrap();
        let mut p = Mempool::new(&c);
        let bytes = w.sign([9;32],[2;32],20,0).unwrap().encode([9;32]);
        assert_eq!(p.admit(&c,&[0;120]),Err(AdmissionError::InvalidEnvelope));
        assert!(p.is_empty());
        assert_eq!(p.admit(&c,&bytes),Ok(()));
        assert_eq!(p.admit(&c,&bytes),Err(AdmissionError::SenderAlreadyPending));
        let bad = other.sign([9;32],[2;32],11,0).unwrap().encode([9;32]);
        assert!(matches!(p.admit(&c,&bad),Err(AdmissionError::Ledger(_))));
        assert_eq!(p.len(),1);
        assert_eq!(p.candidates().next(),Some(bytes.as_slice()));
        c.append(c.tip(),vec![bytes.clone()]).unwrap();
        assert_eq!(p.admit(&c,&bytes),Err(AdmissionError::StaleCheckpoint));
    }
}
