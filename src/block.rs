//! Local unsigned block prototype. No authentication or consensus.
use crate::{AccountId, Ledger, LedgerError};
use sha3::{Digest, Sha3_256};

pub type Hash = [u8; 32];
pub const MAX_TRANSACTIONS: usize = 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transaction {
    pub sender: AccountId,
    pub receiver: AccountId,
    pub amount: u64,
    pub nonce: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub chain_id: Hash,
    pub height: u64,
    pub previous: Hash,
    pub transactions: Vec<Transaction>,
    pub state_root: Hash,
}
impl Block {
    pub fn hash(&self) -> Hash {
        let mut h = Sha3_256::new();
        h.update(b"QCY-BLOCK-V1");
        h.update(self.chain_id);
        h.update(self.height.to_be_bytes());
        h.update(self.previous);
        h.update((self.transactions.len() as u64).to_be_bytes());
        for tx in &self.transactions {
            h.update(tx.sender);
            h.update(tx.receiver);
            h.update(tx.amount.to_be_bytes());
            h.update(tx.nonce.to_be_bytes());
        }
        h.update(self.state_root);
        h.finalize().into()
    }
}
fn state_root(ledger: &Ledger) -> Hash {
    let mut h = Sha3_256::new();
    h.update(b"QCY-STATE-V1");
    h.update(ledger.chain_id);
    h.update(ledger.supply.to_be_bytes());
    h.update((ledger.accounts.len() as u64).to_be_bytes());
    for (id, account) in &ledger.accounts {
        h.update(id);
        h.update(account.balance.to_be_bytes());
        h.update(account.nonce.to_be_bytes());
    }
    h.finalize().into()
}
#[derive(Debug, PartialEq, Eq)]
pub enum BlockError {
    WrongChain, WrongHeight, WrongParent, WrongState, TooManyTransactions,
    HeightOverflow, Ledger(LedgerError),
}
#[derive(Clone, Debug)]
pub struct LocalChain {
    ledger: Ledger,
    tip: Block,
}
impl LocalChain {
    pub fn genesis(chain_id: Hash, allocations: &[(AccountId,u64)]) -> Result<Self, LedgerError> {
        let ledger = Ledger::genesis(chain_id, allocations)?;
        let tip = Block { chain_id, height: 0, previous: [0;32], transactions: vec![], state_root: state_root(&ledger) };
        Ok(Self { ledger, tip })
    }
    pub fn tip(&self) -> &Block { &self.tip }
    pub fn ledger(&self) -> &Ledger { &self.ledger }
    fn transition(&self, txs: &[Transaction]) -> Result<Ledger, BlockError> {
        if txs.len() > MAX_TRANSACTIONS { return Err(BlockError::TooManyTransactions); }
        let mut next = self.ledger.clone();
        for tx in txs {
            next.apply_unsigned(self.tip.chain_id, tx.sender, tx.receiver, tx.amount, tx.nonce)
                .map_err(BlockError::Ledger)?;
        }
        Ok(next)
    }
    /// Local testing only. Transactions are not authenticated.
    pub fn propose(&self, transactions: Vec<Transaction>) -> Result<Block, BlockError> {
        let next = self.transition(&transactions)?;
        Ok(Block { chain_id: self.tip.chain_id, height: self.tip.height.checked_add(1).ok_or(BlockError::HeightOverflow)?,
            previous: self.tip.hash(), transactions, state_root: state_root(&next) })
    }
    /// Local testing only. Never accept untrusted blocks or real assets.
    pub fn append(&mut self, block: Block) -> Result<(), BlockError> {
        if block.chain_id != self.tip.chain_id { return Err(BlockError::WrongChain); }
        if block.height != self.tip.height.checked_add(1).ok_or(BlockError::HeightOverflow)? { return Err(BlockError::WrongHeight); }
        if block.previous != self.tip.hash() { return Err(BlockError::WrongParent); }
        let next = self.transition(&block.transactions)?;
        if block.state_root != state_root(&next) { return Err(BlockError::WrongState); }
        self.ledger = next;
        self.tip = block;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn chain() -> LocalChain { LocalChain::genesis([9;32], &[([1;32],100)]).unwrap() }
    fn tx() -> Transaction { Transaction { sender:[1;32], receiver:[2;32], amount:40, nonce:0 } }
    #[test]
    fn deterministic_genesis() {
        let a = LocalChain::genesis([9;32], &[([1;32],100),([2;32],5)]).unwrap();
        let b = LocalChain::genesis([9;32], &[([2;32],5),([1;32],100)]).unwrap();
        assert_eq!(a.tip().hash(), b.tip().hash());
    }
    #[test]
    fn append_and_replay() {
        let mut c = chain();
        let block = c.propose(vec![tx()]).unwrap();
        c.append(block.clone()).unwrap();
        assert_eq!(c.ledger().account(&[2;32]).balance,40);
        assert_eq!(c.ledger().supply(),100);
        assert_eq!(c.append(block),Err(BlockError::WrongHeight));
        assert_eq!(c.propose(vec![tx()]),Err(BlockError::Ledger(LedgerError::WrongNonce)));
    }
    #[test]
    fn tampering_is_atomic() {
        let mut c = chain();
        let original = c.tip().hash();
        let mut block = c.propose(vec![tx()]).unwrap();
        block.transactions[0].amount = 41;
        assert_eq!(c.append(block),Err(BlockError::WrongState));
        assert_eq!(c.tip().hash(),original);
        assert_eq!(c.ledger().account(&[1;32]).balance,100);
        let mut block = c.propose(vec![tx()]).unwrap();
        block.previous = [0;32];
        assert_eq!(c.append(block),Err(BlockError::WrongParent));
    }
}
