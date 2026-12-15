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
