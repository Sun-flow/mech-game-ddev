//! Round result and game over (SPECS.md sections 7.5, 10.7 and 10.8).
//!
//! Neither screen says that a result was verified, and neither shows a
//! result code: the status and the result code of every round are in the
//! log and, for the debug overlay, in [`crate::view::MatchView`] (section
//! 13.7). A round or a match that could not be verified still says so here
//! (HR3).

use protocol::event::{LpChange, Placing, PointsChange};
use protocol::match_file::{AttemptStatus, FileEndReason, MatchOutcome, OutReason};
use sim::{BattleState, PackId, RoundOutcome, RoundResult, Slot, TeamId, UnitKind};

/// The Result state (section 10.7).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ResultView<'a> {
    /// The round.
    pub round: u32,
    /// The attempt. On attempt 1 a result that is not verified ends the
    /// match (R7.12).
    pub attempt: u8,
    /// The final state of the battle, which stays visible around the panel.
    pub battle: &'a BattleState,
    /// The round result this client computed from its own final state
    /// (R8.16): the outcome, the winning team, and what each player loses.
    /// A client never takes it from another (HR3).
    pub result: &'a RoundResult,
    /// Each player's life points before the round and as they stand now, in
    /// slot order. They differ only once the changes are applied: when the
    /// round is verified, or against the AI when the battle ends (section
    /// 7.5). Until then, and when the round does not count, `after` equals
    /// `before`, and the pending change is in `result`. Empty in a
    /// free-for-all, where no player has life points and `result` holds no
    /// losses (R16.3).
    pub lp: &'a [LpChange],
    /// In a free-for-all, each player's points before the round and as they
    /// stand now, in slot order, a player who is out included (R16.3). As
    /// with `lp`, they differ only once the round counts. `None` in every
    /// other match.
    pub points: Option<&'a [PointsChange]>,
    /// The status line (UI6, HR3).
    pub confirmation: Confirmation,
    /// "Damage this round" (UI10): the rows of the bar chart, ranked by the
    /// damage each kind dealt in the round, highest first; on a tie the
    /// lower slot first, then the order of section 12.1. While the status is
    /// being checked these are the rows this client computed from its own
    /// final state. `None` when the round is not verified or not confirmed:
    /// those statistics are discarded and the chart is not shown.
    pub damage: Option<&'a [DamageRow]>,
    /// "Spent this round" (R18.13, section 10.7): what the plan of the
    /// round cost each player who planned in it, in slot order. A player
    /// who was out when the battle started made no plan and has no entry.
    /// A player's entry is the same in every state of the status line and
    /// on every attempt, "since the plan was bought whether or not the
    /// round counts"; a player who leaves between an attempt that was not
    /// verified and its replay is out when the second battle starts, and
    /// has no entry on that attempt.
    pub spent: &'a [RoundSpending],
    /// The screen's clock (R7.22).
    pub clock: ResultClock,
}

/// How one player's standing changes in a round: life points, or points in
/// a free-for-all (R16.3). One line of the Result screen's panel, in every
/// mode (sections 10.7 and 16.8).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct StandingChange {
    /// The player.
    pub player: Slot,
    /// Where the player stood before the round.
    pub before: i64,
    /// The change this client computed from its own final state: the life
    /// points lost, zero or negative (R8.16), or the points gained, zero or
    /// positive (R16.3). It is applied only once the round counts.
    pub computed: i64,
    /// Where the player stands now: `before` until the round counts.
    pub after: i64,
}

impl ResultView<'_> {
    /// Whether the round is scored in points (R16.3), not life points.
    pub fn scores_points(&self) -> bool {
        self.points.is_some()
    }

    /// Each player's change of standing, in slot order: of points in a
    /// free-for-all, of life points in every other match. The Result
    /// screen's lines are made from these.
    pub fn standing_changes(&self) -> Vec<StandingChange> {
        match self.points {
            Some(points) => {
                let gains = crate::match_flow::points_gained(self.battle);
                points
                    .iter()
                    .map(|change| StandingChange {
                        player: change.player,
                        before: i64::from(change.before),
                        computed: gains
                            .iter()
                            .find(|gain| gain.player == change.player)
                            .map_or(0, |gain| i64::from(gain.points)),
                        after: i64::from(change.after),
                    })
                    .collect()
            }
            None => self
                .lp
                .iter()
                .map(|change| StandingChange {
                    player: change.player,
                    before: i64::from(change.before),
                    computed: -i64::from(self.lp_loss(change.player)),
                    after: i64::from(change.after),
                })
                .collect(),
        }
    }

    /// The life points the round's result takes from the player in `slot`
    /// (R8.16); 0 for a player the result does not name.
    pub fn lp_loss(&self, slot: Slot) -> i32 {
        self.result
            .lp_losses
            .iter()
            .find(|loss| loss.slot == slot)
            .map_or(0, |loss| loss.loss)
    }
}

/// The states of the status line of the Result screen (section 10.7, HR3).
/// A round that was verified shows nothing; not verified and not confirmed
/// each carry a warning icon and a sentence (R11.4).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Confirmation {
    /// A `last` digest is still awaited from a player who is not gone:
    /// "Checking with the other player...".
    Checking,
    /// Every digest of every other player equals the local one (section
    /// 7.5). The status line is empty.
    Verified,
    /// A digest differed or had no counterpart (R7.12). The round does not
    /// count.
    NotVerified,
    /// Another player was gone before their `last` digest arrived (R7.13).
    NotConfirmed,
    /// Against the AI there is nobody to compare with (section 4.3). The
    /// status line is empty, as for a verified round.
    ComputedLocally,
}

/// "Spent this round" (R18.13): the costs of one player's plan of one round
/// (R8.22): "its packs, its techs, a level of a tech counting as a tech, and
/// its pack levels".
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RoundSpending {
    /// The player.
    pub slot: Slot,
    /// The cost of the packs the plan placed.
    pub units: u32,
    /// The cost of the techs the plan bought, each at the cost it had when
    /// bought (R8.22 step 4).
    pub techs: u32,
    /// The cost of the pack levels the plan bought (R17.10).
    pub levels: u32,
    /// The cost of the card the plan took (section 20.10).
    pub cards: u32,
    /// The gold skips and cards gave the player since the battle of the
    /// round before started (P71.15).
    pub from_cards: u32,
}

/// One row of "Damage this round" (UI10): the damage the units of one kind
/// of one player dealt in one round, pack by pack. There is a row for each
/// kind each player fielded in the battle, also when it dealt no damage.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct DamageRow {
    /// The owner, whose swatch the row shows and whose colour and pattern
    /// fill the bar.
    pub owner: Slot,
    /// The kind, whose shape and name the row shows.
    pub kind: UnitKind,
    /// One segment of the bar per pack of that kind the owner fielded, in
    /// purchase order; never empty. The segment at index `k - 1` is the one
    /// that reads "Pack k: N".
    pub packs: Vec<PackDamage>,
}

impl DamageRow {
    /// The damage the kind dealt: the number beside the bar, and what the
    /// rows are ranked by. A raw `Fx` sum, as every part of it.
    pub fn total(&self) -> i64 {
        self.packs.iter().map(|part| part.damage_dealt).sum()
    }
}

/// One segment of a [`DamageRow`]: the statistics of one pack in the round
/// (section 8.8, UN15): units spawned by Scavenge count towards the pack of
/// the Chaff that spawned them. The rows are ranked by the damage dealt;
/// the measure switch of the screens shows the other two (R18.14).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PackDamage {
    /// The pack.
    pub pack: PackId,
    /// The damage its units dealt in the round, as a raw `Fx` sum (section
    /// 8.8, UN15): units spawned by Scavenge count towards the pack of the
    /// Chaff that spawned them, and those of Chaff Bay towards the pack of
    /// the Sentinel that left them.
    pub damage_dealt: i64,
    /// The damage its units soaked in the round, as a raw `Fx` sum.
    pub damage_soaked: i64,
    /// The kills its units made in the round.
    pub kills: u32,
}

/// The clock of the Result screen (R7.22).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ResultClock {
    /// The status is not final: the countdown has not started and Continue
    /// is disabled.
    NotStarted,
    /// The countdown runs.
    Running {
        /// What is left of the 10 s, in milliseconds.
        left_ms: u32,
    },
    /// The screen is done and the host's next phase is awaited: "Waiting for
    /// the host...".
    WaitingForHost,
}

/// The Game over state (section 10.8).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct GameOverView<'a> {
    /// How the match ended.
    pub end: MatchEnd,
    /// The rounds that reached a battle, in order, for the table of rounds.
    /// Only when some round was not verified or not confirmed does the
    /// screen add a line, with a warning icon, that names those rounds; when
    /// every round was verified it says nothing about it.
    pub rounds: &'a [RoundSummary],
    /// The match statistics (UI11): one entry per round that reached a
    /// battle, in order. The session keeps them for as long as the match
    /// lasts.
    pub statistics: &'a [RoundStatistics],
    /// Whether Rematch is available: not once a player is gone (R7.16).
    pub rematch_available: bool,
    /// R16.11: every player's place, in place order, players who share a
    /// place in slot order: the placings table at the top of the screen
    /// (section 16.7).
    pub placings: &'a [Placing],
}

/// One round of the match statistics (UI11): what the three charts of the
/// Game over screen show in that round's column. A round that was replayed
/// has one entry, for its last attempt.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct RoundStatistics {
    /// The round.
    pub round: u32,
    /// The players of the match, in slot order, as they stood at the start
    /// of the round's battle: the points of the "Army value" chart and the
    /// bars of "Spending". They follow from the plans, so they are present
    /// for a round that did not count too: "Spending" has its bar there,
    /// and the army value chart shows a gap (section 10.8), which is the
    /// screen's choice, made from [`RoundStatistics::damage`] being `None`.
    pub players: Vec<PlayerRoundStatistics>,
    /// "Damage by unit kind": the damage each kind of each player dealt and
    /// soaked in the round, and its kills, as the rows of that round's
    /// damage chart (UI10); a kind's damage dealt is its row's
    /// [`DamageRow::total`]. `None` for a round that did
    /// not count (not verified or not confirmed): it has no statistics and
    /// shows as a gap.
    pub damage: Option<Vec<DamageRow>>,
}

impl RoundStatistics {
    /// The entry of the player in `slot`, if the round holds them.
    pub fn of(&self, slot: Slot) -> Option<&PlayerRoundStatistics> {
        self.players.iter().find(|point| point.slot == slot)
    }
}

/// One player's point of the "Army value" chart and bar of "Spending" in
/// one round (UI11): the player's spending up to that round, "three sums
/// over the plans of the rounds so far, that round's included" (R18.12).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PlayerRoundStatistics {
    /// The player.
    pub slot: Slot,
    /// The player's army value (R8.26) at the start of the round's battle:
    /// the summed cost of every pack the player has.
    pub army_value: u32,
    /// **Units**: the gold the player has spent on packs up to and
    /// including that round: "the price of every pack bought, that of a
    /// pack sold in a later round included, so it is more than the army
    /// value once a pack was sold".
    pub unit_gold: u32,
    /// **Techs**: the gold the player has spent on techs up to and
    /// including that round: "the cost of every tech purchase, a level of
    /// a tech counting as a purchase, each at the cost it had when bought".
    pub tech_gold: u32,
    /// **Levels**: the gold the player has spent on pack levels up to and
    /// including that round: "the cost of every pack level" (R17.10).
    pub level_gold: u32,
    /// **Reinforcements**: the gold the player has spent on cards up to and
    /// including that round (section 20.10).
    pub card_gold: u32,
    /// The gold skips and cards have given the player up to the start of
    /// the round's battle (section 20.10; P71.15).
    pub gold_from_cards: u32,
}

/// How a match ended: field 9 of the match file (section 13.3), which is the
/// same on every client. Who won "for me" is worked out by the interface
/// from the local slot.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MatchEnd {
    /// Won, a draw, or could not be verified.
    pub outcome: MatchOutcome,
    /// The winning team, when a team won.
    pub winner_team: Option<TeamId>,
    /// Life points, a surrender, a forfeit, both out, or both plans invalid;
    /// none when the results could not be verified.
    pub reason: FileEndReason,
    /// The player who surrendered or forfeited.
    pub out_slot: Option<Slot>,
    /// Why that player forfeited: left, connection lost, overdue, protocol
    /// error or invalid plan; none for a surrender.
    pub out_reason: OutReason,
    /// The round in which the match ended: "... reached 0 LP in round n".
    pub round: u32,
}

/// One row of the Game over screen's table of rounds.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RoundSummary {
    /// The round.
    pub round: u32,
    /// How its last battle ended on this client; `None` when it did not
    /// finish.
    pub outcome: Option<RoundOutcome>,
    /// The team that won the round, when one did.
    pub winner_team: Option<TeamId>,
    /// The status of the round's last attempt: verified, not verified, not
    /// confirmed or not finished. Against the AI a finished battle is
    /// verified (section 4.3). The screen names the rounds that are not
    /// verified or not confirmed, and shows nothing for a verified one.
    pub status: AttemptStatus,
}
