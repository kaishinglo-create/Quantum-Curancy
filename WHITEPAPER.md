# Quantum Currency (QCY)
## Whitepaper v0.1 — research draft

QCY proposes a classical distributed ledger with post-quantum authentication and cryptographic agility. It is not physical quantum money.

## Ledger
Deterministic transaction validation, canonical encoding, chain identifiers, nonces, checked integer balances and explicit supply invariants.

## Cryptography
Evaluate ML-DSA (NIST FIPS 204) and SLH-DSA (FIPS 205) using reviewed libraries. Version algorithms and keys; prevent downgrade and replay attacks. Specify migration before activation.

## Consensus
Evaluate Byzantine fault tolerant proof-of-stake, validator admission, finality, network partitions and long-range attacks. No performance or security guarantees are established.

## Monetary policy
A proposed cap of one billion QCY is subject to research and community review. No tokens have been issued.

## Development
Rust prototype, local ledger, adversarial tests, testnet, independent audits and legal review before any mainnet. No real funds.

## References
https://csrc.nist.gov/pubs/fips/204/final
https://csrc.nist.gov/pubs/fips/205/final
