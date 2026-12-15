//! Experimental local ledger and block engine. Not safe for real assets.

pub const PROPOSED_MAX_SUPPLY: u64 = 1_000_000_000;

/// Calculate balances without mutating state. Authentication and replay checks
/// must be implemented separately before this can be used in a ledger.
pub fn transfer_balances(sender: u64, receiver: u64, amount: u64) -> Option<(u64, u64)> {
    if amount == 0 { return None; }
    Some((sender.checked_sub(amount)?, receiver.checked_add(amount)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transfer() { assert_eq!(transfer_balances(10, 2, 3), Some((7, 5))); }
    #[test]
    fn insufficient() { assert_eq!(transfer_balances(1, 0, 2), None); }
    #[test]
    fn overflow() { assert_eq!(transfer_balances(1, u64::MAX, 1), None); }
    #[test]
    fn zero() { assert_eq!(transfer_balances(1, 0, 0), None); }
}


use std::collections::BTreeMap;
pub type AccountId = [u8; 32];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Account { pub balance: u64, pub nonce: u64 }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LedgerError { DuplicateAccount, SupplyExceeded, InvalidTransfer, UnknownSender, WrongNonce, WrongChain, NonceOverflow }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ledger { chain_id: [u8; 32], accounts: BTreeMap<AccountId, Account>, supply: u64 }

impl Ledger {
    pub fn genesis(chain_id: [u8; 32], allocations: &[(AccountId, u64)]) -> Result<Self, LedgerError> {
        let mut accounts = BTreeMap::new();
        let mut supply = 0u64;
        for &(id, balance) in allocations {
            if accounts.insert(id, Account { balance, nonce: 0 }).is_some() { return Err(LedgerError::DuplicateAccount); }
            supply = supply.checked_add(balance).filter(|s| *s <= PROPOSED_MAX_SUPPLY).ok_or(LedgerError::SupplyExceeded)?;
        }
        Ok(Self { chain_id, accounts, supply })
    }
    pub fn supply(&self) -> u64 { self.supply }
    pub fn account(&self, id: &AccountId) -> Account { self.accounts.get(id).copied().unwrap_or_default() }
    /// Experimental unsigned state transition. NOT safe for untrusted input.
    /// Caller authentication is not implemented. Never use with real assets.
    pub fn apply_unsigned(&mut self, chain_id: [u8; 32], sender: AccountId, receiver: AccountId, amount: u64, nonce: u64) -> Result<(), LedgerError> {
        if chain_id != self.chain_id { return Err(LedgerError::WrongChain); }
        if sender == receiver { return Err(LedgerError::InvalidTransfer); }
        let from = self.accounts.get(&sender).copied().ok_or(LedgerError::UnknownSender)?;
        let to = self.account(&receiver);
        if nonce != from.nonce { return Err(LedgerError::WrongNonce); }
        let next = nonce.checked_add(1).ok_or(LedgerError::NonceOverflow)?;
        let (a,b) = transfer_balances(from.balance, to.balance, amount).ok_or(LedgerError::InvalidTransfer)?;
        self.accounts.insert(sender, Account { balance: a, nonce: next });
        self.accounts.insert(receiver, Account { balance: b, nonce: to.nonce });
        Ok(())
    }
}
#[cfg(test)]
mod ledger_tests {
    use super::*;
    #[test]
    fn conservation_and_replay() {
        let (c,a,b)=([0;32],[1;32],[2;32]);
        let mut l=Ledger::genesis(c,&[(a,100)]).unwrap();
        assert_eq!(l.apply_unsigned(c,a,b,40,0),Ok(()));
        assert_eq!(l.account(&a).balance,60);
        assert_eq!(l.account(&b).balance,40);
        assert_eq!(l.supply(),100);
        let before=l.clone();
        assert_eq!(l.apply_unsigned(c,a,b,40,0),Err(LedgerError::WrongNonce));
        assert_eq!(l.apply_unsigned(c,a,b,61,1),Err(LedgerError::InvalidTransfer));
        assert_eq!(l.apply_unsigned([9;32],a,b,1,1),Err(LedgerError::WrongChain));
        assert_eq!(l,before);
    }
    #[test]
    fn invalid_genesis() {
        assert_eq!(Ledger::genesis([0;32],&[([1;32],1),([1;32],2)]),Err(LedgerError::DuplicateAccount));
        assert_eq!(Ledger::genesis([0;32],&[([1;32],PROPOSED_MAX_SUPPLY+1)]),Err(LedgerError::SupplyExceeded));
    }
}

pub mod block;

pub mod quantum;
