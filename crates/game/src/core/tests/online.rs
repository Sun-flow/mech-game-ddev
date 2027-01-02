//! SPECS.md sections 7.3, 7.6 and 7.11: online play through the whole
//! frame, with two games on one in-memory network (and, ignored by
//! default, on the real network).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use net::{
    ConnectError, ConnectionId, HostError, MemoryNetwork, SendError, Transport, TransportEvent,
};
use protocol::invite::encode_invite;
use protocol::message::SeatKind;
use protocol::{CloseCode, Invite};
use session::view::Place;
use settings::Settings;
use sim::Slot;

use super::{Effect, Rig};
use crate::logsink::NoLog;
use crate::transport::test_support::memory_transports;
use crate::transport::{BoxedTransport, IDLE_DROP_MS, TransportFactory};

/// One frame at 60 frames a second, in microseconds.
const FRAME_US: u64 = 16_667;

fn rig_with(name: &str, transports: TransportFactory) -> Rig {
    let mut settings = Settings::default();
    settings.network.display_name = name.to_string();
    Rig::with_transports(Arc::new(NoLog), None, settings, false, transports)
}

fn rig_on(network: &MemoryNetwork, name: &str) -> Rig {
    rig_with(name, memory_transports(network))
}

impl Rig {
    /// How many seats of the lobby on screen hold a person.
    fn people_in_lobby(&self) -> usize {
        match &self.core.session.view().place {
            Place::Lobby(lobby) => lobby
                .lobby
                .seats
                .iter()
                .filter(|seat| seat.kind == SeatKind::Person)
                .count(),
            _ => 0,
        }
    }

    fn local_slot(&self) -> Option<Slot> {
        match &self.core.session.view().place {
            Place::Lobby(lobby) => Some(lobby.local_slot),
            _ => None,
        }
    }

    /// The lobby's Copy, and the text it put on the clipboard.
    pub(super) fn copy_invite(&mut self) -> String {
        let _ = self.core.take_effects();
        self.activate("Copy");
        self.core
            .take_effects()
            .into_iter()
            .find_map(|effect| match effect {
                Effect::CopyToClipboard(text) => Some(text),
                _ => None,
            })
            .expect("Copy puts the invite on the clipboard")
    }

    /// Main menu, Join match, with `clipboard` on the clipboard: the panel
    /// fills its field from it when it is a valid invite (section 10.2);
    /// then Connect.
    pub(super) fn join_from_clipboard(&mut self, clipboard: &str) {
        let _ = self.core.take_effects();
        self.activate("Join match");
        assert!(
            self.core.take_effects().contains(&Effect::ReadClipboard),
            "the Join panel reads the clipboard"
        );
        self.core.clipboard_read(Some(clipboard.to_string()));
        self.frames(2);
        self.activate("Connect");
    }
}

/// Runs frames on both games, the host first, until `done` holds; at most
/// 600 frames.
pub(super) fn run_both(host: &mut Rig, joiner: &mut Rig, done: impl Fn(&Rig, &Rig) -> bool) {
    for _ in 0..600 {
        if done(host, joiner) {
            return;
        }
        host.frame();
        joiner.frame();
    }
    panic!(
        "not reached: the host is in the {}, the joiner in the {}",
        host.place(),
        joiner.place()
    );
}

/// The host hosts, the joiner joins with the invite the host copied, and
/// both are in the lobby.
fn meet_in_the_lobby(network: &MemoryNetwork) -> (Rig, Rig) {
    let mut host = rig_on(network, "Player 1");
    let mut joiner = rig_on(network, "Player 2");
    host.host_match();
    let invite = host.copy_invite();

    joiner.join_from_clipboard(&invite);
    run_both(&mut host, &mut joiner, |host, joiner| {
        joiner.place() == "lobby" && host.people_in_lobby() == 2
    });
    assert_eq!(joiner.people_in_lobby(), 2);
    assert_eq!(host.local_slot(), Some(Slot(0)));
    assert_eq!(joiner.local_slot(), Some(Slot(1)));
    assert!(joiner.core.gate().context.online);
    (host, joiner)
}

#[test]
fn two_games_meet_in_the_lobby_and_the_joiner_leaves() {
    let network = MemoryNetwork::new(3);
    let (mut host, mut joiner) = meet_in_the_lobby(&network);

    // Section 7.3, "Leaving": the joiner sends Leave and closes; the host
    // empties the seat.
    joiner.leave_lobby();
    assert_eq!(joiner.place(), "menu");
    run_both(&mut host, &mut joiner, |host, _| {
        host.people_in_lobby() == 1
    });
    assert_eq!(host.place(), "lobby");
    assert!(host.core.online.has_transport());

    // The joiner's transport outlives its session by 6 s, so that its
    // close finishes (section 5.2), and is then dropped.
    assert!(joiner.core.online.has_transport());
    joiner.frame_after(IDLE_DROP_MS * 1_000 - 500_000);
    assert!(joiner.core.online.has_transport());
    joiner.frame_after(1_000_000);
    assert!(!joiner.core.online.has_transport());
    // The host's stays while its lobby is open.
    host.frame_after(IDLE_DROP_MS * 2_000);
    assert!(host.core.online.has_transport());
}

#[test]
fn the_host_closing_the_lobby_brings_the_joiner_back_to_the_main_menu() {
    let network = MemoryNetwork::new(4);
    let (mut host, mut joiner) = meet_in_the_lobby(&network);
    // Section 7.3: "Refuse 4, or Gone naming the host with reason 1 while
    // in the lobby": "The host closed the lobby.", on the main menu.
    host.leave_lobby();
    assert_eq!(host.place(), "menu");
    run_both(&mut host, &mut joiner, |_, joiner| joiner.place() == "menu");
    joiner.frames(2);
    assert!(
        joiner.shows("The host closed the lobby."),
        "{:?}",
        joiner.texts
    );
}

#[test]
fn a_connection_that_closes_in_the_lobby_shows_connection_lost() {
    let network = MemoryNetwork::new(5);
    let (host, mut joiner) = meet_in_the_lobby(&network);
    // The host's game is gone: its transport with it, without a word.
    drop(host);
    for _ in 0..10 {
        joiner.frame();
    }
    assert_eq!(joiner.place(), "menu");
    assert!(joiner.shows("Connection lost."), "{:?}", joiner.texts);
}

#[test]
fn a_join_with_no_host_behind_the_invite_says_the_host_cannot_be_reached() {
    let network = MemoryNetwork::new(6);
    let mut joiner = rig_on(&network, "Player 2");
    let invite = encode_invite(&Invite {
        endpoint_id: [7; 32],
        relay: None,
    });
    joiner.join_from_clipboard(&invite);
    joiner.frames(4);
    assert_eq!(joiner.place(), "menu");
    assert!(
        joiner.shows("Could not reach the host. They may have closed the game."),
        "{:?}",
        joiner.texts
    );
}

/// A transport whose every connect is refused as the network library
/// refuses an invite's key or relay (R7.5). The in-memory transport accepts
/// every invite, so this stands in for the network transport here.
struct Refusing(ConnectError);

impl Transport for Refusing {
    fn start_hosting(&mut self) -> Result<Invite, HostError> {
        Err(HostError::Unavailable)
    }

    fn connect(&mut self, _invite: &Invite) -> Result<ConnectionId, ConnectError> {
        Err(self.0)
    }

    fn send(&mut self, _connection: ConnectionId, _message: &[u8]) -> Result<(), SendError> {
        Err(SendError::NotConnected)
    }

    fn close(&mut self, _connection: ConnectionId, _code: CloseCode) {}

    fn poll(&mut self) -> Option<TransportEvent> {
        None
    }
}

#[test]
fn an_invite_the_network_library_refuses_shows_the_message_of_an_invalid_code() {
    // R7.5: "A relay address the network library then refuses when
    // connecting is shown with the same message as an invalid code, and so
    // is an invite whose 32 bytes are not a key the network library
    // accepts (Q72)."
    for refusal in [ConnectError::InvalidKey, ConnectError::RelayRefused] {
        let transports =
            TransportFactory::new(move |_| Ok(Box::new(Refusing(refusal)) as BoxedTransport));
        let mut joiner = rig_with("Player 2", transports);
        let invite = encode_invite(&Invite {
            endpoint_id: [7; 32],
            relay: Some("https://relay.example/".to_string()),
        });
        joiner.join_from_clipboard(&invite);
        joiner.frames(4);
        assert_eq!(joiner.place(), "menu");
        assert!(
            joiner.shows("That code is not valid. Check that you copied all of it."),
            "{refusal:?}: {:?}",
            joiner.texts
        );
    }
}

#[test]
fn a_match_against_the_ai_makes_no_transport() {
    // R7.17 and section 4.3: nothing is sent, and no transport exists,
    // unless the player hosts or joins.
    let made = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&made);
    let network = MemoryNetwork::new(8);
    let transports = TransportFactory::new(move |_| {
        counted.fetch_add(1, Ordering::SeqCst);
        Ok(Box::new(network.transport()) as BoxedTransport)
    });
    let mut rig = rig_with("Player 1", transports);
    rig.frames(30);
    rig.start_match_against_the_ai();
    rig.play_round();
    assert_eq!(made.load(Ordering::SeqCst), 0);
    assert!(!rig.core.online.has_transport());
}

#[test]
fn the_relay_setting_applied_in_settings_is_used_by_the_next_hosting() {
    // Section 10.9: "the relay address [takes effect] at the next hosting
    // or joining".
    let relays = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&relays);
    let network = MemoryNetwork::new(9);
    let transports = TransportFactory::new(move |config| {
        seen.lock().expect("relays").push(config.relay.clone());
        Ok(Box::new(network.transport()) as BoxedTransport)
    });
    let mut rig = rig_with("Player 1", transports);
    let mut staged = rig.core.settings().clone();
    staged.network.relay = "https://relay.example/".to_string();
    rig.core
        .request(ui::frame::AppRequest::ApplySettings(Box::new(staged)));
    rig.host_match();
    assert_eq!(
        *relays.lock().expect("relays"),
        vec!["https://relay.example/".to_string()]
    );
}

/// Over the internet, through the network library's public relays: two
/// games in this process, one hosting and one joining. It needs a network
/// connection, which the cloud sessions that build this project do not
/// have, so it runs only when asked for:
/// `cargo test -p game --locked -- --ignored real_network`.
#[test]
#[ignore = "needs the internet: run on a machine with a network connection"]
fn real_network_two_games_meet_in_the_lobby_over_the_internet() {
    let mut host = rig_with("Player 1", TransportFactory::network());
    let mut joiner = rig_with("Player 2", TransportFactory::network());
    host.activate("Host match");
    for _ in 0..600 {
        if host.place() == "lobby" {
            break;
        }
        std::thread::sleep(Duration::from_micros(FRAME_US));
        host.frame();
    }
    assert_eq!(host.place(), "lobby");
    let invite = host.copy_invite();
    joiner.join_from_clipboard(&invite);
    // The fake clock keeps up with the real one, so the joiner's 20 s
    // limit is real time too.
    for _ in 0..1_500 {
        if joiner.place() == "lobby" && host.people_in_lobby() == 2 {
            break;
        }
        std::thread::sleep(Duration::from_micros(FRAME_US));
        host.frame();
        joiner.frame();
    }
    assert_eq!(joiner.place(), "lobby", "{:?}", joiner.texts);
    assert_eq!(host.people_in_lobby(), 2);

    joiner.leave_lobby();
    for _ in 0..600 {
        if host.people_in_lobby() == 1 {
            break;
        }
        std::thread::sleep(Duration::from_micros(FRAME_US));
        host.frame();
        joiner.frame();
    }
    assert_eq!(host.people_in_lobby(), 1);
}
