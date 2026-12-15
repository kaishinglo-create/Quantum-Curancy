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

Expected (not a recorded runtime result): peers connect, exchange Identify information and report ping round trips. Ctrl-C stops the process. Peer IDs are ephemeral.

Default binding and dialing are IPv4 loopback only. Explicit --lan allows private IPv4 addresses and enables mDNS discovery; discovered addresses are printed, not automatically dialed. A LAN participant can spoof discovery or claim the QCY Identify string, so neither is validator authorization. Manual bootstrap addresses with expected peer IDs are recommended. Do not expose this prototype outside trusted test environments.

## Tests

```sh
cargo test --all-targets --features p2p
cargo clippy --all-targets --features p2p -- -D warnings
```

The two-node test uses OS-assigned loopback ports and a bounded timeout to check mutual Identify and successful Ping. Address policy tests reject public endpoints, wildcard addresses and invalid transports. Actual multicast discovery is not covered by the deterministic loopback test.

## Security scope

TCP + Noise + Yamux and ephemeral Ed25519 peer identity are classical transport primitives, not post-quantum channel authentication. ML-DSA-65 transaction signing and local mempool admission are separate; no remote transaction or block submission is wired up. Connection limits, persistent identity, genesis binding, Kademlia, GossipSub, synchronization, external checkpoints, DoS controls and BFT finality are future work. Public deployment remains NO-GO. CI evidence for this integration is pending.
