# Quantum Currency (QCY)
## Whitepaper v1.0 — research draft

15 December 2026 · Document revision, not a software release.

## Abstract

Quantum Currency (QCY) is a research protocol for a classical distributed ledger using post-quantum authentication, cryptographic agility, independent validation and privacy-oriented design. It does not require quantum computers. This document describes a prototype and proposed research program, not a financial product or finalized specification.

## 1. Threat model and objectives

Adversaries may control network peers, submit malformed transactions, replay messages, steal encrypted backups, or eventually possess cryptographically relevant quantum computers. Endpoint compromise, weak passwords, malicious dependencies and correlated validator failures remain serious risks. The objective is to protect authorization, supply integrity, availability and legitimate privacy under explicit assumptions; no absolute security guarantee is made.

## 2. Ledger and monetary integrity

The experimental account ledger uses 32-byte account identifiers, checked unsigned integer balances and monotonically increasing nonces. Genesis allocations must be unique and their sum must not exceed the proposed cap. A valid transfer requires a distinct recipient, positive amount, sufficient balance, matching chain identifier and expected nonce. A rejected transition must leave state unchanged. Fees, denominations and economic incentives remain unspecified.

## 3. Transaction authentication

The QCYTX001 canonical payload consists of an 8-byte format identifier, 32-byte chain identifier, 32-byte sender, 32-byte recipient, 8-byte big-endian amount and 8-byte big-endian nonce. ML-DSA-65 public keys (1,952 bytes) and signatures (3,309 bytes) form a 5,381-byte signed envelope. Sender addresses are domain-separated SHA3-256 hashes of public keys. Signature verification and sender binding precede ledger mutation. Algorithm identifiers, migration and stronger hash security margins require research. ML-KEM is a key establishment candidate, not a signature algorithm; SLH-DSA is an alternative signature candidate.

## 4. Block history and persistence

The signed-chain prototype commits to parent hash, height, transaction count and complete signed payloads. Versioned QCYSDB01 snapshots preserve history and revalidate signatures on restore from trusted genesis inputs. Local storage uses temporary files, synchronization and rename before acknowledging success. It assumes a single writer and has a 64 MiB snapshot limit. Checksums do not prevent rollback to a valid older snapshot. External trusted checkpoints, transactional storage, bounded resource consumption and crash recovery tests are required. The legacy unsigned prototype must be isolated before network exposure.

## 5. Wallet security

The QCYWLT01 prototype encrypts a 32-byte ML-DSA seed with XChaCha20-Poly1305 using a key derived by Argon2id (64 MiB, three iterations, one lane). Each backup uses a fresh 16-byte salt and 24-byte nonce; the header is authenticated. The 96-byte envelope includes a 16-byte authentication tag. Unix CLI functions create, address, verify, backup, restore and password rotation were implemented in the verified baseline. Password rotation does not revoke old backups. Secure directories, high-entropy passphrases, endpoint integrity and independent review remain essential.

## 6. P2P network and consensus

The planned network will evaluate Rust-libp2p, Tokio, authenticated transport, Kademlia discovery, GossipSub and established BFT consensus. Four equal-weight validators may tolerate one Byzantine fault under the chosen protocol assumptions; this is not yet a demonstrated QCY capability. Validator admission, quorum certificates, equivocation handling, state synchronization, membership changes and partition behavior must be specified. Conventional transport authentication is not automatically post-quantum secure. No production network or permissionless consensus is established.

## 7. Privacy research

The proposed Privacy Engine investigates transparent zero-knowledge proof systems, commitments, shielded transactions and selective disclosure. Research must address quantum soundness, proof costs, sender and recipient linkage, amount confidentiality, nullifiers or equivalent double-spend prevention, hidden inflation and network metadata. Existing elliptic-curve privacy constructions are not automatically quantum resistant. Privacy claims must be scoped and independently tested; absolute anonymity is not promised.

## 8. Economics and governance

The proposed cap is 1,000,000,000 QCY, with illustrative allocations of 75% public distribution, 10% network reserve, 10% research and 5% contributors. These are unapproved design inputs, not issued assets or a sale. Fees, base units, vesting, incentives, treasury and distribution require economic and legal review. QCY Improvement Proposals are intended to support open technical discussion; formal voting and governance are not established.

## 9. Evaluation and energy efficiency

Provisional public testnet goals include at least 100 finalized transactions per second, 2–5 seconds finality under specified normal load, 99.9% availability over a defined measurement window and at least 90 days of testing. These are targets, not measurements. At 100 transactions per second, raw signed transaction payload alone would be about 538 kB/s before transport and consensus overhead. Benchmark hardware, latency percentiles, CPU, memory, bandwidth, disk growth and energy per finalized transaction. Compare alternatives without assuming that avoiding mining guarantees low energy consumption.

## 10. Release gates and legal review

Roadmap order: Genesis v0.1, Quantum v0.2, Network v0.3, Public Testnet v0.4, Privacy v0.5 and conditional Mainnet v1.0. Privacy research begins earlier. Require reproducible builds, known-answer and interoperability tests, fuzzing, crash tests, adversarial consensus evaluation, independent cryptographic and privacy reviews, incident response and explicit go/no-go approval. Qualified German/EU legal advice must address applicable MiCA, AML, transfer-of-funds, data protection and other obligations before regulated activity. Test tokens have no intended financial value or entitlement to mainnet tokens.

## 11. Evidence and limitations

Verified historical baseline: CI run 49620070852, 16 core tests and one CLI filesystem test passed, strict Clippy passed. This is not an assertion about later commits. The preliminary audit identifies unresolved legacy isolation, rollback, storage, filesystem, consensus and independent review requirements. No real assets, public production network, guaranteed anonymity or proven system-wide quantum resistance.

## 12. References

NIST FIPS 204: https://csrc.nist.gov/pubs/fips/204/final
NIST FIPS 205: https://csrc.nist.gov/pubs/fips/205/final
NIST FIPS 203: https://csrc.nist.gov/pubs/fips/203/final
Argon2: https://www.rfc-editor.org/rfc/rfc9106.html
RustCrypto: https://docs.rs/ml-dsa/
Network research: https://libp2p.io/ and https://github.com/cometbft/cometbft
Project evidence: ROADMAP.md, AUDIT-2026-12-15.md and GitHub Actions run 49620070852.

## Architecture overview

```mermaid
flowchart TD
 W[Encrypted wallet] --> S[ML-DSA authentication] --> L[Deterministic ledger] --> B[Signed history] --> D[Local persistence]
 N[Planned P2P and BFT] -.-> B
 P[Planned Privacy Engine] -.-> S
```
