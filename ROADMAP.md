# Quantum Currency (QCY) — Roadmap 1.0

Document version: 1.0 | 2026-12-15

Status: consolidated development baseline, not a software release or launch authorization.

## Implementation checkpoint — 15 December 2026

**Transaction propagation work package 01 (2026-12-15):** opt-in local genesis-bound signed GossipSub relay, ML-DSA-65 and ledger admission, bounded mempool, duplicate and wrong-chain rejection, three-node forwarding and core committed-nonce replay tests added. CI pending. No node-side chain advancement, durable replay protection across restarts, synchronization, consensus or public network. See [NETWORK-DEV.md](docs/NETWORK-DEV.md).



**P2P follow-up (2026-12-15):** fixed E0507 by borrowing Identify data in the test pattern guard. Added Kademlia routing and local query test, signed development-topic GossipSub with bounded size and application validation, and opt-in persistent Unix node identities (private but unencrypted transport keys). Verified CI run 49628662785 (20/20 default, 20/20 legacy, 24/24 P2P, all Clippy checks passed; scoped macro compatibility allowance). No transaction relay, validator authorization, block sync, full egress isolation or post-quantum transport. See [NETWORK-DEV.md](docs/NETWORK-DEV.md).



**Network transport update (2026-12-15):** Previous authenticated admission baseline passed CI run 49625087984 (20/20 tests in each of default and legacy builds; strict Clippy passed). Added opt-in libp2p 0.56 node CLI with ephemeral Ed25519 identity, TCP/Noise/Yamux, Identify, Ping and optional private-LAN mDNS discovery. Default loopback only; discovered LAN peers are reported, manual bootstrap required. Two-node loopback and address-policy tests passed in CI 49628662785. Kademlia, signed development-topic GossipSub and persistent Unix peer identity also tested. No transaction relay, post-quantum channel, consensus or public network. See [network development guide](docs/NETWORK-DEV.md).



**Source updates (CI verification pending):**
- Default builds exclude the legacy unsigned block and snapshot engine. Legacy experiments are available only in unit tests or with the explicit `legacy-unsigned` Cargo feature. The raw ledger mutation method is private.
- Unix CLI supports offline `wallet sign FILE CHAIN_HEX RECEIVER_HEX AMOUNT NONCE DEST` with input checks, signature self-verification and non-overwriting file output. It does not submit transactions or check the current balance/nonce.
- Signed snapshots support exact-tip `open_at_checkpoint` validation against an externally trusted checkpoint. Older, newer and divergent histories are rejected. The ordinary open API does not prevent rollback. External checkpoint storage, atomic coordination and crash recovery policy remain open.
- Network Engine v0.3 has a local admission prototype: fixed envelope length, authenticated ledger validation, maximum 256 pending transactions, one pending transaction per sender and stale-tip rejection. Local P2P transport and discovery now tested; no transaction relay, synchronization or consensus yet.
- CI now checks default and legacy-feature builds, including strict Clippy. New tests are committed; no new successful test result is claimed.

Last verified pre-hardening reference: [CI run 49624473428](https://github.com/kaishinglo-create/Quantum-Curancy/actions/runs/49624473428). Mainnet remains NO-GO.

## Vision and execution order

QCY is an experimental digital currency project pursuing post-quantum resistance, decentralization, privacy and energy efficiency. These are design objectives, not verified guarantees.

| Phase | Version | Milestone | Current status |
| --- | --- | --- | --- |
| 1 | v0.1 | Genesis Engine | Prototype tested; additional hardening pending CI |
| 2 | v0.2 | Quantum Engine | Signed history, encrypted wallet and CLI prototype; latest hardening pending CI |
| 3 | v0.3 | Network Engine | Local admission, transport, DHT, signed development gossip and identity persistence tested; transaction relay and consensus planned |
| 4 | v0.4 | Public Testnet | Planned |
| 5 | v0.5 | Privacy Engine | Planned; research begins in parallel with core design |
| 6 | v1.0 | Mainnet | Conditional on all prior gates |

Each phase requires documented acceptance evidence before progression. No fixed mainnet date, real funds, token sale or approved token allocation. All performance and infrastructure targets remain provisional.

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

Latest update: QCYTX001 canonical unsigned 120-byte transaction payload with chain ID, fixed-width big-endian fields and SHA3-256 ID; PersistentChain wrapper saves validated blocks before reporting success and requires reopening after I/O errors. Legacy block hash and snapshot format retained. CI checkout upgraded to v5 with full history and exact SHA verification; previous checkout failed, new CI result not yet verified. No signatures, automatic rollback protection or concurrent writers.

Implementation update: experimental SHA3-256 local block engine, deterministic genesis, state commitment, parent linkage, height checks and atomic state transitions are committed in src/block.rs. Unit tests and CI workflow are added; execution results are not yet verified. Full in-memory history and versioned local snapshot save/load with checksum, trusted genesis and replay validation are now implemented in src/block.rs. Restart/corruption test added; CI results pending. Explicit save is required; single-writer local prototype, 64 MiB snapshot limit, no rollback protection or database scalability. Authenticated transactions, canonical wire encoding and consensus remain open. No untrusted input or real assets.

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

Wallet CLI update (2026-12-15): CI run 18 passed 16/16 tests and strict Clippy for encrypted wallet core. Unix CLI added for create/address/verify/backup/restore/passwd, hidden passwords, private directory and file permission checks, non-overwriting encrypted file publication and filesystem test. Password rotation writes a new file without deleting the original; old backups retain their old passwords. CLI CI pending. Transaction signing CLI, concurrent filesystem adversary hardening, Windows support and independent audit remain open.

Wallet update: QCYWLT01 encrypted 96-byte backup and recovery prototype, Argon2id (64 MiB, 3 iterations, 1 lane), XChaCha20-Poly1305, random salt and nonce, zeroized derived key and decrypted seed, tests for recovery, wrong password, tampering and truncation. Caller must securely persist encrypted bytes; CLI and file permissions remain open. Prior signed persistence CI run 15 passed 15/15 tests and Clippy; new wallet CI pending. Independent audit remains mandatory.

Implementation update: experimental RustCrypto ml-dsa 0.1.3 integration in src/quantum.rs, OS-random key generation, domain-separated SHA3-256 account IDs, canonical payload signing, sender binding and signed local ledger transitions. Dependency is not independently audited. Signed block validation, serialization, persistence, wallet key storage and independent security review remain open. CI checkout now explicitly initializes SHA-256 Git object format after observed SHA-1/SHA-256 mismatch; test results pending.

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

## Part 3 — QCY Network Engine v0.3: Decentralized P2P Network & Consensus

Status: proposed architecture and development milestones; not yet implemented or validated. Expands Part 1.4.

### 3.1 — P2P infrastructure
- [ ] Evaluate and integrate Rust-libp2p and Tokio; evaluate TCP and QUIC transports.
- [ ] Define versioned peer identities, authenticated sessions and protocol negotiation.
- [ ] Implement Kademlia peer discovery and GossipSub message dissemination.
- [ ] Provide multiple independently operated bootstrap nodes, peer persistence, NAT traversal and relay support without permanent central dependencies.
- [ ] Evaluate ML-DSA-65 node authentication and ML-KEM hybrid key establishment; standard libp2p transport is not automatically post-quantum secure.
- [ ] Specify canonical, bounded message formats, chain IDs and downgrade protection.

### 3.2 — Transaction and block propagation
- [ ] Implement transaction gossip, duplicate suppression, bounded mempool and signature checks before acceptance.
- [ ] Implement block propagation and independent block validation by full nodes.
- [ ] Implement chain synchronization, authenticated checkpoints where required, bounded requests and recovery after disconnects.
- [ ] Benchmark bandwidth, latency, CPU and memory overhead of post-quantum signatures.

### 3.3 — Consensus and validator management
- [ ] Evaluate established BFT protocols (including CometBFT as a reference), rather than inventing an unreviewed consensus protocol.
- [ ] Specify validator admission, voting weights, authenticated votes, quorum rules, finality, membership changes and governance.
- [ ] Start with four equal-weight validators in a local test network. Under the selected BFT protocol's assumptions, n >= 3f + 1 permits tolerance of one Byzantine validator; liveness depends on network and protocol assumptions.
- [ ] Evaluate energy consumption without proof-of-work mining and design economic Sybil resistance before permissionless participation.

### 3.4 — Network security
- [ ] Mitigate Sybil and eclipse attacks with validator admission rules, diverse peer selection and independent outbound connections.
- [ ] Mitigate DoS/DDoS with connection quotas, message size limits, rate limits, bounded queues and verification budgets.
- [ ] Reject replayed transactions, wrong-chain messages, invalid signatures and manipulated blocks.
- [ ] Test network partitions, Byzantine equivocation, malicious peers, bootstrap outages and recovery without violating finality.
- [ ] Evaluate privacy and metadata leakage; document transport and authentication limitations.
- [ ] Conduct independent network and consensus security review.

### 3.5 — Proposed module structure
Under qcy-network/src/: peer.rs, discovery.rs, transport.rs, gossip.rs, sync.rs, protocol.rs, security.rs, validator.rs, config.rs and lib.rs. Module boundaries remain provisional.

### 3.6 — Acceptance criteria
- [ ] Four local validators and additional full nodes synchronize and independently validate the same finalized state.
- [ ] Demonstrate safety under one Byzantine validator and recovery/liveness under documented network assumptions.
- [ ] Demonstrate peer discovery and continued operation after bootstrap outages.
- [ ] Verify resource limits and reject malformed, oversized, replayed and unauthenticated messages.
- [ ] Publish reproducible tests, benchmarks, threat model, operator documentation and known limitations.
- [ ] Complete security review before public testnet launch.

### 3.7 — Technical references
- [Rust-libp2p](https://github.com/libp2p/rust-libp2p)
- [libp2p specifications](https://github.com/libp2p/specs)
- [CometBFT](https://github.com/cometbft/cometbft)
- [NIST FIPS 203](https://csrc.nist.gov/pubs/fips/203/final)
- [NIST FIPS 204](https://csrc.nist.gov/pubs/fips/204/final)

Based on the available research summary, not the complete original Deep Research report. No claim of production readiness, full decentralization or guaranteed quantum resistance.

## Part 4 — QCY Public Testnet v0.4: Infrastructure, Deployment & Community Testing

Status: planned, not deployed. Parts 1–3 and their security gates are prerequisites.

### 4.1 — Infrastructure
| Component | Proposed count |
| --- | ---: |
| Validators | 4 |
| Public full nodes | 2 |
| Independent bootstrap services | 2 |
| Explorer | 1 |
| Faucet | 1 |
| Monitoring | 1 |
| Public RPC/API | 1 |
| CLI wallet | 1 |

- [ ] Produce reproducible builds, Docker images, CI and deployment scripts.
- [ ] Define distinct testnet genesis, chain ID and validator keys.
- [ ] Deploy four validators and two full nodes across independent failure domains; provide redundant bootstrap services.
- [ ] Publish rate-limited RPC/API, experimental CLI wallet and operator documentation.
- [ ] Implement backups, restoration, upgrades, rollback and reset procedures.

Candidate providers: Hetzner, OVHcloud, DigitalOcean and AWS; none selected. Illustrative six-server budget at EUR 7/server/month: EUR 42/month or EUR 504/year, excluding additional storage, traffic, backups, taxes and audits. Not a verified quote.

### 4.2 — Explorer and faucet
- [ ] Display block heights, hashes, transactions, addresses, validator status, signature versions, finality times and circulating test supply; never expose secrets.
- [ ] Implement free tQCY faucet; provisional 100 tQCY per request and 24-hour cooldown per address, with global issuance caps and abuse controls.
- [ ] Explicitly disclose that test tokens have no intended financial value or entitlement to mainnet tokens.

### 4.3 — Monitoring and testing
- [ ] Integrate Prometheus and Grafana, alerting and privacy-conscious logs.
- [ ] Run load, soak, partition, Byzantine fault, replay, malformed message and resource exhaustion tests.
- [ ] Test wallet recovery, node restart, synchronization, bootstrap outages and incident response.
- [ ] Prepare responsible disclosure and a funded bug bounty subject to approval.
- [ ] Publish validator documentation, community testing instructions and issue reporting.

| Metric | Provisional target |
| --- | --- |
| Finality latency | 2–5 seconds under specified normal load |
| Sustained throughput | At least 100 finalized TPS benchmark |
| Availability | 99.9% over defined measurement window |
| Validators | 4 initially |
| Public testing | At least 90 days |
| Supply invariant violations | 0 |
| Consensus safety violations | 0 |

- [ ] Define workload, hardware, network conditions, percentile latency and availability methodology; publish reproducible results.
- [ ] Complete independent security audit, remediate findings and publish final testnet report and explicit go/no-go decision.

### 4.4 — Indicative schedule
Relative to core readiness: month 1 infrastructure; months 2–3 private testnet; months 4–6 public testnet (at least 90 days); months 5–6 security review; month 7 final report. No committed launch date; extend if gates fail.

References: [Docker](https://docs.docker.com/), [Prometheus](https://prometheus.io/), [Grafana](https://grafana.com/), [libp2p](https://github.com/libp2p/rust-libp2p), [CometBFT](https://github.com/cometbft/cometbft), [GitHub Actions](https://docs.github.com/en/actions). Based on available research summary, not the original full report.

## Part 5 — QCY Privacy Engine v0.5: Post-Quantum Privacy & Selective Disclosure

Status: research and implementation proposal. Part 5 must be completed before Part 6 mainnet launch. Begin privacy architecture research during Parts 1–3, prototype during Part 4, and validate on a dedicated testnet before mainnet.

### 5.1 — Technology evaluation
- [ ] Evaluate stealth addresses, ring signatures, zero-knowledge proofs, zk-STARKs, confidential transactions, view keys and Tor/I2P network privacy.
- [ ] Assess post-quantum security assumptions of each primitive and its composition; conventional elliptic-curve ring signatures, stealth addresses and commitments are not automatically quantum resistant.
- [ ] Evaluate hash-based transparent proof systems, commitment schemes, proof sizes, verification costs and maintained audited libraries. Do not invent unreviewed cryptography.

### 5.2 — Privacy architecture and wallet
- [ ] Define threat model, privacy guarantees and limitations for sender, recipient, amount and network metadata protection.
- [ ] Evaluate shielded transaction architecture and required changes to the account-based ledger, canonical encoding and consensus rules.
- [ ] Design selective disclosure and scoped view keys for legitimate accounting, user consent and applicable legal obligations.
- [ ] Implement experimental privacy-preserving wallet, secure key storage, recovery and explicit disclosure controls.
- [ ] Evaluate network metadata leakage and optional Tor/I2P compatibility without claiming guaranteed anonymity.
- [ ] Preserve independent transaction verification, authorization, replay protection and double-spend prevention.

### 5.3 — Monetary integrity and security
- [ ] Prove conservation of value and enforce the approved supply cap even when amounts are confidential; prevent hidden inflation, invalid amounts and arithmetic overflow.
- [ ] Evaluate proof soundness, zero-knowledge properties, quantum security margins, setup assumptions and cryptographic agility.
- [ ] Assess blockchain analysis, address linkage, timing correlation, anonymity-set limitations and wallet metadata leakage.
- [ ] Run negative tests, fuzzing, property tests, interoperability tests and adversarial privacy assessments.
- [ ] Benchmark proof generation and verification, bandwidth, storage, energy and denial-of-service resistance.
- [ ] Obtain independent privacy and cryptographic audits, remediate findings and retest.

### 5.4 — Legal and ethical review
- [ ] Obtain qualified German/EU legal advice on MiCA, applicable AML rules, transfer-of-funds requirements, GDPR and restrictions relevant to anonymity-enhancing assets and regulated service providers.
- [ ] Assess the EU AML Regulation (EU 2024/1624), including Article 79 and its applicability dates, and implications for custody, exchange and listing.
- [ ] Assess data minimization, immutable ledger data, selective disclosure and user rights; selective disclosure alone does not establish compliance.
- [ ] Document legitimate privacy use cases, limitations and legal sign-off before production deployment.

### 5.5 — Release gates and sequencing
- [ ] Complete privacy design and threat model before finalizing core transaction formats.
- [ ] Prototype and test using valueless test tokens only; repeat relevant Part 4 benchmarks and security tests with privacy enabled.
- [ ] Publish privacy specifications, audit results, limitations and explicit go/no-go decision.
- [ ] Complete Part 5 implementation and mandatory security/legal gates before Part 6 mainnet launch; defer launch if gates fail.

Execution order: Genesis v0.1 → Quantum Engine v0.2 → Network Engine v0.3 → Public Testnet v0.4 → Privacy Engine v0.5 → Mainnet v1.0. Privacy research starts earlier in parallel.

References: [NIST post-quantum cryptography](https://csrc.nist.gov/projects/post-quantum-cryptography), [MiCA](https://eur-lex.europa.eu/eli/reg/2023/1114/oj), [EU AML Regulation](https://eur-lex.europa.eu/eli/reg/2024/1624/oj), [GDPR](https://eur-lex.europa.eu/eli/reg/2016/679/oj).

Privacy, post-quantum resistance, decentralization and energy efficiency are design objectives, not established guarantees. No claim of complete anonymity or legal compliance.

## Part 6 — QCY Mainnet v1.0: Production Network, Tokenomics & Decentralized Governance

Status: conditional planning proposal, not an approved launch or a completed research report. No real assets until technical, legal and governance gates are satisfied.

### 6.1 — Production infrastructure
| Component | Proposed initial target |
| --- | ---: |
| Independent validators | 16 |
| Public full nodes | 10 |
| Bootstrap nodes | 4 |
| Explorers | 2 |
| Public RPC endpoints | 3 |
| Monitoring systems | 2 |
| Wallets | CLI, desktop, mobile |

- [ ] Finalize capacity and operator diversity using testnet evidence; avoid correlated hosting and control.
- [ ] Validate BFT quorum and membership rules; 16 equal-weight validators can tolerate five Byzantine validators under appropriate protocol assumptions.
- [ ] Publish audited wallets, explorers, RPC and reproducible signed releases.

### 6.2 — Proposed tokenomics
| Allocation | Share | QCY |
| --- | ---: | ---: |
| Public distribution | 75% | 750,000,000 |
| Network reserve | 10% | 100,000,000 |
| Research and development | 10% | 100,000,000 |
| Contributors | 5% | 50,000,000 |
| Total proposed cap | 100% | 1,000,000,000 |

- [ ] Approve or revise the proposed cap and allocation after economic and legal review; reconcile base units and decimals with ledger arithmetic.
- [ ] Specify distribution eligibility, vesting, lockups, treasury controls, fees, validator incentives and sustainable security budget.
- [ ] Verify genesis allocations and supply invariants; publish allocation methodology and conflicts of interest.
- [ ] No guaranteed returns, price promises, token sale or automatic testnet conversion authorized by this roadmap.

### 6.3 — Governance
- [ ] Establish transparent QCY Improvement Proposals (QIP), public discussion, voting rules, quorum and conflict-of-interest policies.
- [ ] Define validator admission/removal, voting weights and decentralization milestones.
- [ ] Establish audited treasury controls, public reporting and separation of duties.
- [ ] Define protocol upgrades, cryptographic migration and downgrade protection.
- [ ] Define narrowly scoped emergency powers, time limits, accountability and incident recovery; test procedures.

### 6.4 — Germany and EU legal readiness
- [ ] Obtain qualified legal advice on QCY classification under MiCA (Regulation EU 2023/1114), including possible alternative financial-instrument regimes.
- [ ] Assess legal entity, public offering, admission to trading, applicable whitepaper notification/publication, marketing and consumer protection obligations and exemptions.
- [ ] Assess BaFin authorization requirements for issuer and any crypto-asset services, including custody or exchange; do not assume decentralization creates an exemption.
- [ ] Assess German KMAG, AML/KYC and transfer-of-funds rules, GDPR, tax, accounting and DORA where applicable.
- [ ] Obtain required approvals or notifications before regulated activities; document legal sign-off.

References: [MiCA regulation](https://eur-lex.europa.eu/eli/reg/2023/1114/oj), [BaFin cryptoasset services](https://bafin.de/EN/unternehmen-maerkte/erlaubnis-registrierung/geschaefte-krypto/kryptowerte-dienstleistungen/kryptowerte-dienstleistungen_node_en.html).

### 6.5 — Security and launch gates
- [ ] Complete Part 5 Privacy Engine v0.5 implementation, testnet validation, independent audits and legal review before mainnet.
- [ ] Complete public testnet and publish final report.
- [ ] Obtain independent post-quantum cryptography, ledger, consensus, wallet and network audits; remediate critical/high findings and retest.
- [ ] Perform formal consensus analysis, adversarial testing, supply invariant checks and reproducible build verification.
- [ ] Establish vulnerability disclosure, bug bounty, continuous monitoring and incident response.
- [ ] Finalize tokenomics, governance, legal review and independent validator network.
- [ ] Prepare mainnet genesis and transparent public genesis ceremony with verified allocations, keys and distinct chain ID.
- [ ] Rehearse launch, backup, recovery and emergency procedures; publish operator and user documentation.
- [ ] Record explicit go/no-go decision with evidence and responsible sign-off; defer if any mandatory gate fails.
- [ ] Launch QCY Mainnet v1.0 only after approval; maintain security monitoring, upgrades and periodic independent reviews.

All numerical targets, allocations and architecture choices remain provisional. No guarantee of quantum resistance, decentralization, regulatory compliance or production readiness.

## Roadmap maintenance

The detailed phase checklists above supersede the original short Genesis, Testnet and Mainnet checklist. Track implementation evidence in commits, CI results, test reports and independent audits. Changes to scope, numerical targets and launch gates require documented review. No real funds until independently reviewed.
