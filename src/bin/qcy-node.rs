//! Local development transport. No consensus, transaction relay or PQ transport claim.
use futures::StreamExt;
use libp2p::{gossipsub, kad, identify, identity, mdns, multiaddr::Protocol, noise, ping, swarm::{behaviour::toggle::Toggle, NetworkBehaviour, SwarmEvent}, tcp, yamux, Multiaddr, Swarm, SwarmBuilder};
use std::{error::Error, io, path::{Path, PathBuf}, time::Duration};

const PROTOCOL: &str = "/qcy/dev/0.3";
const TOPIC: &str = "qcy/dev/0.3/hello";
const HELLO: &[u8] = b"QCY-DEV-HELLO-V1";
type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

// Scope the known libp2p 0.56 derive-generated unreachable-code diagnostic
// to the behaviour declaration and generated implementations, not the node runtime.
#[allow(unreachable_code)]
mod behaviour {
use super::*;
#[derive(NetworkBehaviour)]
#[behaviour(to_swarm = "NodeEvent")]
pub(super) struct Behaviour {
    pub(super) identify: identify::Behaviour,
    pub(super) ping: ping::Behaviour,
    pub(super) mdns: Toggle<mdns::tokio::Behaviour>,
    pub(super) kad: kad::Behaviour<kad::store::MemoryStore>,
    pub(super) gossip: gossipsub::Behaviour,
}
#[derive(Debug)]
pub(super) enum NodeEvent {
    Identify(Box<identify::Event>),
    Ping(ping::Event),
    Discovery(mdns::Event),
    Kad(Box<kad::Event>),
    Gossip(Box<gossipsub::Event>),
}
impl From<identify::Event> for NodeEvent {
    fn from(e: identify::Event) -> Self { Self::Identify(Box::new(e)) }
}
impl From<ping::Event> for NodeEvent {
    fn from(e: ping::Event) -> Self { Self::Ping(e) }
}
impl From<mdns::Event> for NodeEvent {
    fn from(e: mdns::Event) -> Self { Self::Discovery(e) }
}

impl From<kad::Event> for NodeEvent {
    fn from(e: kad::Event) -> Self { Self::Kad(Box::new(e)) }
}
impl From<gossipsub::Event> for NodeEvent {
    fn from(e: gossipsub::Event) -> Self { Self::Gossip(Box::new(e)) }
}

}
use behaviour::{Behaviour, NodeEvent};

fn build(lan: bool, key: identity::Keypair) -> Result<Swarm<Behaviour>> {
    let peer = key.public().to_peer_id();
    let mut config = kad::Config::new(libp2p::StreamProtocol::new("/qcy/dev/kad/0.3"));
    config.set_query_timeout(Duration::from_secs(10))
        .set_periodic_bootstrap_interval(None)
        .set_kbucket_inserts(kad::BucketInserts::Manual);
    let mut dht = kad::Behaviour::with_config(peer, kad::store::MemoryStore::new(peer), config);
    dht.set_mode(Some(kad::Mode::Server));
    let config = gossipsub::ConfigBuilder::default()
        .validation_mode(gossipsub::ValidationMode::Strict)
        .max_transmit_size(4096)
        .heartbeat_interval(Duration::from_millis(500))
        .validate_messages()
        .build().map_err(|e| invalid(&e.to_string()))?;
    let mut gossip = gossipsub::Behaviour::new(gossipsub::MessageAuthenticity::Signed(key.clone()), config)
        .map_err(invalid)?;
    gossip.subscribe(&gossipsub::IdentTopic::new(TOPIC))?;
    let discovery = if lan {
        Some(mdns::tokio::Behaviour::new(mdns::Config::default(), key.public().to_peer_id())?)
    } else { None };
    let behaviour = Behaviour {
        identify: identify::Behaviour::new(identify::Config::new(PROTOCOL.into(), key.public())),
        ping: ping::Behaviour::new(ping::Config::new().with_interval(Duration::from_secs(2)).with_timeout(Duration::from_secs(5))),
        mdns: Toggle::from(discovery),
        kad: dht,
        gossip,
    };
    Ok(SwarmBuilder::with_existing_identity(key)
        .with_tokio()
        .with_tcp(tcp::Config::default(), noise::Config::new, yamux::Config::default)?
        .with_behaviour(|_| behaviour)?
        .with_swarm_config(|c| c.with_idle_connection_timeout(Duration::from_secs(30)))
        .build())
}

/// Restrict this prototype to explicit IPv4 loopback or opt-in RFC1918 addresses.
/// No DNS, relays, public IPs, wildcards or unspecified addresses.
fn allowed(addr: &Multiaddr, lan: bool, dial: bool) -> bool {
    let mut parts = addr.iter();
    let Some(Protocol::Ip4(ip)) = parts.next() else { return false; };
    if !(ip.is_loopback() || lan && ip.is_private()) { return false; }
    let Some(Protocol::Tcp(port)) = parts.next() else { return false; };
    if dial && port == 0 { return false; }
    match parts.next() {
        None => true,
        Some(Protocol::P2p(_)) if dial => parts.next().is_none(),
        _ => false,
    }
}

fn invalid(msg: &str) -> io::Error { io::Error::new(io::ErrorKind::InvalidInput,msg) }
/// Private, single-operator Unix directory only. This is a node key, not a wallet key.
/// No encryption at rest; do not put it in a repository or shared directory.
#[cfg(unix)]
fn load_identity(path: &Path) -> Result<identity::Keypair> {
    use std::{fs::{self, File, OpenOptions}, io::{Read, Write}, os::unix::fs::{OpenOptionsExt, PermissionsExt}};
    use zeroize::Zeroizing;
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let dir = fs::symlink_metadata(parent)?;
    if !dir.is_dir() || dir.permissions().mode() & 0o077 != 0 { return Err(invalid("Use a private 0700 node directory").into()); }
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if !meta.is_file() || meta.permissions().mode() & 0o077 != 0 { return Err(invalid("Expected private regular node identity").into()); }
            let mut data = Zeroizing::new(Vec::new());
            File::open(path)?.take(1025).read_to_end(&mut data)?;
            if data.len() > 1024 { return Err(invalid("Node identity too large").into()); }
            Ok(identity::Keypair::from_protobuf_encoding(&data)?)
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            let key = identity::Keypair::generate_ed25519();
            let bytes = Zeroizing::new(key.to_protobuf_encoding()?);
            let mut random = [0u8;16];
            getrandom::fill(&mut random).map_err(|_| invalid("Random source failed"))?;
            let temp = parent.join(format!(".qcy-node-{:032x}.tmp",u128::from_be_bytes(random)));
            let mut file = OpenOptions::new().create_new(true).write(true).mode(0o600).open(&temp)?;
            let result = (|| -> io::Result<()> {
                file.write_all(&bytes)?;
                file.sync_all()?;
                drop(file);
                fs::hard_link(&temp,path)?;
                File::open(parent)?.sync_all()
            })();
            let cleanup = fs::remove_file(&temp);
            result?;
            cleanup?;
            Ok(key)
        }
        Err(e) => Err(e.into()),
    }
}
#[cfg(not(unix))]
fn load_identity(_: &Path) -> Result<identity::Keypair> {
    Err(invalid("Persistent node identities currently require Unix").into())
}

struct Options { listen: Multiaddr, peers: Vec<Multiaddr>, lan: bool, identity: Option<PathBuf> }
fn options(args: impl IntoIterator<Item = String>) -> Result<Options> {
    let mut listen = "/ip4/127.0.0.1/tcp/0".parse()?;
    let mut peers = Vec::new();
    let mut lan = false;
    let mut identity = None;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--listen" => listen = args.next().ok_or_else(|| invalid("Missing listen address"))?.parse()?,
            "--peer" => {
                if peers.len() >= 8 { return Err(invalid("At most eight bootstrap peers").into()); }
                peers.push(args.next().ok_or_else(|| invalid("Missing peer address"))?.parse()?);
            }
            "--lan" => lan = true,
            "--identity" => identity = Some(PathBuf::from(args.next().ok_or_else(|| invalid("Missing identity file"))?)),
            _ => return Err(invalid("Usage: qcy-node [--listen MULTIADDR] [--peer MULTIADDR] [--lan] [--identity FILE]").into()),
        }
    }
    if !allowed(&listen,lan,false) || peers.iter().any(|a| !allowed(a,lan,true)) {
        return Err(invalid("Only loopback or explicit --lan private IPv4 TCP addresses are permitted").into());
    }
    Ok(Options { listen, peers, lan, identity })
}

async fn run(o: Options) -> Result<()> {
    let key = match &o.identity { Some(path) => load_identity(path)?, None => identity::Keypair::generate_ed25519() };
    let mut swarm = build(o.lan, key)?;
    println!("QCY experimental transport; no real assets. Peer ID: {}",swarm.local_peer_id());
    swarm.listen_on(o.listen)?;
    for peer in o.peers { swarm.dial(peer)?; }
    let stop = tokio::signal::ctrl_c();
    tokio::pin!(stop);
    loop {
        tokio::select! {
            result = &mut stop => { result?; return Ok(()); }
            event = swarm.select_next_some() => match event {
                SwarmEvent::NewListenAddr { address, .. } => println!("Listening: {}/p2p/{}",address,swarm.local_peer_id()),
                SwarmEvent::ConnectionEstablished { peer_id, .. } => println!("Connected: {peer_id}"),
                SwarmEvent::ConnectionClosed { peer_id, .. } => println!("Disconnected: {peer_id}"),
                SwarmEvent::OutgoingConnectionError { error, .. } => eprintln!("Dial error: {error}"),
                SwarmEvent::ListenerError { error, .. } => return Err(error.into()),
                SwarmEvent::Behaviour(NodeEvent::Identify(e)) => {
                    if let identify::Event::Received { peer_id, info, .. } = *e {
                        if info.protocol_version == PROTOCOL {
                            println!("QCY peer identified: {peer_id}");
                            for addr in info.listen_addrs.into_iter().filter(|a| allowed(a,o.lan,true)).take(8) {
                                swarm.behaviour_mut().kad.add_address(&peer_id,addr);
                            }
                        } else {
                            let _ = swarm.disconnect_peer_id(peer_id);
                        }
                    }
                }
                SwarmEvent::Behaviour(NodeEvent::Ping(e)) => {
                    if let Ok(rtt) = e.result { println!("Ping {}: {} ms",e.peer,rtt.as_millis()); }
                }
                SwarmEvent::Behaviour(NodeEvent::Kad(e)) => {
                    if let kad::Event::RoutingUpdated { peer, .. } = *e { println!("DHT route: {peer}"); }
                }
                SwarmEvent::Behaviour(NodeEvent::Gossip(e)) => match *e {
                    gossipsub::Event::Subscribed { peer_id, topic } if topic == gossipsub::IdentTopic::new(TOPIC).hash() => {
                        println!("Research topic subscriber: {peer_id}");
                        let _ = swarm.behaviour_mut().gossip.publish(gossipsub::IdentTopic::new(TOPIC),HELLO);
                    }
                    gossipsub::Event::Message { propagation_source, message_id, message } => {
                        let valid = message.data == HELLO && message.topic == gossipsub::IdentTopic::new(TOPIC).hash();
                        let acceptance = if valid { gossipsub::MessageAcceptance::Accept } else { gossipsub::MessageAcceptance::Reject };
                        swarm.behaviour_mut().gossip.report_message_validation_result(&message_id,&propagation_source,acceptance);
                        if valid { println!("Signed development greeting received from {propagation_source}"); }
                    }
                    _ => {}
                },
                SwarmEvent::Behaviour(NodeEvent::Discovery(mdns::Event::Discovered(peers))) => {
                    for (peer, addr) in peers.into_iter().filter(|(_,a)| allowed(a,o.lan,true)).take(32) {
                        println!("LAN discovery: {peer} at {addr} (not authenticated; manual --peer required)");
                    }
                }
                _ => {}
            }
        }
    }
}
#[tokio::main]
async fn main() -> Result<()> { run(options(std::env::args().skip(1))?).await }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn address_policy() {
        for s in ["/ip4/0.0.0.0/tcp/0","/ip4/8.8.8.8/tcp/123","/dns4/example.com/tcp/123","/ip4/127.0.0.1/udp/123"] {
            assert!(options(["--listen".to_owned(),s.to_owned()]).is_err());
        }
        assert!(options(["--peer".into(),"/ip4/127.0.0.1/tcp/0".into()]).is_err());
        assert!(options(["--listen".into(),"/ip4/192.168.1.10/tcp/0".into()]).is_err());
        assert!(options(["--lan".into(),"--listen".into(),"/ip4/192.168.1.10/tcp/0".into()]).is_ok());
        assert!(options(Vec::<String>::new()).is_ok());
    }
    #[cfg(unix)]
    #[test]
    fn persistent_identity_roundtrip() {
        use std::{fs, os::unix::fs::{DirBuilderExt, PermissionsExt}};
        let mut random = [0u8;16];
        getrandom::fill(&mut random).unwrap();
        let dir = std::env::temp_dir().join(format!("qcy-node-test-{:032x}",u128::from_be_bytes(random)));
        fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
        let path = dir.join("node.key");
        let a = load_identity(&path).unwrap().public().to_peer_id();
        let b = load_identity(&path).unwrap().public().to_peer_id();
        assert_eq!(a,b);
        assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777,0o600);
        fs::write(&path,b"invalid").unwrap();
        assert!(load_identity(&path).is_err());
        assert_eq!(fs::read(&path).unwrap(),b"invalid");
        fs::remove_dir_all(dir).unwrap();
    }
    fn identified(e: NodeEvent, expected: libp2p::PeerId) -> bool {
        matches!(e, NodeEvent::Identify(i) if matches!(i.as_ref(), identify::Event::Received { peer_id, info, .. } if *peer_id == expected && info.protocol_version == PROTOCOL))
    }
    #[tokio::test]
    async fn two_nodes_dht_and_signed_gossip() {
        tokio::time::timeout(Duration::from_secs(25),async {
            let mut a = build(false, identity::Keypair::generate_ed25519()).unwrap();
            let mut b = build(false, identity::Keypair::generate_ed25519()).unwrap();
            let aid = *a.local_peer_id();
            let bid = *b.local_peer_id();
            a.listen_on("/ip4/127.0.0.1/tcp/0".parse().unwrap()).unwrap();
            let addr = loop {
                if let SwarmEvent::NewListenAddr { address,.. } = a.select_next_some().await { break address; }
            };
            b.behaviour_mut().kad.add_address(&aid,addr.clone());
            let query = b.behaviour_mut().kad.get_closest_peers(aid);
            b.dial(addr.with(Protocol::P2p(aid))).unwrap();
            let (mut sent,mut received,mut dht_ok) = (false,false,false);
            while !(received && dht_ok) {
                tokio::select! {
                    e = a.select_next_some() => if let SwarmEvent::Behaviour(NodeEvent::Gossip(e)) = e {
                        if let gossipsub::Event::Subscribed { peer_id, topic } = *e {
                            if peer_id == bid && topic == gossipsub::IdentTopic::new(TOPIC).hash() && !sent {
                                a.behaviour_mut().gossip.publish(gossipsub::IdentTopic::new(TOPIC),HELLO).unwrap();
                                sent = true;
                            }
                        }
                    },
                    e = b.select_next_some() => match e {
                        SwarmEvent::Behaviour(NodeEvent::Kad(e)) => if let kad::Event::OutboundQueryProgressed { id, result: kad::QueryResult::GetClosestPeers(Ok(_)), .. } = *e {
                            if id == query { dht_ok = true; }
                        },
                        SwarmEvent::Behaviour(NodeEvent::Gossip(e)) => if let gossipsub::Event::Message { propagation_source, message_id, message } = *e {
                            assert_eq!(message.source,Some(aid));
                            assert_eq!(message.data,HELLO);
                            b.behaviour_mut().gossip.report_message_validation_result(&message_id,&propagation_source,gossipsub::MessageAcceptance::Accept);
                            received = true;
                        },
                        _ => {}
                    }
                }
            }
        }).await.expect("DHT and gossip test timed out");
    }
    #[tokio::test]
    async fn two_loopback_nodes_identify_and_ping() {
        tokio::time::timeout(Duration::from_secs(20),async {
            let mut a = build(false, identity::Keypair::generate_ed25519()).unwrap();
            let mut b = build(false, identity::Keypair::generate_ed25519()).unwrap();
            let aid = *a.local_peer_id();
            let bid = *b.local_peer_id();
            a.listen_on("/ip4/127.0.0.1/tcp/0".parse().unwrap()).unwrap();
            let addr = loop {
                if let SwarmEvent::NewListenAddr { address,.. } = a.select_next_some().await { break address; }
            };
            b.dial(addr.with(Protocol::P2p(aid))).unwrap();
            let (mut ai,mut bi,mut ap,mut bp) = (false,false,false,false);
            while !(ai && bi && ap && bp) {
                tokio::select! {
                    e = a.select_next_some() => if let SwarmEvent::Behaviour(e) = e {
                        ap |= matches!(&e,NodeEvent::Ping(p) if p.peer == bid && p.result.is_ok());
                        ai |= identified(e,bid);
                    },
                    e = b.select_next_some() => if let SwarmEvent::Behaviour(e) = e {
                        bp |= matches!(&e,NodeEvent::Ping(p) if p.peer == aid && p.result.is_ok());
                        bi |= identified(e,aid);
                    },
                }
            }
        }).await.expect("two-node identify and ping timed out");
    }
}
