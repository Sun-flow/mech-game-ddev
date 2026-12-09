//! Spike: can two machines connect with iroh, and over which kind of path?
//!
//! Throwaway code for a design question (context/design/networking-transport.md).
//! Nothing outside `spikes/` may depend on it.
//!
//! Usage:
//!   spike-transport-connect host            prints an invite code and echoes pings
//!   spike-transport-connect join <code>     connects, pings for 15 s, prints a report
//!   spike-transport-connect selftest        both sides in one process
//!
//! The report never prints an IP address: it says only whether the path in use
//! is direct or through a relay, and whether a direct address is private or public.

use std::{
    net::IpAddr,
    str::FromStr,
    time::{Duration, Instant},
};

use iroh::{
    endpoint::{presets, Connection},
    Endpoint, EndpointAddr, EndpointId, RelayUrl, TransportAddr,
};

const ALPN: &[u8] = b"mech-game-spike/connect/0";
const PING_COUNT: usize = 150;
const PING_INTERVAL: Duration = Duration::from_millis(100);
const PING_SIZE: usize = 64;
const ONLINE_TIMEOUT: Duration = Duration::from_secs(15);

type AnyResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

#[tokio::main]
async fn main() -> AnyResult<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("host") => host(args.iter().any(|a| a == "--once")).await,
        Some("join") => {
            let code = args.get(1).ok_or("usage: join <code>")?;
            join(parse_code(code)?).await
        }
        Some("selftest") => selftest().await,
        _ => {
            eprintln!("usage: host [--once] | join <code> | selftest");
            std::process::exit(2);
        }
    }
}

async fn bind() -> AnyResult<(Endpoint, bool)> {
    let endpoint = Endpoint::builder(presets::N0)
        .alpns(vec![ALPN.to_vec()])
        .bind()
        .await?;
    let online = tokio::time::timeout(ONLINE_TIMEOUT, endpoint.online())
        .await
        .is_ok();
    Ok((endpoint, online))
}

fn make_code(addr: &EndpointAddr) -> String {
    let relays: Vec<String> = addr.relay_urls().map(|url| url.to_string()).collect();
    format!("{}|{}", addr.id, relays.join(","))
}

fn parse_code(code: &str) -> AnyResult<EndpointAddr> {
    let (id, relays) = code.trim().split_once('|').unwrap_or((code.trim(), ""));
    let mut addr = EndpointAddr::new(EndpointId::from_str(id)?);
    for relay in relays.split(',').filter(|r| !r.is_empty()) {
        addr = addr.with_relay_url(RelayUrl::from_str(relay)?);
    }
    Ok(addr)
}

fn describe_addr(addr: &TransportAddr) -> String {
    match addr {
        TransportAddr::Relay(url) => format!("relay ({})", url.host_str().unwrap_or("?")),
        TransportAddr::Ip(socket) => {
            let kind = match socket.ip() {
                IpAddr::V4(ip) if ip.is_loopback() => "loopback",
                IpAddr::V4(ip) if ip.is_private() || ip.is_link_local() => "private IPv4",
                IpAddr::V4(_) => "public IPv4",
                IpAddr::V6(ip) if ip.is_loopback() => "loopback",
                IpAddr::V6(ip) if (ip.segments()[0] & 0xfe00) == 0xfc00 => "private IPv6",
                IpAddr::V6(ip) if (ip.segments()[0] & 0xffc0) == 0xfe80 => "link-local IPv6",
                IpAddr::V6(_) => "public IPv6",
            };
            format!("direct ({kind})")
        }
        _ => "other transport".to_string(),
    }
}

/// The path carrying application data right now, and its round-trip estimate.
fn selected_path(conn: &Connection) -> Option<(String, bool, Duration)> {
    let paths = conn.paths();
    let found = paths
        .iter()
        .find(|path| path.is_selected())
        .map(|path| (describe_addr(path.remote_addr()), path.is_relay(), path.rtt()));
    found
}

fn all_paths(conn: &Connection) -> String {
    let paths = conn.paths();
    let list: Vec<String> = paths
        .iter()
        .map(|path| {
            format!(
                "{}{}",
                describe_addr(path.remote_addr()),
                if path.is_selected() { " [in use]" } else { "" }
            )
        })
        .collect();
    list.join("; ")
}

async fn host(once: bool) -> AnyResult<()> {
    let (endpoint, online) = bind().await?;
    println!("host: bound; reached a relay within {}s: {online}", ONLINE_TIMEOUT.as_secs());
    println!("host: invite code (paste after `join`):");
    println!("{}", make_code(&endpoint.addr()));
    loop {
        let Some(incoming) = endpoint.accept().await else { break };
        let conn = incoming.await?;
        println!("host: a player connected");
        let result = echo(&conn).await;
        println!("host: paths at the end: {}", all_paths(&conn));
        println!("host: session ended ({})", if result.is_ok() { "clean" } else { "error" });
        if once {
            break;
        }
    }
    endpoint.close().await;
    Ok(())
}

async fn echo(conn: &Connection) -> AnyResult<()> {
    let (mut send, mut recv) = conn.accept_bi().await?;
    let mut buffer = [0u8; PING_SIZE];
    loop {
        match recv.read_exact(&mut buffer).await {
            Ok(()) => send.write_all(&buffer).await?,
            Err(_) => break,
        }
    }
    let _ = send.finish();
    conn.closed().await;
    Ok(())
}

async fn join(addr: EndpointAddr) -> AnyResult<()> {
    let (endpoint, online) = bind().await?;
    println!("join: bound; reached a relay within {}s: {online}", ONLINE_TIMEOUT.as_secs());
    ping_report(&endpoint, addr).await?;
    endpoint.close().await;
    Ok(())
}

async fn ping_report(endpoint: &Endpoint, addr: EndpointAddr) -> AnyResult<()> {
    let started = Instant::now();
    let conn = endpoint.connect(addr, ALPN).await?;
    let connect_time = started.elapsed();
    println!("join: connected in {} ms", connect_time.as_millis());

    let (mut send, mut recv) = conn.open_bi().await?;
    let mut samples_ms: Vec<f64> = Vec::with_capacity(PING_COUNT);
    let mut first_direct: Option<Duration> = None;
    let mut last_kind = String::new();
    let mut relay_pings = 0usize;
    let mut payload = [0u8; PING_SIZE];
    let mut reply = [0u8; PING_SIZE];
    for sequence in 0..PING_COUNT {
        payload[..8].copy_from_slice(&(sequence as u64).to_le_bytes());
        let sent = Instant::now();
        send.write_all(&payload).await?;
        recv.read_exact(&mut reply).await?;
        samples_ms.push(sent.elapsed().as_secs_f64() * 1000.0);
        if reply != payload {
            return Err("echo did not match".into());
        }
        if let Some((kind, is_relay, _)) = selected_path(&conn) {
            if is_relay {
                relay_pings += 1;
            } else if first_direct.is_none() {
                first_direct = Some(started.elapsed());
            }
            if kind != last_kind {
                println!(
                    "join: t={:>5} ms  path in use: {kind}",
                    started.elapsed().as_millis()
                );
                last_kind = kind;
            }
        }
        tokio::time::sleep(PING_INTERVAL).await;
    }
    let _ = send.finish();

    samples_ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let median = samples_ms[samples_ms.len() / 2];
    let p95 = samples_ms[samples_ms.len() * 95 / 100];
    println!("--- report ---");
    println!("connect time: {} ms", connect_time.as_millis());
    match first_direct {
        Some(time) => println!("first direct path in use after: {} ms", time.as_millis()),
        None => println!("first direct path in use after: never (relay only)"),
    }
    println!("path in use at the end: {last_kind}");
    println!("all paths at the end: {}", all_paths(&conn));
    println!("pings: {} sent and echoed, {} of them while on a relay", samples_ms.len(), relay_pings);
    println!(
        "round trip ms: min {:.1}, median {:.1}, p95 {:.1}, max {:.1}",
        samples_ms[0],
        median,
        p95,
        samples_ms[samples_ms.len() - 1]
    );
    conn.close(0u32.into(), b"done");
    Ok(())
}

async fn selftest() -> AnyResult<()> {
    let (host_endpoint, host_online) = bind().await?;
    println!("selftest: host reached a relay: {host_online}");
    let addr = host_endpoint.addr();
    let accept_endpoint = host_endpoint.clone();
    let server = tokio::spawn(async move {
        if let Some(incoming) = accept_endpoint.accept().await {
            if let Ok(conn) = incoming.await {
                let _ = echo(&conn).await;
            }
        }
    });
    let client = Endpoint::builder(presets::N0).bind().await?;
    ping_report(&client, addr).await?;
    client.close().await;
    host_endpoint.close().await;
    let _ = server.await;
    Ok(())
}
