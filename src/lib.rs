//! Experimental ledger arithmetic. Not a blockchain or a secure wallet.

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
