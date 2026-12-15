//! Opt-in local transaction relay. Trusted genesis, no mining or finality.
use super::{gossipsub, invalid, Result};
use qcy_core::{network::{AdmissionError, Mempool}, quantum::{SignedChain, SIGNED_BYTES}};
use std::{fs::File, io::Read, path::Path};

const MAGIC: &[u8; 8] = b"QCYGEN01";
const MAX_ACCOUNTS: usize = 4096;
const MAX_GENESIS: usize = 40 + MAX_ACCOUNTS * 40;

pub(super) struct Relay {
    chain: SignedChain,
    pool: Mempool,
    topic: gossipsub::IdentTopic,
}

impl Relay {
    /// Canonical local file: magic, chain ID, then sorted (address, u64 BE balance) records.
    pub(super) fn from_genesis(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < 40 || bytes.len() > MAX_GENESIS || &bytes[..8] != MAGIC
            || !(bytes.len() - 40).is_multiple_of(40) {
            return Err(invalid("Invalid local genesis format").into());
        }
        let chain_id = bytes[8..40].try_into()?;
        let mut allocations = Vec::new();
        let (entries, remainder) = bytes[40..].as_chunks::<40>();
        if !remainder.is_empty() {
            return Err(invalid("Invalid local genesis format").into());
        }
        for entry in entries {
            let id: [u8;32] = entry[..32].try_into()?;
            let balance = u64::from_be_bytes(entry[32..].try_into()?);
            if balance == 0 || allocations.last().is_some_and(|(previous,_)| *previous >= id) {
                return Err(invalid("Genesis entries must be sorted, unique and positive").into());
            }
            allocations.push((id,balance));
        }
        let chain = SignedChain::genesis(chain_id,&allocations).map_err(|_| invalid("Invalid genesis allocations"))?;
        let mut name = String::from("qcy/dev/0.3/tx/");
        use std::fmt::Write as _;
        for b in chain.tip() { write!(&mut name,"{b:02x}")?; }
        let topic = gossipsub::IdentTopic::new(name);
        let pool = Mempool::new(&chain);
        Ok(Self { chain, pool, topic })
    }
    pub(super) fn topic(&self) -> gossipsub::IdentTopic { self.topic.clone() }
    pub(super) fn admit(&mut self, bytes: &[u8]) -> std::result::Result<(),AdmissionError> {
        self.pool.admit(&self.chain,bytes)
    }
    pub(super) fn len(&self) -> usize { self.pool.len() }
    pub(super) fn validate(&mut self, message: &gossipsub::Message) -> gossipsub::MessageAcceptance {
        use gossipsub::MessageAcceptance::{Accept,Ignore,Reject};
        if message.topic != self.topic.hash() { return Reject; }
        match self.admit(&message.data) {
            Ok(()) => Accept,
            Err(AdmissionError::InvalidEnvelope) => Reject,
            // State-dependent or duplicate messages are not evidence of malicious peers.
            Err(_) => Ignore,
        }
    }
}

fn bounded_file(path: &Path, max: usize) -> Result<Vec<u8>> {
    let file = File::open(path)?;
    if !file.metadata()?.is_file() { return Err(invalid("Expected regular file").into()); }
    let mut bytes = Vec::new();
    file.take((max+1) as u64).read_to_end(&mut bytes)?;
    if bytes.len() > max { return Err(invalid("Input file too large").into()); }
    Ok(bytes)
}
pub(super) fn load(path: &Path) -> Result<Relay> {
    Relay::from_genesis(&bounded_file(path,MAX_GENESIS)?)
}
pub(super) fn load_tx(path: &Path) -> Result<Vec<u8>> {
    let bytes = bounded_file(path,SIGNED_BYTES)?;
    if bytes.len() != SIGNED_BYTES { return Err(invalid("Invalid signed transaction length").into()); }
    Ok(bytes)
}

#[cfg(test)]
pub(super) fn fixture(chain_id: [u8;32], account: [u8;32], balance: u64) -> Vec<u8> {
    let mut bytes = MAGIC.to_vec();
    bytes.extend_from_slice(&chain_id);
    bytes.extend_from_slice(&account);
    bytes.extend_from_slice(&balance.to_be_bytes());
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;
    use qcy_core::quantum::Wallet;
    #[test]
    fn rejects_wrong_chain_tamper_duplicate_and_committed_replay() {
        let w = Wallet::generate();
        let genesis = fixture([9;32],w.address(),100);
        let mut r = Relay::from_genesis(&genesis).unwrap();
        let mut other = Relay::from_genesis(&fixture([8;32],w.address(),100)).unwrap();
        assert_ne!(r.topic().hash(),other.topic().hash());
        let signed = w.sign([9;32],[2;32],20,0).unwrap().encode([9;32]);
        assert_eq!(other.admit(&signed),Err(AdmissionError::InvalidEnvelope));
        let mut tampered = signed.clone();
        tampered[119] ^= 1;
        assert_eq!(r.admit(&tampered),Err(AdmissionError::InvalidEnvelope));
        assert!(r.admit(&[0;120]).is_err());
        assert_eq!(r.len(),0);
        assert!(r.admit(&signed).is_ok());
        assert_eq!(r.admit(&signed),Err(AdmissionError::SenderAlreadyPending));
        r.chain.append(r.chain.tip(),vec![signed.clone()]).unwrap();
        assert_eq!(r.admit(&signed),Err(AdmissionError::StaleCheckpoint));
        r.pool = Mempool::new(&r.chain);
        assert!(matches!(r.admit(&signed),Err(AdmissionError::Ledger(_))));
        assert_eq!(r.len(),0);
        assert!(Relay::from_genesis(&genesis[..genesis.len()-1]).is_err());
        let mut repeated = genesis.clone();
        repeated.extend_from_slice(&genesis[40..]);
        assert!(Relay::from_genesis(&repeated).is_err());
    }
}
