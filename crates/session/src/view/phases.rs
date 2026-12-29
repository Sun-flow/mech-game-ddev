//! Ban, build and battle (SPECS.md sections 10.4 to 10.6).

use super::PlanningPicture;
use crate::draft::DraftShown;
use protocol::message::BattleSpeed;
use sim::{BattleState, RoundPlan, Slot, UnitId, UnitKind, Vec2};

/// The Ban state (section 10.4).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BanView<'a> {
    /// What is left of the phase's 30 s, in milliseconds. When it ends the
    /// current picks are confirmed. `None` when the build timer is No limit:
    /// the ban phase then has no timer (R4.1).
    pub timer_left_ms: Option<u32>,
    /// The local player's picks, in the order picked: at most 2 (R8.29).
    pub picks: &'a [UnitKind],
    /// Where the phase stands.
    pub stage: BanStage<'a>,
}

/// Where the ban phase stands (section 10.4, "States").
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BanStage<'a> {
    /// Choosing: a card toggles between normal and banned.
    Choosing,
    /// Confirmed: the cards are locked, waiting for the other players'
    /// picks.
    Confirmed,
    /// Revealed: every player's bans, in slot order, shown for 2 s before
    /// Build 1 opens.
    Revealed(&'a [RevealedBan]),
}

/// One revealed ban: the kind and the player who banned it.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RevealedBan {
    /// The banning player.
    pub slot: Slot,
    /// The banned kind.
    pub kind: UnitKind,
}

/// The Build and Reveal states (section 10.5).
///
/// The draft plan is a `sim` type, so the renderer is handed it as it is
/// (section 5.4, step 5). Its packs are this round's own packs; each pack's
/// ID is its `first_unit_id` (R6.20). The player's gold after the draft, what
/// can be bought and where a pack would land are answered by the functions
/// of [`crate::draft`] from this plan and the match state.
///
/// What the screen marks and labels follows from here and from the match
/// state. The packs of the plan are the ones the player can still move, and
/// carry that mark, while the stage is [`BuildStage::Planning`]; the packs of
/// the match state are locked and carry none. The label above a pack's box
/// names its kind and the round it was bought in: `round` for a pack of the
/// plan, and the pack's own `round` in the match state for an earlier one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BuildView<'a> {
    /// The round being planned: also the round in the label of every pack
    /// of the plan.
    pub round: u32,
    /// What is left of the build timer's 60 s, in milliseconds; `None` once
    /// every commitment is in, when no timer runs (section 4.1, Reveal), and
    /// always against the AI, whose build phase has no timer (section 4.3).
    pub timer_left_ms: Option<u32>,
    /// Where the phase stands.
    pub stage: BuildStage,
    /// The local player's draft plan as it stands: valid after every edit
    /// (R8.25).
    pub plan: &'a RoundPlan,
    /// Whether the player clicked Skip in the offer of reinforcement cards
    /// (R20.8), which the plan does not hold. With `plan` it makes the
    /// [`DraftShown`] the functions of [`crate::draft`] ask for.
    pub skip_clicked: bool,
    /// The sells spent on packs bought this round, which the plan does not
    /// show (R20.24); part of the draft as `skip_clicked` is.
    pub own_sold: u32,
    /// Whether Undo has a step to revert (R8.25).
    pub can_undo: bool,
    /// The packs the player can still sell this build phase (R20.24).
    pub sells_left: u32,
    /// The packs of earlier rounds the player can still move this build
    /// phase, besides those the plan moves already (R20.23).
    pub moves_left: u32,
    /// The board as the player is planning it, which the session works out
    /// when the match state or the draft changes and keeps between. `None`
    /// in a view made by hand without one: ask
    /// [`MatchView::planning`](super::MatchView::planning), which then
    /// works it out.
    pub planning: Option<&'a PlanningPicture>,
}

impl<'a> BuildView<'a> {
    /// The draft as the functions of [`crate::draft`] take it.
    pub fn draft(&self) -> DraftShown<'a> {
        DraftShown {
            plan: self.plan,
            skip_clicked: self.skip_clicked,
            own_sold: self.own_sold,
        }
    }
}

/// Where a build phase stands (sections 4.1 and 10.5).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum BuildStage {
    /// Planning: the build controls edit the draft plan.
    Planning,
    /// Locked in: every control but the camera and chat is disabled; other
    /// players' commitments are still awaited and the timer runs. No pack
    /// can be moved any more, so none is marked as movable.
    LockedIn,
    /// The Reveal state: every commitment is in and the plans are awaited.
    /// The screen is as "Locked in".
    WaitingForPlans,
}

/// The Battle state (section 10.6).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BattleView<'a> {
    /// The round.
    pub round: u32,
    /// The attempt: 0, or 1 for the replay of a round that was not verified.
    pub attempt: u8,
    /// The battle state after the latest tick. The battle clock, each
    /// player's count of living units (shown at the lower left of the arena
    /// view, not in the top bar) and each unit's card follow from it.
    pub battle: &'a BattleState,
    /// Section 6.8: where each unit stood one tick before `battle`, in
    /// ascending ID order, for blending between ticks. A unit that is not
    /// listed (it was spawned in the latest tick, or no tick has run) is
    /// drawn where it is.
    pub previous_positions: &'a [(UnitId, Vec2)],
    /// Section 6.8: the fraction of a tick that has passed in real time
    /// since `battle`.
    pub tick_fraction: TickFraction,
    /// The speed the battle is paced at: the lowest any player has chosen
    /// (R7.18). Each player's own choice is in their
    /// [`crate::view::PlayerView`].
    pub speed_in_use: BattleSpeed,
}

/// A fraction of a tick, as two whole numbers: `numerator / denominator`, at
/// least 0 and below 1. The session keeps no floats; whoever draws divides
/// (section 6.8).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct TickFraction {
    /// The real time since the latest tick, in any unit.
    pub numerator: u32,
    /// The real time one tick takes at the speed in use, in the same unit;
    /// above zero.
    pub denominator: u32,
}
