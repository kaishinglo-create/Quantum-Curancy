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
#[derive(Clone)]
pub struct SignedChain {
    ledger: Ledger,
    blocks: Vec<Vec<Vec<u8>>>,
    tip: Hash,
    genesis: Hash,
}
/// Trusted reference from outside the mutable snapshot storage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Checkpoint {
    pub height: u64,
    pub tip: Hash,
}
impl SignedChain {
    pub fn checkpoint(&self) -> Checkpoint {
        Checkpoint { height: self.blocks.len() as u64, tip: self.tip }
    }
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
    /// Signed transaction payloads at a one-based block height.
    /// Genesis has no transaction block.
    pub fn block_payloads(&self, height: u64) -> Option<&[Vec<u8>]> {
        let index = usize::try_from(height.checked_sub(1)?).ok()?;
        self.blocks.get(index).map(Vec::as_slice)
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
            let txs = rest[..size].as_chunks::<SIGNED_BYTES>().0.iter().map(|x| x.to_vec()).collect();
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

pub mod disk {
    use super::*;
    use std::{fs::{self, File, OpenOptions}, io::{self, Read, Write}, path::{Path, PathBuf}};
    const LIMIT: usize = 64 * 1024 * 1024;
    fn invalid() -> io::Error { io::Error::new(io::ErrorKind::InvalidData, "invalid signed snapshot") }
    pub struct PersistentSignedChain { chain: SignedChain, path: PathBuf, failed: bool }
    #[derive(Debug)]
    pub enum Error { Auth(AuthError), Io(io::Error), RecoveryRequired }
    fn save(chain: &SignedChain, path: &Path) -> io::Result<()> {
        let bytes = chain.snapshot();
        if bytes.len() > LIMIT { return Err(invalid()); }
        let mut name = path.as_os_str().to_os_string();
        name.push(".signed.tmp");
        let temp = PathBuf::from(name);
        let mut file = OpenOptions::new().write(true).create_new(true).open(&temp)?;
        let result = (|| {
            file.write_all(&bytes)?;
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
    impl PersistentSignedChain {
        /// Single writer only. Caller must exclusively own the path.
        pub fn create(path: &Path, chain: Hash, allocations: &[(AccountId,u64)]) -> io::Result<Self> {
            if path.try_exists()? { return Err(io::Error::from(io::ErrorKind::AlreadyExists)); }
            let chain = SignedChain::genesis(chain, allocations).map_err(|_| invalid())?;
            save(&chain, path)?;
            Ok(Self { chain, path: path.to_owned(), failed: false })
        }
        /// Replay and verify the snapshot, but do not claim rollback protection.
        /// Use open_at_checkpoint with an independently stored latest trusted reference.
        pub fn open(path: &Path, chain: Hash, allocations: &[(AccountId,u64)]) -> io::Result<Self> {
            let mut bytes = Vec::new();
            File::open(path)?.take((LIMIT+1) as u64).read_to_end(&mut bytes)?;
            let chain = SignedChain::restore(chain, allocations, &bytes).ok_or_else(invalid)?;
            Ok(Self { chain, path: path.to_owned(), failed: false })
        }
        /// Exact-tip recovery: reject older, newer, or divergent histories.
        /// The checkpoint must be stored outside the snapshot's rollback domain.
        /// A crash between snapshot save and checkpoint update requires manual reconciliation.
        pub fn open_at_checkpoint(path: &Path, chain: Hash, allocations: &[(AccountId,u64)], trusted: Checkpoint) -> io::Result<Self> {
            let restored = Self::open(path, chain, allocations)?;
            if restored.chain.checkpoint() != trusted {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "trusted checkpoint mismatch"));
            }
            Ok(restored)
        }
        /// Create a new backup without overwriting an existing file.
        /// Caller must supply a trusted, exclusively controlled directory.
        pub fn backup(&self, destination: &Path) -> io::Result<Checkpoint> {
            if self.failed { return Err(io::Error::other("recovery required")); }
            let bytes = self.chain.snapshot();
            if bytes.len() > LIMIT { return Err(invalid()); }
            let mut file = OpenOptions::new().write(true).create_new(true).open(destination)?;
            file.write_all(&bytes)?;
            file.sync_all()?;
            #[cfg(unix)]
            File::open(destination.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new(".")))?.sync_all()?;
            Ok(self.chain.checkpoint())
        }
        /// Restore only a verified backup matching an independently trusted checkpoint.
        /// Destination must be new; never overwrite a live chain.
        pub fn restore_backup(source: &Path, destination: &Path, chain: Hash, allocations: &[(AccountId,u64)], trusted: Checkpoint) -> io::Result<Self> {
            let verified = Self::open_at_checkpoint(source, chain, allocations, trusted)?;
            verified.backup(destination)?;
            Self::open_at_checkpoint(destination, chain, allocations, trusted)
        }
        pub fn chain(&self) -> &SignedChain { &self.chain }
        pub fn append(&mut self, parent: Hash, txs: Vec<Vec<u8>>) -> Result<Hash, Error> {
            if self.failed { return Err(Error::RecoveryRequired); }
            let mut next = self.chain.clone();
            let tip = next.append(parent, txs).map_err(Error::Auth)?;
            if let Err(e) = save(&next, &self.path) { self.failed = true; return Err(Error::Io(e)); }
            self.chain = next;
            Ok(tip)
        }
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn trusted_checkpoint_rejects_rollback() {
            let dir = std::env::temp_dir().join(format!("qcy-checkpoint-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
            fs::create_dir(&dir).unwrap();
            let path = dir.join("chain");
            let w = Wallet::generate();
            let allocations = [(w.address(),100)];
            let mut c = PersistentSignedChain::create(&path,[9;32],&allocations).unwrap();
            let old = fs::read(&path).unwrap();
            let before = c.chain().checkpoint();
            let tx = w.sign([9;32],[2;32],20,0).unwrap().encode([9;32]);
            c.append(c.chain().tip(),vec![tx]).unwrap();
            let trusted = c.chain().checkpoint();
            drop(c);
            assert!(PersistentSignedChain::open_at_checkpoint(&path,[9;32],&allocations,trusted).is_ok());
            assert!(PersistentSignedChain::open_at_checkpoint(&path,[9;32],&allocations,before).is_err());
            assert!(PersistentSignedChain::open_at_checkpoint(&path,[9;32],&allocations,Checkpoint { height: trusted.height, tip: [0;32] }).is_err());
            fs::write(&path,old).unwrap();
            assert!(PersistentSignedChain::open(&path,[9;32],&allocations).is_ok());
            assert!(PersistentSignedChain::open_at_checkpoint(&path,[9;32],&allocations,trusted).is_err());
            fs::remove_dir_all(dir).unwrap();
        }
        #[test]
        fn backup_restore_checkpoint_and_no_overwrite() {
            let dir = std::env::temp_dir().join(format!("qcy-backup-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
            fs::create_dir(&dir).unwrap();
            let path = dir.join("chain");
            let backup = dir.join("backup");
            let target = dir.join("restored");
            let w = Wallet::generate();
            let allocations = [(w.address(),100)];
            let mut c = PersistentSignedChain::create(&path,[9;32],&allocations).unwrap();
            let old = c.chain().checkpoint();
            let tx = w.sign([9;32],[2;32],20,0).unwrap().encode([9;32]);
            c.append(c.chain().tip(),vec![tx]).unwrap();
            let trusted = c.backup(&backup).unwrap();
            assert!(c.backup(&backup).is_err());
            assert!(PersistentSignedChain::restore_backup(&backup,&target,[9;32],&allocations,old).is_err());
            assert!(!target.exists());
            let restored = PersistentSignedChain::restore_backup(&backup,&target,[9;32],&allocations,trusted).unwrap();
            assert_eq!(restored.chain().ledger(),c.chain().ledger());
            assert!(PersistentSignedChain::restore_backup(&backup,&target,[9;32],&allocations,trusted).is_err());
            let mut bytes = fs::read(&backup).unwrap();
            bytes[10] ^= 1;
            fs::write(&backup,bytes).unwrap();
            assert!(PersistentSignedChain::restore_backup(&backup,&dir.join("bad"),[9;32],&allocations,trusted).is_err());
            fs::remove_dir_all(dir).unwrap();
        }
        #[test]
        fn durable_signed_append() {
            let dir = std::env::temp_dir().join(format!("qcy-signed-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
            fs::create_dir(&dir).unwrap();
            let path = dir.join("chain");
            let w = Wallet::generate();
            let allocations = [(w.address(),100)];
            let mut c = PersistentSignedChain::create(&path,[9;32],&allocations).unwrap();
            let tx = w.sign([9;32],[2;32],20,0).unwrap().encode([9;32]);
            let tip = c.append(c.chain().tip(),vec![tx]).unwrap();
            drop(c);
            let restored = PersistentSignedChain::open(&path,[9;32],&allocations).unwrap();
            assert_eq!(restored.chain().tip(),tip);
            assert_eq!(restored.chain().ledger().account(&[2;32]).balance,20);
            assert!(restored.chain().block_payloads(0).is_none());
            assert!(restored.chain().block_payloads(2).is_none());
            let payload = restored.chain().block_payloads(1).unwrap()[0].clone();
            let mut restored = restored;
            assert!(matches!(restored.append(tip, vec![payload]), Err(Error::Auth(AuthError::Ledger(LedgerError::WrongNonce)))));
            assert_eq!(restored.chain().checkpoint(), Checkpoint { height: 1, tip });
            assert_eq!(PersistentSignedChain::open(&path,[9;32],&allocations).unwrap().chain().checkpoint(), restored.chain().checkpoint());
            fs::remove_dir_all(dir).unwrap();
        }
    }
}

pub mod secure_wallet {
    //! Experimental encrypted backup format. No plaintext key files.
    use super::*;
    use argon2::{Algorithm, Argon2, Params, Version};
    use chacha20poly1305::{XChaCha20Poly1305, XNonce, KeyInit, aead::{Aead, Payload}};
    use zeroize::{Zeroize, Zeroizing};
    const MAGIC: &[u8;8] = b"QCYWLT01";
    const SIZE: usize = 96;
    #[derive(Debug, PartialEq, Eq)]
    pub enum WalletError { InvalidFormat, Password, Random, Crypto }
    fn derive(password: &[u8], salt: &[u8]) -> Result<Zeroizing<[u8;32]>, WalletError> {
        if password.is_empty() || password.len() > 1024 { return Err(WalletError::Password); }
        let params = Params::new(65536, 3, 1, Some(32)).map_err(|_| WalletError::Crypto)?;
        let mut key = Zeroizing::new([0u8;32]);
        Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
            .hash_password_into(password,salt,&mut key[..]).map_err(|_| WalletError::Crypto)?;
        Ok(key)
    }
    impl Wallet {
        /// Returns encrypted backup bytes; use a strong unique passphrase.
        pub fn encrypted_backup(&self, password: &[u8]) -> Result<Vec<u8>, WalletError> {
            if password.len() < 12 { return Err(WalletError::Password); }
            let mut header = [0u8;48];
            header[..8].copy_from_slice(MAGIC);
            getrandom::fill(&mut header[8..]).map_err(|_| WalletError::Random)?;
            let key = derive(password,&header[8..24])?;
            let cipher = XChaCha20Poly1305::new_from_slice(&key[..]).map_err(|_| WalletError::Crypto)?;
            let encrypted = cipher.encrypt(XNonce::from_slice(&header[24..48]),Payload { msg: self.key.as_seed().as_ref(), aad: &header }).map_err(|_| WalletError::Crypto)?;
            let mut out = header.to_vec();
            out.extend_from_slice(&encrypted);
            Ok(out)
        }
        pub fn recover_backup(bytes: &[u8], password: &[u8]) -> Result<Self, WalletError> {
            if bytes.len() != SIZE || &bytes[..8] != MAGIC { return Err(WalletError::InvalidFormat); }
            let key = derive(password,&bytes[8..24])?;
            let cipher = XChaCha20Poly1305::new_from_slice(&key[..]).map_err(|_| WalletError::Crypto)?;
            let plaintext = Zeroizing::new(cipher.decrypt(XNonce::from_slice(&bytes[24..48]),Payload { msg: &bytes[48..], aad: &bytes[..48] }).map_err(|_| WalletError::Crypto)?);
            let mut seed = ml_dsa::Seed::try_from(&plaintext[..]).map_err(|_| WalletError::InvalidFormat)?;
            let key = SigningKey::<MlDsa65>::from_seed(&seed);
            seed.as_mut_slice().zeroize();
            Ok(Self { key })
        }
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn backup_recovery_and_tamper() {
            let w = Wallet::generate();
            let password = b"test-only long passphrase";
            let mut bytes = w.encrypted_backup(password).unwrap();
            assert_eq!(bytes.len(), SIZE);
            let restored = Wallet::recover_backup(&bytes,password).unwrap();
            assert_eq!(restored.address(),w.address());
            assert!(restored.sign([9;32],[2;32],1,0).unwrap().verify([9;32]).is_ok());
            assert_ne!(bytes,w.encrypted_backup(password).unwrap());
            assert!(Wallet::recover_backup(&bytes,b"wrong password").is_err());
            assert!(Wallet::recover_backup(&bytes[..95],password).is_err());
            bytes[50] ^= 1;
            assert!(Wallet::recover_backup(&bytes,password).is_err());
            assert!(w.encrypted_backup(b"short").is_err());
        }
    }
}
