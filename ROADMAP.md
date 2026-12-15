# QCY Roadmap

## Part 1 — QCY Genesis v0.1 Alpha

Status: experimental development; no real assets. Implementation status is not a security certification or a release.

### 1.1 — Deterministic ledger

- [x] Rust project foundation and checked balance arithmetic
- [x] Genesis allocations and deterministic account storage (BTreeMap)
- [x] Account balances and unsigned experimental state transitions
- [x] Nonce checks against repeated transactions within the same ledger
- [x] Chain-ID checks and rejection of invalid transfers
- [x] Checked arithmetic, duplicate genesis account rejection and supply cap enforcement
- [x] Add unit tests for transfers, overflow, insufficient funds, zero amounts, replay, wrong chain, invalid genesis and unchanged state after rejected transfers
- [ ] Compile and execute all tests; verify supply conservation with property tests
- [ ] Define canonical transaction encoding and threat model

Implementation reference: [ledger commit 17d8e7c](https://github.com/kaishinglo-create/Quantum-Curancy/commit/17d8e7ca5b191fb5c6806fd9b2f459266ccaeb1d1c2bfe549a7763eb21f7fdcd).

The proposed cap of 1,000,000,000 integer units is provisional; denomination and tokenomics are not finalized. Unsigned transfers have no sender authentication and must not be exposed to untrusted users.

### 1.2 — QCY Block Engine v0.1

- [ ] Define canonical genesis block and block header
- [ ] Evaluate SHA3 hash functions and specify domain separation
- [ ] Implement deterministic block hashing and previous-block linkage
- [ ] Validate block height, chain ID, transaction commitments and state transitions
- [ ] Reject invalid blocks atomically; test tampering and replay
- [ ] Add persistent storage and restart/recovery tests
- [ ] Add GitHub Actions for compilation, formatting, Clippy and automated tests

### 1.3 — Quantum Engine and wallet

- [ ] Evaluate Rust ML-DSA-65 implementations, audit status and NIST test vectors
- [ ] Implement authenticated transactions, canonical signing and address derivation
- [ ] Evaluate SLH-DSA as an alternative and ML-KEM for key establishment only
- [ ] Design cryptographic agility, downgrade protection and secure key management
- [ ] Implement experimental CLI wallet and test invalid signatures and double spending

### 1.4 — Network and consensus foundations

- [ ] Evaluate Rust-libp2p, Kademlia and GossipSub
- [ ] Define peer identity, discovery, synchronization and resource limits
- [ ] Evaluate established BFT consensus and validator authentication
- [ ] Test Sybil, eclipse, denial-of-service and network partition scenarios
- [ ] Run a local four-validator, equal-weight test network before public deployment

### 1.5 — Exit criteria for public testnet preparation

- [ ] All core tests and CI checks pass
- [ ] Deterministic state transitions and supply invariants verified
- [ ] Signed transactions, block validation and consensus tested
- [ ] Document node setup, threat model and known limitations
- [ ] Prepare public testnet infrastructure, monitoring, explorer, faucet with valueless test tokens, and incident/reset procedures
- [ ] Complete security review and explicit go/no-go decision before public launch

Architecture choices and version labels are proposals until validated. No mainnet launch or real funds are authorized by this roadmap.

## Part 2 — QCY Quantum Engine v0.2: Post-Quantum Cryptography & Wallet Security

Status: proposed research and implementation milestones. No cryptographic implementation or audit is claimed. This section expands the preliminary objectives in Part 1.3.

### 2.1 — Algorithm selection

| Algorithm | Role | Signature size |
| --- | --- | ---: |
| Ed25519 | Classical comparison only | 64 bytes |
| ML-DSA-44 | Evaluation candidate | 2,420 bytes |
| ML-DSA-65 | Preferred initial signature candidate | 3,309 bytes |
| ML-DSA-87 | Higher security category alternative | 4,627 bytes |
| SLH-DSA | Hash-based alternative | Parameter-dependent |
| ML-KEM | Key establishment only, not signatures | N/A |
| SHA3-512 | Hash candidate, subject to evaluation | N/A |

- [ ] Evaluate RustCrypto and other maintained implementations, licensing, audit status and side-channel resistance.
- [ ] Benchmark key generation, signing, verification, memory and bandwidth on representative hardware.
- [ ] Specify algorithm identifiers, versioning and canonical encodings.

### 2.2 — Quantum Engine implementation

- [ ] Integrate ML-DSA-65 key generation with a secure OS randomness source.
- [ ] Define versioned QCY addresses bound to public keys and algorithm identifiers.
- [ ] Specify canonical transaction signing with domain separation, chain ID, nonce and all security-critical fields.
- [ ] Implement signing and strict verification before ledger mutation.
- [ ] Reject malformed keys, signatures, wrong-chain transactions and replay attempts.
- [ ] Define validator signatures and evaluate hybrid network authentication separately.
- [ ] Design cryptographic agility, migration and downgrade protection.

### 2.3 — Wallet security

- [ ] Build an experimental CLI wallet with secure key generation and encrypted storage.
- [ ] Define backup, recovery, key rotation and secret-memory handling.
- [ ] Prevent accidental secret disclosure in logs and debug output.
- [ ] Test wallet interoperability, invalid inputs and recovery procedures.

### 2.4 — Verification and release gates

- [ ] Pass applicable NIST known-answer tests and interoperability tests.
- [ ] Add negative tests, fuzzing and property tests for signature validation and ledger invariants.
- [ ] Measure transaction size, verification throughput and denial-of-service resource limits.
- [ ] Document threat model, security assumptions, dependencies and unresolved risks.
- [ ] Obtain independent cryptographic and implementation review before any real assets.

### 2.5 — Technical references

- [NIST FIPS 204 — ML-DSA](https://csrc.nist.gov/pubs/fips/204/final)
- [NIST FIPS 205 — SLH-DSA](https://csrc.nist.gov/pubs/fips/205/final)
- [NIST FIPS 203 — ML-KEM](https://csrc.nist.gov/pubs/fips/203/final)
- [RustCrypto ML-DSA documentation](https://docs.rs/ml-dsa/)

These are proposed milestones based on the available research summary and published standards, not a reproduction of the complete Deep Research report. Post-quantum resistance is a design objective, not a guarantee.

## Genesis v0.1.0
- [ ] Define transaction encoding and threat model
- [ ] Evaluate ML-DSA libraries in Rust
- [ ] Implement local ledger and wallet
- [ ] Test replay, overflow and double spending

## Testnet
- [ ] Evaluate consensus and network adversarial behavior
- [ ] Independent security review

## Mainnet
- [ ] Legal review, governance and security audits

No real funds until independently reviewed.
