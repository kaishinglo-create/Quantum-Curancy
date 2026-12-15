<div align="center">

![Quantum Currency — experimental protocol research](docs/assets/qcy-banner.svg)

# QUANTUM CURRENCY · QCY

### Digital money for the post-quantum era

**Post-Quantum · Decentralized · Private by Design · Energy-Efficient**

[Roadmap 1.0](ROADMAP.md) · [Whitepaper](WHITEPAPER.md) · [Security](SECURITY.md) · [Tokenomics](TOKENOMICS.md) · [Technical audit](AUDIT-2026-12-15.md) · [CI results](https://github.com/kaishinglo-create/Quantum-Curancy/actions)

![Status](https://img.shields.io/badge/status-experimental%20research-orange)
![Language](https://img.shields.io/badge/language-Rust-000000)
![Cryptography](https://img.shields.io/badge/signatures-ML--DSA--65-blue)
![Mainnet](https://img.shields.io/badge/mainnet-not%20launched-lightgrey)

</div>

> **Research software — not a financial product.** QCY is an experimental digital currency protocol. There is no live mainnet, authorized token sale, guaranteed anonymity, proven quantum resistance or investment promise. Do not use this software with real assets.

## Brand assets

<p align="center">
  <img src="docs/assets/qcy-logo.svg" alt="QCY geometric logo" width="112" />
  &nbsp;&nbsp;&nbsp;
  <img src="docs/assets/qcy-coin.svg" alt="QCY conceptual coin icon, not an issued token" width="112" />
</p>

[Brand guidelines](docs/BRAND.md) · [Logo SVG](docs/assets/qcy-logo.svg) · [Concept coin SVG](docs/assets/qcy-coin.svg) · [Social banner SVG](docs/assets/qcy-social.svg)

These are visual research assets, not an issued cryptocurrency or a financial product.

## Explore QCY

| Discover | Build | Verify |
| --- | --- | --- |
| [Vision](#1-vision) | [System architecture](#3-system-architecture) | [Verified baseline](#10-verified-development-baseline) |
| [Privacy research](#7-privacy-vision) | [Developer quick start](#11-developer-quick-start) | [CI runs](https://github.com/kaishinglo-create/Quantum-Curancy/actions) |
| [Whitepaper](WHITEPAPER.md) | [Roadmap 1.0](ROADMAP.md) | [Technical audit](AUDIT-2026-12-15.md) |

**Current development focus:** isolate the legacy unsigned APIs, add CLI transaction signing and trusted rollback checkpoints, then begin the P2P network prototype. These milestones are not yet completed. All work remains restricted to experimental, valueless local development.

## 1. Vision

Quantum Currency (QCY) explores how digital money could evolve when quantum computing challenges today's public-key cryptography. The ambition is to design an independently verifiable monetary network that can adapt its cryptography over time, preserve monetary integrity, protect legitimate financial privacy and avoid energy-intensive proof-of-work mining.

QCY is not a currency running on a quantum computer. It is a conventional software system designed to investigate cryptographic primitives intended to withstand attacks by both classical and quantum computers.

The long-term vision is a public, interoperable protocol in which users can control their own keys, independently verify transactions and participate without relying on a single central operator. Achieving that vision requires substantially more than integrating a post-quantum signature library: consensus, networking, key management, privacy, economic incentives and governance must work together and withstand independent scrutiny.

## 2. Four design pillars

```mermaid
flowchart TD
    Q["QCY — Digital monetary network"]
    Q --> A["Post-quantum cryptography"]
    Q --> B["Decentralized validation"]
    Q --> C["Financial privacy"]
    Q --> D["Energy efficiency"]
    A --> E["Cryptographic agility"]
    B --> F["Independent verification"]
    C --> G["Selective disclosure"]
    D --> H["Consensus without mining"]
    E --> I["Long-term trust and resilience"]
    F --> I
    G --> I
    H --> I
    classDef core fill:#163b65,color:#fff,stroke:#5488b9
    class Q,I core
```

| Pillar | Objective | Challenge |
| --- | --- | --- |
| Post-quantum security | Authenticate transactions using standardized post-quantum signatures | Audit the implementation, parameters, migration and side-channel resistance |
| Decentralization | Independent nodes, transparent rules and fault-tolerant finality | Consensus safety, validator diversity and Sybil resistance |
| Privacy | Reduce unnecessary exposure of identities and financial activity | Prove monetary integrity without exposing confidential amounts |
| Efficiency | Avoid energy-intensive proof-of-work mining | Measure actual energy, throughput and resource costs |

## 3. System architecture

```mermaid
flowchart TB
    subgraph U["User layer"]
        W["Encrypted CLI wallet — prototype"]
        APP["Desktop / mobile wallet — planned"]
    end
    subgraph C["Core protocol"]
        TX["Canonical transaction QCYTX001"]
        SIG["ML-DSA-65 authentication"]
        L["Deterministic ledger"]
        B["SignedChain"]
        DB["Persistent signed snapshots"]
    end
    subgraph N["Network layer — planned"]
        P["Peer-to-peer transport"]
        M["Bounded mempool and gossip"]
        V["BFT validator consensus"]
        S["Synchronization and checkpoints"]
    end
    subgraph F["Future services — planned"]
        PR["Privacy Engine"]
        EX["Explorer / RPC / faucet"]
        GOV["Governance and upgrades"]
    end
    W --> TX
    APP -.-> TX
    TX --> SIG --> L --> B --> DB
    P -.-> M -.-> SIG
    V -.-> B
    S -.-> DB
    PR -.-> TX
    B -.-> EX
    GOV -.-> V
    classDef future fill:#eee,color:#333,stroke:#999,stroke-dasharray:5 4
    class APP,P,M,V,S,PR,EX,GOV future
```

Solid connections describe implemented prototype components; dashed connections describe planned integrations. This is not a deployed distributed network.

## 4. Transaction lifecycle

```mermaid
sequenceDiagram
    participant W as QCY Wallet
    participant A as Authentication
    participant L as Ledger
    participant B as SignedChain
    participant D as Local snapshot
    W->>A: Canonical payload + public key + signature
    A->>A: Verify sender binding and ML-DSA-65 signature
    A->>L: Authenticated transaction
    L->>L: Check nonce, amount and balance
    L->>B: Validated state transition
    B->>B: Commit signed payloads and parent hash
    B->>D: Persist validated snapshot
    D-->>W: Conceptual success acknowledgement
```

The current library supports signed local ledger transitions and persistent signed history. The sequence illustrates the intended application flow, not an already implemented end-to-end CLI or remote API. The old unsigned experimental block API still exists and must be isolated before network exposure.

### Cryptographic design

| Component | Current prototype / candidate |
| --- | --- |
| Signature algorithm | ML-DSA-65 (NIST FIPS 204) |
| Public key | 1,952 bytes |
| Signature | 3,309 bytes |
| Canonical transaction | 120 bytes |
| Signed transaction envelope | 5,381 bytes |
| Account identifier | 32-byte domain-separated SHA3-256 hash |
| Alternative signatures | SLH-DSA — research candidate |
| Key establishment | ML-KEM — planned evaluation |
| Cryptographic migration | Versioning and downgrade protection — planned |

The security of the whole system is not established by the choice of algorithm alone. Hash security margins, library audit status, protocol composition and network authentication require further analysis.

## 5. Wallet and recovery

```mermaid
flowchart LR
    P["User passphrase"] --> K["Argon2id"]
    S["Random 16-byte salt"] --> K
    K --> E["XChaCha20-Poly1305"]
    N["Random 24-byte nonce"] --> E
    M["ML-DSA seed"] --> E
    E --> F["Encrypted QCYWLT01 backup"]
    F --> R["Authenticated recovery"]
    R --> W["Original QCY keypair"]
```

The prototype stores encrypted seed backups rather than plaintext secret keys. Argon2id currently uses 64 MiB of memory, three iterations and one lane. These parameters are provisional and require device-specific benchmarking.

The Unix CLI supports create, address, verify, backup, restore and password rotation. Password rotation produces a new encrypted file without deleting the original. Previous backups remain decryptable using their original passwords. This is not key revocation.

## 6. Decentralized network vision

```mermaid
flowchart LR
    A["Validator A"] --- B["Validator B"]
    A --- C["Validator C"]
    A --- D["Validator D"]
    B --- C
    B --- D
    C --- D
    U["Wallets / full nodes"] -.-> A
    U -.-> C
    B -.-> E["Explorer / RPC"]
    D -.-> E
```

**Planned topology, not a live network.** QCY will evaluate Rust-libp2p, Tokio, Kademlia discovery, GossipSub and established Byzantine fault-tolerant consensus designs. A four-validator development network is the initial target; tolerance of one Byzantine validator is conditional on the chosen protocol and its assumptions. Standard libp2p authentication does not automatically provide post-quantum transport security.

Independent operators, bounded resource consumption, authenticated checkpoints, peer diversity and transparent validator membership are prerequisites for credible decentralization.

## 7. Privacy vision

The planned Privacy Engine investigates shielding sender, recipient and amount information while preserving transaction authorization, double-spend prevention and verifiable supply conservation.

Research candidates include transparent zero-knowledge proofs (including zk-STARKs), commitments, stealth addresses, ring signatures, selective-disclosure/view keys and optional network metadata protections. Each primitive and its composition must be assessed for post-quantum security. Conventional elliptic-curve privacy techniques are not automatically quantum resistant.

Privacy must support legitimate user confidentiality, minimize unnecessary data exposure and document limitations. QCY does not promise absolute anonymity. Legal review and independent privacy audits are mandatory before mainnet.

## 8. Proposed monetary model

The current planning cap is one billion QCY. The following allocation is an unapproved research proposal, not a sale or a distribution commitment.

```mermaid
pie showData
    title Proposed allocation (not approved)
    "Public distribution" : 75
    "Network reserve" : 10
    "Research and development" : 10
    "Contributors" : 5
```

| Allocation | Share | Proposed QCY |
| --- | ---: | ---: |
| Public distribution | 75% | 750,000,000 |
| Network reserve | 10% | 100,000,000 |
| Research and development | 10% | 100,000,000 |
| Contributors | 5% | 50,000,000 |
| Total | 100% | 1,000,000,000 |

Fees, base units, validator incentives, vesting, governance and legal classification remain open. Test tokens will have no intended financial value or entitlement to mainnet tokens.

## 9. Development roadmap 1.0

```mermaid
flowchart TD
    A["01 · Genesis Engine v0.1<br/>Core prototype tested"]
    B["02 · Quantum Engine v0.2<br/>Signatures, persistence, wallet; hardening open"]
    C["03 · Network Engine v0.3<br/>Planned P2P and consensus"]
    D["04 · Public Testnet v0.4<br/>Planned valueless test tokens"]
    E["05 · Privacy Engine v0.5<br/>Research starts earlier"]
    F["06 · Mainnet v1.0<br/>Conditional release"]
    A --> B --> C --> D --> E --> F
    classDef active fill:#163b65,color:#fff,stroke:#5488b9
    class A,B active
```

| Phase | Deliverable | Status |
| --- | --- | --- |
| v0.1 | Ledger, genesis, local blocks and canonical encoding | Prototype tested; hardening open |
| v0.2 | ML-DSA, signed history, encrypted wallet and CLI | Prototype tested; hardening open |
| v0.3 | P2P discovery, synchronization, consensus | Planned |
| v0.4 | Public test network, faucet, explorer, monitoring | Planned |
| v0.5 | Privacy and selective disclosure | Research planned |
| v1.0 | Audited mainnet and governance | Conditional; no launch date |

See [ROADMAP.md](ROADMAP.md) for detailed acceptance criteria and dependencies. Privacy research should run in parallel before final protocol formats are frozen.

## 10. Verified development baseline

As of 15 December 2026, the latest verified baseline is commit `f7d559d`, [CI run 22](https://github.com/kaishinglo-create/Quantum-Curancy/actions/runs/49620070852).

| Quality gate | Result |
| --- | --- |
| Exact commit checkout | PASS |
| Rust compilation | PASS |
| Core tests | 16/16 |
| CLI filesystem test | 1/1 |
| Strict Clippy | PASS |
| Independent security audit | Not completed |
| Production release | NO-GO |

These tests cover selected functionality, not comprehensive security or production readiness. Subsequent commits require their own verification.

## 11. Developer quick start

Requirements: current stable Rust/Cargo and Git supporting the repository object format. Wallet CLI currently targets Unix (Linux/macOS); the CI evidence is from Linux.

```bash
git clone https://github.com/kaishinglo-create/Quantum-Curancy.git
cd Quantum-Curancy
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo build --bin qcy
```

Use a private directory and test-only passphrases:

```bash
mkdir -m 700 qcy-dev-wallets
cargo run --bin qcy -- wallet create qcy-dev-wallets/test.wallet
cargo run --bin qcy -- wallet address qcy-dev-wallets/test.wallet
cargo run --bin qcy -- wallet verify qcy-dev-wallets/test.wallet
cargo run --bin qcy -- wallet backup qcy-dev-wallets/test.wallet qcy-dev-wallets/backup.wallet
cargo run --bin qcy -- wallet restore qcy-dev-wallets/backup.wallet qcy-dev-wallets/restored.wallet
cargo run --bin qcy -- wallet passwd qcy-dev-wallets/test.wallet qcy-dev-wallets/rotated.wallet
```

Never commit wallet files or passphrases. Keep encrypted backups outside the repository. CLI transaction signing and network submission are not implemented yet.

## 12. Repository map

```text
Quantum-Curancy/
├── src/
│   ├── lib.rs                # Ledger and account invariants
│   ├── block.rs              # Legacy unsigned local prototype / transaction encoding
│   ├── quantum.rs            # ML-DSA, signed chain, persistence and encrypted wallet
│   └── bin/qcy.rs            # Unix wallet CLI
├── .github/workflows/ci.yml  # Rust tests and strict Clippy
├── Cargo.toml
├── README.md
├── WHITEPAPER.md
├── ROADMAP.md
├── TOKENOMICS.md
├── SECURITY.md
└── AUDIT-2026-12-15.md
```

## 13. Security, governance and release gates

Outstanding priorities include legacy API isolation, trusted external rollback checkpoints, transactional storage, writer locking, filesystem race hardening, reproducible builds, NIST test vectors, fuzzing, independent cryptographic review and decentralized consensus validation.

The long-term governance model should include public QCY Improvement Proposals, transparent treasury controls, validator admission rules, protocol upgrade procedures and accountable emergency powers. No governance or token distribution model has been finalized.

Before a mainnet launch, QCY requires documented testnet evidence, independent security audits, privacy verification, economic review, qualified German/EU legal advice (including MiCA and applicable AML/GDPR requirements), and an explicit go/no-go decision. No real assets before these gates are satisfied.

## 14. Participate and research

Contributions are welcome in Rust engineering, cryptography, distributed systems, testing, documentation, privacy research and energy-efficiency benchmarking. Discuss protocol changes transparently and report security issues according to [SECURITY.md](SECURITY.md). Do not publish private keys, sensitive vulnerability details or personal financial information.

Technical references: [NIST FIPS 204](https://csrc.nist.gov/pubs/fips/204/final), [FIPS 203](https://csrc.nist.gov/pubs/fips/203/final), [FIPS 205](https://csrc.nist.gov/pubs/fips/205/final), [RustCrypto ML-DSA](https://docs.rs/ml-dsa/), [libp2p](https://libp2p.io/), [CometBFT](https://github.com/cometbft/cometbft).

<div align="center">

**QUANTUM CURRENCY — Building for a future beyond classical cryptography.**

Experimental research · Evidence before claims · Security before launch

</div>
