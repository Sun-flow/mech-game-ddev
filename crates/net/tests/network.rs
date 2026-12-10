//! The network transport through its public interface only (SPECS.md
//! sections 5.2, 7.1 and R7.5). Nothing here reaches the network: these are
//! the answers a transport gives before any connection exists. The tests
//! that connect two transports on loopback live beside the transport, in
//! `src/network.rs`, because they need a test-only way to skip the relays
//! and the address lookup.

use std::time::{Duration, Instant};

use net::{
    ConnectError, ConnectionId, HostError, NetworkConfig, NetworkTransport, SendError, Transport,
};
use protocol::{CloseCode, Invite};

fn transport(relay: &str) -> NetworkTransport {
    NetworkTransport::new(NetworkConfig {
        relay: relay.to_owned(),
    })
    .expect("the runtime starts")
}

#[test]
fn a_new_transport_reports_nothing() {
    let mut transport = transport("");
    assert_eq!(transport.poll(), None);
}

#[test]
fn a_relay_setting_the_library_refuses_gives_relay_refused_when_hosting() {
    let mut transport = transport("not a relay address");
    assert_eq!(transport.start_hosting(), Err(HostError::RelayRefused));
    assert_eq!(transport.poll(), None);
}

#[test]
fn an_invite_relay_the_library_refuses_gives_relay_refused_when_connecting() {
    let mut transport = transport("");
    let invite = Invite {
        endpoint_id: [7; 32],
        relay: Some("not a relay address".to_owned()),
    };
    assert_eq!(transport.connect(&invite), Err(ConnectError::RelayRefused));
    assert_eq!(transport.poll(), None);
}

#[test]
fn a_connection_that_was_never_open_cannot_send_and_closing_it_does_nothing() {
    let mut transport = transport("");
    let never_open = ConnectionId(41);
    assert_eq!(
        transport.send(never_open, b"MGD1"),
        Err(SendError::NotConnected)
    );
    transport.close(never_open, CloseCode::Normal);
    assert_eq!(transport.poll(), None);
}

#[test]
fn a_message_over_65548_bytes_is_too_long() {
    let mut transport = transport("");
    assert_eq!(
        transport.send(ConnectionId(0), &vec![0; 65_549]),
        Err(SendError::TooLong)
    );
}

#[test]
fn dropping_a_transport_that_never_hosted_is_quick() {
    let transport = transport("");
    let started = Instant::now();
    drop(transport);
    assert!(started.elapsed() < Duration::from_secs(1));
}

/// Hosting and joining through the library's public relays and address
/// lookup, as with an empty relay setting. It needs the internet, so CI does
/// not run it; run it by hand with `cargo test -p net -- --ignored`.
#[test]
#[ignore = "needs the internet: uses the network library's public relays and address lookup"]
fn a_joiner_reaches_a_host_through_the_public_services() {
    use net::TransportEvent;

    fn next_event(transport: &mut NetworkTransport) -> TransportEvent {
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            if let Some(event) = transport.poll() {
                return event;
            }
            assert!(Instant::now() < deadline, "no event within 60 s");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    let mut host = transport("");
    let invite = host.start_hosting().expect("hosting starts");
    assert_eq!(invite.relay, None);
    let mut joiner = transport("");
    let joiner_side = joiner.connect(&invite).expect("connecting starts");
    assert!(matches!(
        next_event(&mut joiner),
        TransportEvent::Connected { connection, .. } if connection == joiner_side
    ));
    let hello = [
        protocol::envelope::MAGIC.as_slice(),
        &[1, 0, 1, 0, 0, 0, 0, 0],
    ]
    .concat();
    joiner.send(joiner_side, &hello).expect("sent");
    let host_side = match next_event(&mut host) {
        TransportEvent::Connected { connection, .. } => connection,
        other => panic!("expected Connected, got {other:?}"),
    };
    assert_eq!(
        next_event(&mut host),
        TransportEvent::Message {
            connection: host_side,
            bytes: hello
        }
    );
}
