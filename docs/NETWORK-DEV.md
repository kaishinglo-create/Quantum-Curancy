# QCY Network Engine v0.3 — local development

Experimental transport only. No consensus, transaction relay, public testnet or real assets.

## Start two nodes

Terminal A:

```sh
cargo run --features p2p --bin qcy-node -- --listen /ip4/127.0.0.1/tcp/41001
```

Copy the complete Listening multiaddress including the /p2p/ peer ID from A.
Terminal B:

```sh
cargo run --features p2p --bin qcy-node -- --peer MULTIADDR_FROM_A
```

Expected (not a recorded runtime result): peers connect, exchange Identify information and report ping round trips. Ctrl-C stops the process. Peer IDs are ephemeral by default. A persistent transport identity is optional (see below).

Default binding and dialing are IPv4 loopback only. Explicit --lan allows private IPv4 addresses and enables mDNS discovery; discovered addresses are printed, not automatically dialed. A LAN participant can spoof discovery or claim the QCY Identify string, so neither is validator authorization. Manual bootstrap addresses with expected peer IDs are recommended. Do not expose this prototype outside trusted test environments.

## Tests

```sh
cargo test --all-targets --features p2p
cargo clippy --all-targets --features p2p -- -D warnings
```

The two-node test uses OS-assigned loopback ports and a bounded timeout to check mutual Identify and successful Ping. Address policy tests reject public endpoints, wildcard addresses and invalid transports. Actual multicast discovery is not covered by the deterministic loopback test.

## Security scope

TCP + Noise + Yamux and ephemeral Ed25519 peer identity are classical transport primitives, not post-quantum channel authentication. ML-DSA-65 transaction signing and local mempool admission are separate; no remote transaction or block submission is wired up. Persistent identity, Kademlia and development-topic GossipSub tested locally. Connection limits, genesis binding, authenticated transaction relay, synchronization, external checkpoints, DoS controls and BFT finality remain future work. Public deployment remains NO-GO. CI 49628662785 passed: 24/24 P2P tests, 20/20 default and legacy tests each, all Clippy checks passed with a scoped macro compatibility allowance.

## Persistent identity and research messaging

```sh
mkdir -m 700 qcy-node-a
cargo run --features p2p --bin qcy-node -- --identity qcy-node-a/node.key --listen /ip4/127.0.0.1/tcp/41001
```

The Unix-only identity file uses private permissions (0600), bounded reads, protobuf key encoding and no-overwrite publication. It is an **unencrypted classical transport key**, not an ML-DSA wallet key. Store it in a trusted, single-operator private directory, never in Git, and do not share it. A corrupt file is rejected rather than regenerated. Filesystem race hardening and encryption at rest remain open.

Kademlia uses a QCY-specific protocol, in-memory routing, manual insertion of filtered Identify listen addresses and disabled periodic bootstrap. The local integration test performs an actual closest-peer lookup. This is not permissioned discovery or validator authorization. GossipSub uses strict signed-message validation, a fixed research greeting topic, bounded RPC size and application validation before forwarding; it does not relay transactions or blocks. The CLI filters explicit IPv4 addresses, but discovered DHT addresses are not a complete outbound firewall. Use an isolated local test network with OS-level egress restrictions; never connect to untrusted or public peers. 

New CI cases: persistent identity roundtrip and corruption rejection, two-node DHT lookup and signed greeting delivery, plus existing Identify/Ping and address policy tests. Implementation committed; latest CI results must be checked before claiming acceptance.

## Local transaction propagation (work package 01)

Opt-in with `--genesis FILE`; `--submit FILE` optionally queues one offline-signed transaction. Both nodes must use the exact same trusted genesis file. Default nodes without this flag remain greeting-only. Relay mode rejects `--lan` and requires explicit expected Peer IDs on bootstrap addresses. This is a trusted loopback research setup, not an outbound firewall; isolate the host from untrusted peers.

Genesis binary format: ASCII `QCYGEN01` (8 bytes), 32-byte chain ID, then up to 4096 records of 32-byte account address + 8-byte big-endian unsigned balance. Records must be strictly sorted by address, unique, positive and within the ledger supply cap. No untrusted peer supplies genesis. Example with an address from your local experimental wallet:

```sh
python3 -c 'import sys; from pathlib import Path; a=bytes.fromhex(sys.argv[1]); assert len(a)==32; Path("genesis.bin").write_bytes(b"QCYGEN01"+bytes([9])*32+a+(100).to_bytes(8,"big"))' WALLET_ADDRESS_HEX
cargo run --features p2p --bin qcy-node -- --genesis genesis.bin --listen /ip4/127.0.0.1/tcp/41001
```

Use the existing offline wallet CLI to sign a transaction for chain ID `09` repeated 32 times and an allocated sender. Start another node with `--genesis genesis.bin --submit SIGNED_TX_FILE --peer FULL_LOOPBACK_MULTIADDR_WITH_PEER_ID`. No automatic block creation, real assets or payment. A successful publish means the transport accepted the message locally, not delivery or finality.

The gossip topic is bound to the signed genesis hash; exact 5381-byte payloads are decoded and ML-DSA-65 verified against the trusted chain ID. Mempool validates nonce and balance, permits at most 256 pending transactions and one per sender. Invalid envelopes are rejected; duplicate and state-dependent admissions are ignored without peer penalty. Incoming messages are only forwarded after successful application validation. Transport frame cap is 16 KiB. No chain advancement in the node runtime yet: pending entries are volatile, and restart at genesis does not preserve replay history. The core test demonstrates committed-nonce rejection after advancing the ledger and recreating the pool. Persistent replay protection across node restarts needs verified state synchronization and checkpoint storage.

Tests added: cross-chain/tampered/unsigned/duplicate/stale/committed replay and malformed genesis, CLI option constraints, actual three-node A → B → C signed gossip forwarding. CI results pending for the relay change. Public testnet remains NO-GO.
