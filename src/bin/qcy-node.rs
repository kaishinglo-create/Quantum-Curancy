//! Local development transport. No consensus, transaction relay or PQ transport claim.
use futures::StreamExt;
use libp2p::{identify, identity, mdns, multiaddr::Protocol, noise, ping, swarm::{behaviour::toggle::Toggle, NetworkBehaviour, SwarmEvent}, tcp, yamux, Multiaddr, Swarm, SwarmBuilder};
use std::{error::Error, io, time::Duration};

const PROTOCOL: &str = "/qcy/dev/0.3";
type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

// libp2p 0.56 derive emits unreachable code for uninhabited handler events.
#[allow(unreachable_code)]
#[derive(NetworkBehaviour)]
#[behaviour(to_swarm = "NodeEvent")]
struct Behaviour {
    identify: identify::Behaviour,
    ping: ping::Behaviour,
    mdns: Toggle<mdns::tokio::Behaviour>,
}
#[derive(Debug)]
enum NodeEvent {
    Identify(Box<identify::Event>),
    Ping(ping::Event),
    Discovery(mdns::Event),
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

fn build(lan: bool) -> Result<Swarm<Behaviour>> {
    let key = identity::Keypair::generate_ed25519();
    let discovery = if lan {
        Some(mdns::tokio::Behaviour::new(mdns::Config::default(), key.public().to_peer_id())?)
    } else { None };
    let behaviour = Behaviour {
        identify: identify::Behaviour::new(identify::Config::new(PROTOCOL.into(), key.public())),
        ping: ping::Behaviour::new(ping::Config::new().with_interval(Duration::from_secs(2)).with_timeout(Duration::from_secs(5))),
        mdns: Toggle::from(discovery),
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
struct Options { listen: Multiaddr, peers: Vec<Multiaddr>, lan: bool }
fn options(args: impl IntoIterator<Item = String>) -> Result<Options> {
    let mut listen = "/ip4/127.0.0.1/tcp/0".parse()?;
    let mut peers = Vec::new();
    let mut lan = false;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--listen" => listen = args.next().ok_or_else(|| invalid("Missing listen address"))?.parse()?,
            "--peer" => {
                if peers.len() >= 8 { return Err(invalid("At most eight bootstrap peers").into()); }
                peers.push(args.next().ok_or_else(|| invalid("Missing peer address"))?.parse()?);
            }
            "--lan" => lan = true,
            _ => return Err(invalid("Usage: qcy-node [--listen MULTIADDR] [--peer MULTIADDR] [--lan]").into()),
        }
    }
    if !allowed(&listen,lan,false) || peers.iter().any(|a| !allowed(a,lan,true)) {
        return Err(invalid("Only loopback or explicit --lan private IPv4 TCP addresses are permitted").into());
    }
    Ok(Options { listen, peers, lan })
}

async fn run(o: Options) -> Result<()> {
    let mut swarm = build(o.lan)?;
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
                        } else {
                            let _ = swarm.disconnect_peer_id(peer_id);
                        }
                    }
                }
                SwarmEvent::Behaviour(NodeEvent::Ping(e)) => {
                    if let Ok(rtt) = e.result { println!("Ping {}: {} ms",e.peer,rtt.as_millis()); }
                }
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
    fn identified(e: NodeEvent, expected: libp2p::PeerId) -> bool {
        matches!(e, NodeEvent::Identify(i) if matches!(i.as_ref(), identify::Event::Received { peer_id, info, .. } if *peer_id == expected && info.protocol_version == PROTOCOL))
    }
    #[tokio::test]
    async fn two_loopback_nodes_identify_and_ping() {
        tokio::time::timeout(Duration::from_secs(20),async {
            let mut a = build(false).unwrap();
            let mut b = build(false).unwrap();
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
