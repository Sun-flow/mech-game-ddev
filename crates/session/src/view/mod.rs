//! The view of the match that the session shows the interface (SPECS.md
//! sections 5.1, 5.4 and 10).
//!
//! Plain data, made again each frame by [`crate::Session::view`]; it borrows
//! from the session and holds nothing a screen could change. Every field is
//! public, so a screen is built and tested against values of these types
//! without a working match (section 15.6, "Tests first"), and `game` builds
//! the same types for a replay (section 13.3).
//!
//! What a screen shows is here or follows from here: numbers of the game
//! come from the `sim` tables, the state of the match from
//! [`MatchView::state`], and everything that depends on who the local player
//! is from the `local_slot` of the lobby and match views (section 5.4, "The
//! local player").

mod boards;
mod lobby;
mod match_view;
mod online;
mod phases;
mod planning;
mod result;
mod round_robin;

#[cfg(test)]
mod tests;

pub use boards::BattleOutcome;
pub use boards::RoundBoard;
pub use boards::RoundOutcomes;
pub use lobby::LobbyView;
pub use match_view::EscapeOptions;
pub use match_view::MatchCheck;
pub use match_view::MatchView;
pub use match_view::PhaseView;
pub use match_view::PlayerView;
pub use match_view::RoundCheck;
pub use match_view::TickDigest;
pub use online::Banner;
pub use online::ChatLine;
pub use online::ChatView;
pub use online::ConnectionStatus;
pub use online::HostingState;
pub use online::JoinState;
pub use online::OnlineView;
pub use online::SyncLine;
pub use phases::BanStage;
pub use phases::BanView;
pub use phases::BattleView;
pub use phases::BuildStage;
pub use phases::BuildView;
pub use phases::RevealedBan;
pub use phases::TickFraction;
pub use planning::FieldPack;
pub use planning::PackOrigin;
pub use planning::PlanningPair;
pub use planning::PlanningPicture;
pub use result::Confirmation;
pub use result::DamageRow;
pub use result::GameOverView;
pub use result::MatchEnd;
pub use result::PackDamage;
pub use result::PlayerRoundStatistics;
pub use result::ResultClock;
pub use result::ResultView;
pub use result::RoundSpending;
pub use result::RoundStatistics;
pub use result::RoundSummary;
pub use result::StandingChange;
pub use round_robin::BoardOutcome;
pub use round_robin::BoardView;
pub use round_robin::RoundBoards;
pub use round_robin::RoundRobinView;
pub use round_robin::own_pair;

pub use crate::match_flow::OutHow;
pub use crate::match_flow::WentOut;
/// Section 16.1: whether a match on a layout is a round robin, fought on
/// one board per pair: what a screen of a match or of a replay shows
/// follows from it.
pub use crate::match_flow::is_round_robin;
/// R16.3: whether a match on a layout is played for points, with no life
/// points: what a screen shows of a match, or of a lobby's settings before
/// it, follows from it.
pub use crate::match_flow::scores_points;

/// The whole view: where the session is, and what an online session adds.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct View<'a> {
    /// Where the session is, with what it shows there.
    pub place: Place<'a>,
    /// What only an online session shows. Against the AI it is the default:
    /// nothing hosted or joined, no chat, no banner, no sync line (section
    /// 4.3).
    pub online: OnlineView<'a>,
}

/// Where the session is: the top of the state machine of section 4.1.
///
/// A match's view is much larger than the others. One `Place` is made for a
/// frame and read by reference, never kept in number, so the size costs
/// nothing and a box would only add an allocation to every frame.
#[derive(Clone, PartialEq, Eq, Debug)]
#[expect(
    clippy::large_enum_variant,
    reason = "one value a frame, read by reference"
)]
pub enum Place<'a> {
    /// No lobby and no match: the main menu (section 10.2). Hosting and
    /// joining in progress are in [`OnlineView`].
    Menu,
    /// The Lobby state.
    Lobby(LobbyView<'a>),
    /// Every state from Ban to Game over.
    Match(MatchView<'a>),
}

/// The way of playing. One lobby, one escape menu and one end screen serve
/// all of them (section 10.1); where a screen differs, it asks this.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PlayMode {
    /// An online match (section 7).
    Online,
    /// Against the AI, with no network session: no waiting, no allowance, no
    /// chat, and the escape menu pauses (section 4.3).
    AgainstAi,
    /// A match file replayed in the game (section 13.3). `session` never
    /// makes this one: `game` builds the view of a replay.
    Replay,
    /// A battle of the debug sandbox, shown "on the Battle screen's view"
    /// (section 13.7). `session` never makes this one: `game` builds the
    /// view. As in a replay there is no sync line and no chat; the speed is
    /// the sandbox's own choice, which goes up to 16x and is not a
    /// `BattleSpeed`, so the Battle screen shows no speed control here.
    Sandbox,
}
