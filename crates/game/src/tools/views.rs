//! What the views `game` builds itself share (SPECS.md sections 13.3 and
//! 13.7): the players' names and the escape menu's options.

use protocol::message::{BattleSpeed, SeatKind};
use session::view::{EscapeOptions, PlayerView};
use sim::MatchState;

/// Section 13.3: "players are named "Player 1" and "Player 2"": the slot
/// number plus 1, for every slot a layout can have.
const PLAYER_NAMES: [&str; sim::Slot::COUNT] = [
    "Player 1", "Player 2", "Player 3", "Player 4", "Player 5", "Player 6", "Player 7", "Player 8",
];

/// The name shown for the player in slot `slot`.
pub fn player_name(slot: u8) -> &'static str {
    PLAYER_NAMES
        .get(usize::from(slot))
        .copied()
        .unwrap_or_default()
}

/// The players of a battle that no lobby made (the sandbox and the bench
/// scene): every player of the match state, a person each, named by slot,
/// with the team entry of their slot plus 1 (section 12.6).
pub fn duel_players(state: &MatchState, speed: BattleSpeed) -> Vec<PlayerView<'static>> {
    state
        .players
        .iter()
        .map(|player| PlayerView {
            slot: player.slot,
            team: player.team,
            kind: SeatKind::Person,
            name: player_name(player.slot.0),
            colour: player.slot.0.saturating_add(1),
            speed,
            wants_rematch: false,
            gone: false,
            points: 0,
            went_out: None,
            shares: false,
        })
        .collect()
}

/// The escape menu's options where nothing can be lost: leaving costs no
/// match, and surrendering is not refused (the command is ignored: there is
/// no match to give up).
pub fn quiet_escape() -> EscapeOptions {
    EscapeOptions {
        surrender: Ok(()),
        leaving_forfeits: false,
    }
}
