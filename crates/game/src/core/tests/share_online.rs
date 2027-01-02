//! SPECS.md R22.12 and R22.4 through the whole frame (AC155): two games on
//! one in-memory network, each with a service of the test's own, play an
//! online match whose first battle counts. Each game tells the other
//! whether its player shares, and a copy that is sent holds the names of
//! the players who agreed and of nobody else.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use egui_winit::egui;
use net::MemoryNetwork;
use protocol::MatchFile;
use protocol::match_file::{MatchOutcome, decode_match_file};
use settings::{Action, Settings};
use ui::frame::AppRequest;

use super::online::run_both;
use super::{Rig, remove_folder_of};
use crate::input::KeyRoute;
use crate::logsink::test_support::{Recording, temp_folder};
use crate::transport::test_support::memory_transports;
use crate::upload::test_support::{Answer, TestServer};

/// A time limit long enough for a server on this machine.
const SOON: Duration = Duration::from_secs(20);

/// One player's game: its rig, the service it sends to and its settings
/// file.
struct Player {
    rig: Rig,
    server: TestServer,
    path: PathBuf,
}

impl Player {
    /// A game on `network` whose player is called `name` and answered the
    /// prompt before: "Share matches" if `shares`, else "No thanks".
    fn new(network: &MemoryNetwork, test: &str, name: &str, shares: bool) -> Player {
        let mut settings = Settings::default();
        settings.network.display_name = name.to_string();
        settings.network.share_asked = true;
        settings.network.share_matches = shares;
        let path = temp_folder(&format!("{test}-{name}")).join("settings.toml");
        let log = Arc::new(Recording::default());
        let server = TestServer::start(vec![Answer::Status(201)]);
        let mut rig = Rig::with_transports(
            log,
            Some(path.clone()),
            settings,
            false,
            memory_transports(network),
        );
        rig.core.set_feedback_service(server.service(SOON));
        Player { rig, server, path }
    }

    /// The Settings screen's Apply with Share matches on or off.
    fn apply_share_matches(&mut self, shares: bool) {
        let mut staged = self.rig.core.settings().clone();
        staged.network.share_matches = shares;
        self.rig
            .core
            .request(AppRequest::ApplySettings(Box::new(staged)));
    }

    /// The copies this game's service received, once the upload that is on
    /// its way has ended.
    fn sent(&mut self) -> Vec<MatchFile> {
        self.rig.core.wait_for_match_upload();
        self.rig.frames(2);
        self.server
            .requests()
            .iter()
            .map(|request| decode_match_file(&request.file()).expect("a match file"))
            .collect()
    }

    /// Which seats of the lobby on screen share, in slot order.
    fn lobby_shares(&self) -> Vec<bool> {
        match &self.rig.core.session.view().place {
            session::view::Place::Lobby(lobby) => {
                lobby.lobby.seats.iter().map(|seat| seat.shares).collect()
            }
            _ => panic!("not in the lobby"),
        }
    }
}

/// The names a copy holds, in slot order.
fn names(copy: &MatchFile) -> Vec<&str> {
    copy.seats.iter().map(|seat| seat.name.as_str()).collect()
}

/// Runs frames on both games until `done` holds.
fn until(host: &mut Player, joiner: &mut Player, done: impl Fn(&Rig, &Rig) -> bool) {
    for _ in 0..40_000 {
        if done(&host.rig, &joiner.rig) {
            return;
        }
        host.rig.frame();
        joiner.rig.frame();
    }
    panic!(
        "not reached: the host is in the {}, the joiner in the {}",
        host.rig.place(),
        joiner.rig.place()
    );
}

/// The host hosts, the joiner joins, and both are in the lobby.
fn meet(host: &mut Player, joiner: &mut Player) {
    host.rig.host_match();
    let invite = host.rig.copy_invite();
    joiner.rig.join_from_clipboard(&invite);
    run_both(&mut host.rig, &mut joiner.rig, |host, joiner| {
        joiner.place() == "lobby" && host.place() == "lobby"
    });
    host.rig.frames(2);
    joiner.rig.frames(2);
}

/// From the lobby into Build 1 on both games.
fn start(host: &mut Player, joiner: &mut Player) {
    joiner.rig.activate("Ready");
    host.rig.activate("Ready");
    until(host, joiner, |host, _| {
        host.control("Start match")
            .is_some_and(|control| !control.disabled)
    });
    host.rig.activate("Start match");
    until(host, joiner, |host, joiner| {
        host.place() == "build" && joiner.place() == "build"
    });
    host.rig.frames(2);
    joiner.rig.frames(2);
}

/// From the lobby through round 1 to its Result screen on both games: the
/// battle counted.
fn play_round_one(host: &mut Player, joiner: &mut Player) {
    if host.rig.place() == "lobby" {
        start(host, joiner);
    }
    for player in [&mut *host, &mut *joiner] {
        assert_eq!(
            player.rig.press("Enter", egui::Key::Enter, true),
            KeyRoute::Before(Action::BuildLockIn)
        );
    }
    until(host, joiner, |host, joiner| {
        host.place() == "result" && joiner.place() == "result"
    });
}

/// The host leaves the match from the Result screen of round 1, which ends
/// it for both: the host is back at the menu, where its file is written,
/// and the joiner is on Game over.
fn host_leaves(host: &mut Player, joiner: &mut Player) {
    let _ = host.rig.press("Escape", egui::Key::Escape, false);
    host.rig.frames(2);
    host.rig.activate("Leave match");
    host.rig.wait_for("Cancel");
    host.rig.activate("Leave match");
    until(host, joiner, |host, joiner| {
        host.place() == "menu" && joiner.place() == "game over"
    });
    host.rig.frames(3);
    joiner.rig.frames(3);
}

/// The joiner leaves the match from the Result screen of round 1: its file
/// is written as it goes back to the menu, once the host has said so, and
/// the host is on Game over.
fn joiner_leaves(host: &mut Player, joiner: &mut Player) {
    let _ = joiner.rig.press("Escape", egui::Key::Escape, false);
    joiner.rig.frames(2);
    joiner.rig.activate("Leave match");
    joiner.rig.wait_for("Cancel");
    joiner.rig.activate("Leave match");
    until(host, joiner, |host, joiner| {
        joiner.place() == "menu" && host.place() == "game over"
    });
    host.rig.frames(3);
    joiner.rig.frames(3);
}

fn clean_up(host: &Player, joiner: &Player) {
    remove_folder_of(&host.path);
    remove_folder_of(&joiner.path);
}

/// AC155: both players share. Each seat of the lobby says so on both
/// games, and each game's copy holds both names: the host's, written after
/// the host left the match, and the joiner's, written at Game over.
#[test]
fn ac155_the_copies_of_two_sharing_players_hold_both_names() {
    let network = MemoryNetwork::new(31);
    let mut host = Player::new(&network, "agreed-both", "Kestrel", true);
    let mut joiner = Player::new(&network, "agreed-both", "Halcyon", true);
    meet(&mut host, &mut joiner);
    assert_eq!(host.lobby_shares(), [true, true]);
    assert_eq!(joiner.lobby_shares(), [true, true]);
    play_round_one(&mut host, &mut joiner);
    let match_id = host.rig.match_id();
    host_leaves(&mut host, &mut joiner);

    for player in [&mut host, &mut joiner] {
        let sent = player.sent();
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].match_id, match_id);
        assert_ne!(sent[0].outcome, MatchOutcome::NotFinished);
        assert_eq!(names(&sent[0]), ["Kestrel", "Halcyon"]);
    }
    clean_up(&host, &joiner);
}

/// AC155: the same when the joiner is the one who leaves: its file is
/// written in the update that takes it back to the menu, with the names
/// the match said with it.
#[test]
fn ac155_the_copy_of_a_joiner_who_leaves_holds_both_names() {
    let network = MemoryNetwork::new(35);
    let mut host = Player::new(&network, "agreed-joiner-leaves", "Kestrel", true);
    let mut joiner = Player::new(&network, "agreed-joiner-leaves", "Halcyon", true);
    meet(&mut host, &mut joiner);
    play_round_one(&mut host, &mut joiner);
    joiner_leaves(&mut host, &mut joiner);
    for player in [&mut host, &mut joiner] {
        let sent = player.sent();
        assert_eq!(sent.len(), 1);
        assert_eq!(names(&sent[0]), ["Kestrel", "Halcyon"]);
    }
    clean_up(&host, &joiner);
}

/// AC155 (A273): the joiner said "No thanks". The host's copy holds the
/// host's name alone, and the joiner's game sends nothing; and the other
/// way round.
#[test]
fn ac155_the_name_of_a_player_who_has_not_agreed_is_in_no_copy() {
    for (host_shares, joiner_shares) in [(true, false), (false, true)] {
        let network = MemoryNetwork::new(32);
        let test = format!("agreed-one-{host_shares}");
        let mut host = Player::new(&network, &test, "Kestrel", host_shares);
        let mut joiner = Player::new(&network, &test, "Halcyon", joiner_shares);
        meet(&mut host, &mut joiner);
        assert_eq!(host.lobby_shares(), [host_shares, joiner_shares]);
        assert_eq!(joiner.lobby_shares(), [host_shares, joiner_shares]);
        play_round_one(&mut host, &mut joiner);
        host_leaves(&mut host, &mut joiner);

        let (sharer, other, kept) = if host_shares {
            (&mut host, &mut joiner, ["Kestrel", ""])
        } else {
            (&mut joiner, &mut host, ["", "Halcyon"])
        };
        let sent = sharer.sent();
        assert_eq!(sent.len(), 1, "{host_shares}");
        assert_eq!(names(&sent[0]), kept);
        assert_eq!(other.sent().len(), 0, "{host_shares}");
        clean_up(&host, &joiner);
    }
}

/// AC155 (R22.12): a choice changed on the Settings screen in the lobby
/// and during the match is the one the other game's copy goes by. The
/// joiner agrees in the lobby and takes it back during the match: the
/// host's copy holds the host's name alone. The host, who had said no,
/// agrees during the match and sends; the joiner, who shares no longer,
/// sends nothing.
#[test]
fn ac155_a_choice_changed_in_the_lobby_and_in_the_match_counts() {
    let network = MemoryNetwork::new(33);
    let mut host = Player::new(&network, "agreed-changed", "Kestrel", false);
    let mut joiner = Player::new(&network, "agreed-changed", "Halcyon", false);
    meet(&mut host, &mut joiner);
    assert_eq!(host.lobby_shares(), [false, false]);

    joiner.apply_share_matches(true);
    until(&mut host, &mut joiner, |host, _| {
        matches!(
            &host.core.session.view().place,
            session::view::Place::Lobby(lobby) if lobby.lobby.seats[1].shares
        )
    });
    joiner.rig.frames(2);
    assert_eq!(joiner.lobby_shares(), [false, true]);

    play_round_one(&mut host, &mut joiner);
    host.apply_share_matches(true);
    joiner.apply_share_matches(false);
    for _ in 0..10 {
        host.rig.frame();
        joiner.rig.frame();
    }
    host_leaves(&mut host, &mut joiner);

    let sent = host.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(names(&sent[0]), ["Kestrel", ""]);
    assert_eq!(joiner.sent().len(), 0);
    clean_up(&host, &joiner);
}

/// What a game's screen reads: its texts and its controls' labels.
fn screen(rig: &Rig) -> (Vec<String>, Vec<String>) {
    let labels = rig.labels().into_iter().map(str::to_string).collect();
    (rig.texts.clone(), labels)
}

/// AC155 (R22.12): "no screen shows a player's choice to another player":
/// the lobby, the Build screen and the Result screen of a game read the
/// same whether the other player shares or not.
#[test]
fn ac155_the_lobby_and_the_match_show_nothing_of_the_other_players_choice() {
    let screens = |other_shares: bool| {
        let network = MemoryNetwork::new(34);
        let test = format!("agreed-unseen-{other_shares}");
        let mut host = Player::new(&network, &test, "Kestrel", false);
        let mut joiner = Player::new(&network, &test, "Halcyon", other_shares);
        meet(&mut host, &mut joiner);
        assert_eq!(host.lobby_shares(), [false, other_shares]);
        let lobby = screen(&host.rig);
        start(&mut host, &mut joiner);
        let build = screen(&host.rig);
        play_round_one(&mut host, &mut joiner);
        let result = screen(&host.rig);
        clean_up(&host, &joiner);
        (lobby, build, result)
    };
    assert_eq!(screens(true), screens(false));
}
