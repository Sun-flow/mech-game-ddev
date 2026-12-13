//! SPECS.md sections 5.2, 5.4, 7.3, 7.11 and 10.9: the transport in the
//! frame, with a scripted transport that records what it was asked.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{self, ThreadId};
use std::time::{Duration, Instant};

use net::{
    CloseReason, ConnectError, ConnectionId, HostError, SendError, Transport, TransportEvent,
};
use protocol::{CloseCode, Invite, PathKind};
use session::view::{ChatView, HostingState, JoinState, OnlineView};
use session::{TransportInput, TransportRequest};
use sim::Slot;

use super::{IDLE_DROP_MS, Online, TransportFactory, close_fields, has_network_session};

const RELAY: &str = "https://relay.example/";

/// What one scripted transport was asked, in order.
#[derive(Clone, PartialEq, Eq, Debug)]
enum Call {
    StartHosting,
    Connect,
    Send(ConnectionId, Vec<u8>),
    Close(ConnectionId, CloseCode),
}

/// One scripted transport, as the test sees it.
#[derive(Default)]
struct Made {
    /// The relay setting it was made with.
    relay: String,
    calls: Vec<Call>,
    /// Events waiting for its poll.
    events: VecDeque<TransportEvent>,
    /// The thread it was dropped on, once it was.
    dropped_on: Option<ThreadId>,
}

/// What every transport of one factory shares with the test.
#[derive(Default)]
struct Script {
    made: Vec<Made>,
    /// Whether making a transport fails.
    fail: bool,
    /// The answer of `connect`.
    connect_answer: Option<Result<ConnectionId, ConnectError>>,
}

#[derive(Clone, Default)]
struct Shared(Arc<Mutex<Script>>);

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Script> {
        self.0.lock().expect("the script")
    }

    fn factory(&self) -> TransportFactory {
        let shared = self.clone();
        TransportFactory::new(move |config| {
            let mut script = shared.lock();
            if script.fail {
                return Err(std::io::Error::other("no transport"));
            }
            script.made.push(Made {
                relay: config.relay.clone(),
                ..Made::default()
            });
            Ok(Box::new(Scripted {
                index: script.made.len() - 1,
                shared: shared.clone(),
            }))
        })
    }

    fn made(&self) -> usize {
        self.lock().made.len()
    }

    fn calls(&self, index: usize) -> Vec<Call> {
        self.lock().made[index].calls.clone()
    }

    fn push_event(&self, index: usize, event: TransportEvent) {
        self.lock().made[index].events.push_back(event);
    }

    fn dropped_on(&self, index: usize) -> Option<ThreadId> {
        self.lock().made[index].dropped_on
    }

    /// Waits for transport `index` to be dropped, at most 5 s, and returns
    /// the thread it was dropped on.
    fn wait_for_drop(&self, index: usize) -> ThreadId {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(thread) = self.dropped_on(index) {
                return thread;
            }
            assert!(
                Instant::now() < deadline,
                "transport {index} was not dropped"
            );
            thread::sleep(Duration::from_millis(5));
        }
    }
}

struct Scripted {
    index: usize,
    shared: Shared,
}

impl Scripted {
    fn record(&self, call: Call) {
        self.shared.lock().made[self.index].calls.push(call);
    }
}

impl Transport for Scripted {
    fn start_hosting(&mut self) -> Result<Invite, HostError> {
        self.record(Call::StartHosting);
        Ok(invite(self.index))
    }

    fn connect(&mut self, _invite: &Invite) -> Result<ConnectionId, ConnectError> {
        self.record(Call::Connect);
        self.shared
            .lock()
            .connect_answer
            .unwrap_or(Ok(ConnectionId(0)))
    }

    fn send(&mut self, connection: ConnectionId, message: &[u8]) -> Result<(), SendError> {
        self.record(Call::Send(connection, message.to_vec()));
        Err(SendError::NotConnected)
    }

    fn close(&mut self, connection: ConnectionId, code: CloseCode) {
        self.record(Call::Close(connection, code));
    }

    fn poll(&mut self) -> Option<TransportEvent> {
        self.shared.lock().made[self.index].events.pop_front()
    }
}

impl Drop for Scripted {
    fn drop(&mut self) {
        self.shared.lock().made[self.index].dropped_on = Some(thread::current().id());
    }
}

fn invite(index: usize) -> Invite {
    Invite {
        endpoint_id: [u8::try_from(index).expect("few transports"); 32],
        relay: None,
    }
}

fn connect() -> TransportRequest {
    TransportRequest::Connect { invite: invite(9) }
}

fn connected(connection: u64) -> TransportEvent {
    TransportEvent::Connected {
        connection: ConnectionId(connection),
        path: PathKind::Direct,
    }
}

/// The connection ID of the answer to a connect.
fn connect_answer(input: &TransportInput) -> ConnectionId {
    match input {
        TransportInput::ConnectStarted(Ok(connection)) => *connection,
        other => panic!("not a connect answer: {other:?}"),
    }
}

fn hosting() -> (Shared, Online) {
    let shared = Shared::default();
    let mut online = Online::new(shared.factory());
    online.carry_out(vec![TransportRequest::StartHosting], "");
    assert_eq!(
        online.poll(),
        vec![TransportInput::HostingStarted(Ok(invite(0)))]
    );
    (shared, online)
}

// ---------------------------------------------------------------------------
// Nothing before hosting or joining (R7.17, section 2.4).
// ---------------------------------------------------------------------------

#[test]
fn no_transport_exists_and_nothing_is_sent_until_the_player_hosts_or_joins() {
    let shared = Shared::default();
    let mut online = Online::new(shared.factory());
    for now_ms in [0, 1_000, 60_000] {
        assert_eq!(online.poll(), Vec::new());
        online.tend(now_ms, false);
    }
    // Requests about connections that cannot exist reach nothing.
    online.carry_out(
        vec![
            TransportRequest::Send {
                connection: ConnectionId(0),
                bytes: vec![1, 2, 3],
            },
            TransportRequest::Close {
                connection: ConnectionId(0),
                code: CloseCode::Normal,
            },
        ],
        RELAY,
    );
    assert_eq!(online.poll(), Vec::new());
    assert_eq!(shared.made(), 0);
    assert!(!online.has_transport());
}

// ---------------------------------------------------------------------------
// Hosting and joining (sections 5.4 and 7.3).
// ---------------------------------------------------------------------------

#[test]
fn hosting_makes_a_transport_and_its_answer_comes_with_the_next_poll() {
    let shared = Shared::default();
    let mut online = Online::new(shared.factory());
    online.carry_out(vec![TransportRequest::StartHosting], "");
    assert_eq!(shared.made(), 1);
    assert_eq!(shared.calls(0), vec![Call::StartHosting]);
    assert_eq!(
        online.poll(),
        vec![TransportInput::HostingStarted(Ok(invite(0)))]
    );
    // Once only.
    assert_eq!(online.poll(), Vec::new());
}

#[test]
fn answers_come_in_the_order_of_their_requests_and_before_the_events() {
    let shared = Shared::default();
    let mut online = Online::new(shared.factory());
    online.carry_out(vec![TransportRequest::StartHosting], "");
    online.carry_out(vec![connect()], "");
    shared.push_event(1, connected(0));
    let arrived = online.poll();
    assert_eq!(arrived.len(), 3, "{arrived:?}");
    assert_eq!(arrived[0], TransportInput::HostingStarted(Ok(invite(0))));
    let connection = connect_answer(&arrived[1]);
    assert_eq!(
        arrived[2],
        TransportInput::Event(TransportEvent::Connected {
            connection,
            path: PathKind::Direct,
        })
    );
}

#[test]
fn each_start_of_hosting_and_each_connect_reads_the_relay_setting_in_effect() {
    // Section 10.9: the relay address takes effect at the next hosting or
    // joining. A joiner's own setting is passed too; the invite's relay,
    // if it has one, is the transport's to use (R7.5).
    let shared = Shared::default();
    let mut online = Online::new(shared.factory());
    online.carry_out(vec![TransportRequest::StartHosting], "");
    // An Apply changes the setting between two sessions.
    online.carry_out(vec![connect()], RELAY);
    online.carry_out(vec![TransportRequest::StartHosting], "");
    let relays: Vec<String> = shared.lock().made.iter().map(|m| m.relay.clone()).collect();
    assert_eq!(relays, vec!["", RELAY, ""]);
    assert_eq!(shared.calls(1), vec![Call::Connect]);
    assert_eq!(shared.calls(2), vec![Call::StartHosting]);
}

#[test]
fn a_transport_that_cannot_be_made_answers_unavailable() {
    let shared = Shared::default();
    shared.lock().fail = true;
    let mut online = Online::new(shared.factory());
    online.carry_out(vec![TransportRequest::StartHosting, connect()], "");
    assert_eq!(
        online.poll(),
        vec![
            TransportInput::HostingStarted(Err(HostError::Unavailable)),
            TransportInput::ConnectStarted(Err(ConnectError::Unavailable)),
        ]
    );
    assert!(!online.has_transport());
}

#[test]
fn a_connect_the_transport_refuses_is_answered_as_it_refused() {
    let shared = Shared::default();
    shared.lock().connect_answer = Some(Err(ConnectError::InvalidKey));
    let mut online = Online::new(shared.factory());
    online.carry_out(vec![connect()], "");
    assert_eq!(
        online.poll(),
        vec![TransportInput::ConnectStarted(Err(
            ConnectError::InvalidKey
        ))]
    );
}

// ---------------------------------------------------------------------------
// Sending and closing.
// ---------------------------------------------------------------------------

#[test]
fn sends_and_closes_go_to_the_current_transport_for_its_connections() {
    let (shared, mut online) = hosting();
    shared.push_event(0, connected(4));
    shared.push_event(
        0,
        TransportEvent::Message {
            connection: ConnectionId(4),
            bytes: vec![9],
        },
    );
    let arrived = online.poll();
    let TransportInput::Event(TransportEvent::Connected { connection, .. }) = arrived[0] else {
        panic!("{arrived:?}");
    };
    assert_eq!(
        arrived[1],
        TransportInput::Event(TransportEvent::Message {
            connection,
            bytes: vec![9],
        })
    );
    // A failed send is only a diagnostics line.
    online.carry_out(
        vec![
            TransportRequest::Send {
                connection,
                bytes: vec![1, 2],
            },
            TransportRequest::Close {
                connection,
                code: CloseCode::ProtocolError,
            },
        ],
        "",
    );
    assert_eq!(
        shared.calls(0),
        vec![
            Call::StartHosting,
            Call::Send(ConnectionId(4), vec![1, 2]),
            Call::Close(ConnectionId(4), CloseCode::ProtocolError),
        ]
    );
}

#[test]
fn a_connection_of_a_replaced_transport_is_never_one_of_the_new_transport() {
    // Each transport counts its connections from its own start, so the
    // session's ID of a connection of the first must not reach the second.
    let shared = Shared::default();
    let mut online = Online::new(shared.factory());
    online.carry_out(vec![connect()], "");
    let first = connect_answer(&online.poll()[0]);
    online.carry_out(vec![connect()], "");
    let second = connect_answer(&online.poll()[0]);
    assert_ne!(first, second);
    online.carry_out(
        vec![
            TransportRequest::Send {
                connection: first,
                bytes: vec![1],
            },
            TransportRequest::Close {
                connection: first,
                code: CloseCode::Normal,
            },
        ],
        "",
    );
    assert_eq!(shared.calls(1), vec![Call::Connect]);
    // A closed connection is forgotten as well.
    online.carry_out(
        vec![TransportRequest::Close {
            connection: second,
            code: CloseCode::Normal,
        }],
        "",
    );
    online.carry_out(
        vec![TransportRequest::Send {
            connection: second,
            bytes: vec![2],
        }],
        "",
    );
    assert_eq!(
        shared.calls(1),
        vec![
            Call::Connect,
            Call::Close(ConnectionId(0), CloseCode::Normal)
        ]
    );
}

#[test]
fn a_connection_that_closed_gets_a_new_id_if_the_transport_names_it_again() {
    let (shared, mut online) = hosting();
    shared.push_event(0, connected(1));
    shared.push_event(
        0,
        TransportEvent::Closed {
            connection: ConnectionId(1),
            reason: CloseReason::Failed,
        },
    );
    let arrived = online.poll();
    let TransportInput::Event(TransportEvent::Connected { connection, .. }) = arrived[0] else {
        panic!("{arrived:?}");
    };
    assert_eq!(
        arrived[1],
        TransportInput::Event(TransportEvent::Closed {
            connection,
            reason: CloseReason::Failed,
        })
    );
    online.carry_out(
        vec![TransportRequest::Send {
            connection,
            bytes: vec![1],
        }],
        "",
    );
    assert_eq!(shared.calls(0), vec![Call::StartHosting]);
}

// ---------------------------------------------------------------------------
// Dropping a transport (sections 5.2 and 5.3).
// ---------------------------------------------------------------------------

#[test]
fn a_replaced_transport_is_dropped_on_another_thread() {
    let (shared, mut online) = hosting();
    online.carry_out(vec![connect()], "");
    assert_eq!(shared.made(), 2);
    assert_ne!(shared.wait_for_drop(0), thread::current().id());
    assert_eq!(shared.dropped_on(1), None);
    assert!(online.has_transport());
}

#[test]
fn the_transport_is_dropped_after_six_seconds_without_a_network_session() {
    let (shared, mut online) = hosting();
    online.tend(10_000, true);
    online.tend(20_000, false);
    online.tend(20_000 + IDLE_DROP_MS - 1, false);
    assert!(online.has_transport());
    assert_eq!(shared.dropped_on(0), None);
    online.tend(20_000 + IDLE_DROP_MS, false);
    assert!(!online.has_transport());
    assert_ne!(shared.wait_for_drop(0), thread::current().id());
    // Nothing more is made or polled.
    online.tend(40_000, false);
    assert_eq!(online.poll(), Vec::new());
    assert_eq!(shared.made(), 1);
}

#[test]
fn the_six_seconds_start_again_whenever_there_is_a_network_session() {
    let (shared, mut online) = hosting();
    online.tend(1_000, false);
    online.tend(5_000, true);
    online.tend(6_000, false);
    online.tend(6_000 + IDLE_DROP_MS - 1, false);
    assert!(online.has_transport());
    // While the session lasts the transport stays, however long.
    for now_ms in (20_000..200_000).step_by(10_000) {
        online.tend(now_ms, true);
    }
    assert!(online.has_transport());
    assert_eq!(shared.dropped_on(0), None);
}

#[test]
fn a_transport_with_an_answer_still_to_hand_on_is_not_dropped() {
    // The session asked for it in this very update: it has a network
    // session as soon as it hears the answer.
    let shared = Shared::default();
    let mut online = Online::new(shared.factory());
    online.tend(0, false);
    online.carry_out(vec![TransportRequest::StartHosting], "");
    online.tend(IDLE_DROP_MS * 2, false);
    assert!(online.has_transport());
    assert_eq!(online.poll().len(), 1);
}

#[test]
fn a_new_session_after_a_drop_makes_a_new_transport() {
    let (shared, mut online) = hosting();
    online.tend(0, false);
    online.tend(IDLE_DROP_MS, false);
    assert!(!online.has_transport());
    online.carry_out(vec![connect()], "");
    assert_eq!(shared.made(), 2);
    assert!(online.has_transport());
}

// ---------------------------------------------------------------------------
// When the session has a network session.
// ---------------------------------------------------------------------------

#[test]
fn a_network_session_is_hosting_joining_or_a_session_with_chat() {
    assert!(!has_network_session(&OnlineView::default()));
    let failed_host = OnlineView {
        hosting: HostingState::Failed,
        ..OnlineView::default()
    };
    assert!(!has_network_session(&failed_host));
    let failed_join = OnlineView {
        joining: JoinState::Failed {
            failure: protocol::event::JoinFailure::Unreachable,
            host_version: None,
        },
        ..OnlineView::default()
    };
    assert!(!has_network_session(&failed_join));

    let starting = OnlineView {
        hosting: HostingState::Starting,
        ..OnlineView::default()
    };
    assert!(has_network_session(&starting));
    let connecting = OnlineView {
        joining: JoinState::Connecting,
        ..OnlineView::default()
    };
    assert!(has_network_session(&connecting));
    let in_session = OnlineView {
        chat: Some(ChatView {
            lines: &[],
            muted: [false; Slot::COUNT],
        }),
        ..OnlineView::default()
    };
    assert!(has_network_session(&in_session));
}

// ---------------------------------------------------------------------------
// Why a connection closed, in the diagnostics file (section 13.2, Q297).
// ---------------------------------------------------------------------------

#[test]
fn section_13_2_a_close_is_written_as_a_reason_code_and_a_close_code() {
    assert_eq!(
        close_fields(CloseReason::Peer { code: 2 }),
        ("peer", "2".to_string())
    );
    assert_eq!(
        close_fields(CloseReason::Peer { code: u32::MAX }),
        ("peer", "4294967295".to_string())
    );
    assert_eq!(
        close_fields(CloseReason::TimedOut),
        ("timed_out", "-".to_string())
    );
    assert_eq!(
        close_fields(CloseReason::Failed),
        ("failed", "-".to_string())
    );
}
