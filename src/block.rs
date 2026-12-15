//! Canonical transaction encoding and opt-in legacy unsigned prototype.
use crate::AccountId;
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
// Canonical unsigned signing payload, independent of the legacy block hash format.
pub const TRANSACTION_BYTES: usize = 120;
impl Transaction {
    pub fn encode(&self, chain_id: Hash) -> [u8; TRANSACTION_BYTES] {
        let mut out = [0; TRANSACTION_BYTES];
        out[..8].copy_from_slice(b"QCYTX001");
        out[8..40].copy_from_slice(&chain_id);
        out[40..72].copy_from_slice(&self.sender);
        out[72..104].copy_from_slice(&self.receiver);
        out[104..112].copy_from_slice(&self.amount.to_be_bytes());
        out[112..120].copy_from_slice(&self.nonce.to_be_bytes());
        out
    }
    pub fn decode(bytes: &[u8], chain_id: Hash) -> Option<Self> {
        if bytes.len() != TRANSACTION_BYTES || &bytes[..8] != b"QCYTX001" || bytes[8..40] != chain_id { return None; }
        Some(Self { sender: bytes[40..72].try_into().ok()?, receiver: bytes[72..104].try_into().ok()?, amount: u64::from_be_bytes(bytes[104..112].try_into().ok()?), nonce: u64::from_be_bytes(bytes[112..120].try_into().ok()?) })
    }
    pub fn id(&self, chain_id: Hash) -> Hash {
        Sha3_256::digest(self.encode(chain_id)).into()
    }
}
#[cfg(test)]
mod encoding_tests {
    use super::*;
    #[test]
    fn canonical_payload() {
        let tx = Transaction { sender: [1;32], receiver: [2;32], amount: 42, nonce: 3 };
        let bytes = tx.encode([9;32]);
        assert_eq!(&bytes[..8], b"QCYTX001");
        assert_eq!(&bytes[104..112], &42u64.to_be_bytes());
        assert_eq!(Transaction::decode(&bytes, [9;32]), Some(tx.clone()));
        assert_eq!(Transaction::decode(&bytes, [8;32]), None);
        assert_eq!(Transaction::decode(&bytes[..119], [9;32]), None);
        assert_ne!(tx.id([9;32]), tx.id([8;32]));
    }
}


/// Unsigned local experiments only. Excluded from default production builds.
#[cfg(any(test, feature = "legacy-unsigned"))]
pub mod legacy {
use super::*;
use crate::{Ledger, LedgerError};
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
    history: Vec<Block>,
    allocations: Vec<(AccountId, u64)>,
}
impl LocalChain {
    pub fn genesis(chain_id: Hash, allocations: &[(AccountId,u64)]) -> Result<Self, LedgerError> {
        let ledger = Ledger::genesis(chain_id, allocations)?;
        let tip = Block { chain_id, height: 0, previous: [0;32], transactions: vec![], state_root: state_root(&ledger) };
        Ok(Self { ledger, history: vec![tip.clone()], tip, allocations: allocations.to_vec() })
    }
    pub fn tip(&self) -> &Block { &self.tip }
    pub fn history(&self) -> &[Block] { &self.history }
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
        self.history.push(block.clone());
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


pub mod storage {
    //! Versioned local snapshots. Single writer, trusted local filesystem only.
    use super::*;
    use std::{fs::{self, File, OpenOptions}, io::{self, Read, Write}, path::Path};
    const MAGIC: &[u8; 8] = b"QCYDB001";
    const LIMIT: u64 = 64 * 1024 * 1024;
    fn invalid() -> io::Error { io::Error::new(io::ErrorKind::InvalidData, "invalid QCY snapshot") }
    fn number(r: &mut impl Read) -> io::Result<u64> {
        Ok(u64::from_be_bytes(array(r)?))
    }
    fn array<const N: usize>(r: &mut impl Read) -> io::Result<[u8; N]> {
        let mut b = [0; N]; r.read_exact(&mut b)?; Ok(b)
    }
    fn put(w: &mut impl Write, n: u64) -> io::Result<()> { w.write_all(&n.to_be_bytes()) }
    impl LocalChain {
        /// Save a complete snapshot using a same-directory temporary file and rename.
        /// Directory sync is supported on Unix. A stale temporary file requires manual review.
        pub fn save(&self, path: &Path) -> io::Result<()> {
            if self.allocations.len() > 100_000 { return Err(invalid()); }
            let mut data = Vec::new();
            data.write_all(MAGIC)?;
            data.write_all(&self.tip.chain_id)?;
            put(&mut data, self.allocations.len() as u64)?;
            for (id, amount) in &self.allocations {
                data.write_all(id)?; put(&mut data, *amount)?;
            }
            put(&mut data, self.history.len() as u64)?;
            for b in &self.history {
                put(&mut data, b.height)?;
                data.write_all(&b.previous)?;
                data.write_all(&b.state_root)?;
                put(&mut data, b.transactions.len() as u64)?;
                for t in &b.transactions {
                    data.write_all(&t.sender)?; data.write_all(&t.receiver)?;
                    put(&mut data, t.amount)?; put(&mut data, t.nonce)?;
                }
                if data.len() as u64 > LIMIT - 32 { return Err(invalid()); }
            }
            let checksum = Sha3_256::digest(&data);
            data.extend_from_slice(&checksum);
            let mut name = path.as_os_str().to_os_string();
            name.push(".tmp");
            let temp = std::path::PathBuf::from(name);
            let mut file = OpenOptions::new().write(true).create_new(true).open(&temp)?;
            let result = (|| {
                file.write_all(&data)?;
                file.sync_all()?;
                drop(file);
                fs::rename(&temp, path)?;
                #[cfg(unix)]
                File::open(path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new(".")))?.sync_all()?;
                Ok(())
            })();
            if result.is_err() { let _ = fs::remove_file(&temp); }
            result
        }
        /// Replay every stored block against the caller's trusted genesis hash.
        pub fn load(path: &Path, expected_genesis: Hash) -> io::Result<Self> {
            let mut data = Vec::new();
            File::open(path)?.take(LIMIT + 1).read_to_end(&mut data)?;
            if data.len() < 32 || data.len() as u64 > LIMIT { return Err(invalid()); }
            let end = data.len() - 32;
            if Sha3_256::digest(&data[..end])[..] != data[end..] { return Err(invalid()); }
            let mut r = &data[..end];
            if &array::<8>(&mut r)? != MAGIC { return Err(invalid()); }
            let chain_id = array(&mut r)?;
            let n = number(&mut r)?;
            if n > 100_000 || n > (r.len() / 40) as u64 { return Err(invalid()); }
            let mut allocations = Vec::new();
            for _ in 0..n { allocations.push((array(&mut r)?, number(&mut r)?)); }
            let mut chain = Self::genesis(chain_id, &allocations).map_err(|_| invalid())?;
            if chain.tip().hash() != expected_genesis { return Err(invalid()); }
            let count = number(&mut r)?;
            if count == 0 || count > (r.len() / 80) as u64 { return Err(invalid()); }
            for i in 0..count {
                let height = number(&mut r)?;
                let previous = array(&mut r)?;
                let state_root = array(&mut r)?;
                let n = number(&mut r)?;
                if n > MAX_TRANSACTIONS as u64 || n > (r.len() / 80) as u64 { return Err(invalid()); }
                let mut transactions = Vec::new();
                for _ in 0..n {
                    transactions.push(Transaction { sender: array(&mut r)?, receiver: array(&mut r)?, amount: number(&mut r)?, nonce: number(&mut r)? });
                }
                let block = Block { chain_id, height, previous, transactions, state_root };
                if i == 0 {
                    if &block != chain.tip() { return Err(invalid()); }
                } else { chain.append(block).map_err(|_| invalid())?; }
            }
            if !r.is_empty() { return Err(invalid()); }
            Ok(chain)
        }
    }
    /// Owns the local chain and persists each accepted block before reporting success.
    /// Requires exclusive external ownership of the path. On any I/O failure,
    /// stop and reopen: rename may already have succeeded before directory sync failed.
    pub struct PersistentChain {
        chain: LocalChain,
        path: std::path::PathBuf,
        failed: bool,
    }
    #[derive(Debug)]
    pub enum PersistError { Block(BlockError), Io(io::Error), RecoveryRequired }
    impl PersistentChain {
        pub fn open(path: &Path, genesis: Hash) -> io::Result<Self> {
            Ok(Self { chain: LocalChain::load(path, genesis)?, path: path.to_owned(), failed: false })
        }
        pub fn chain(&self) -> &LocalChain { &self.chain }
        pub fn append(&mut self, block: Block) -> Result<(), PersistError> {
            if self.failed { return Err(PersistError::RecoveryRequired); }
            let mut next = self.chain.clone();
            next.append(block).map_err(PersistError::Block)?;
            if let Err(e) = next.save(&self.path) {
                self.failed = true;
                return Err(PersistError::Io(e));
            }
            self.chain = next;
            Ok(())
        }
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn restart_and_corruption() {
            let dir = std::env::temp_dir().join(format!("qcy-test-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
            fs::create_dir(&dir).unwrap();
            let path = dir.join("chain");
            let mut c = LocalChain::genesis([9;32], &[([1;32],100)]).unwrap();
            let genesis = c.tip().hash();
            for nonce in 0..2 {
                let b = c.propose(vec![Transaction { sender:[1;32], receiver:[2;32], amount:10, nonce }]).unwrap();
                c.append(b).unwrap();
            }
            c.save(&path).unwrap();
            let loaded = LocalChain::load(&path, genesis).unwrap();
            assert_eq!(loaded.history(), c.history());
            assert_eq!(loaded.ledger(), c.ledger());
            assert!(LocalChain::load(&path, [0;32]).is_err());
            let mut persistent = PersistentChain::open(&path, genesis).unwrap();
            let b = persistent.chain().propose(vec![]).unwrap();
            persistent.append(b).unwrap();
            assert_eq!(LocalChain::load(&path, genesis).unwrap().history().len(), 4);
            let mut bytes = fs::read(&path).unwrap();
            bytes[10] ^= 1;
            fs::write(&path, bytes).unwrap();
            assert!(LocalChain::load(&path, genesis).is_err());
            fs::remove_dir_all(dir).unwrap();
        }
    }
}

}
