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
