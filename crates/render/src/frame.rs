//! What the renderer is handed each frame (SPECS.md section 5.4, step 5).
//!
//! Plain data: this file has no behaviour. Everything about the match in it
//! is a `sim` value, so this crate does not know `session`: `game` copies
//! the references out of the session's view, and builds the same input for
//! a replay, the sandbox and the bench scene. Nothing here says which player
//! is the local one; where the picture depends on it (whose deploy zone is
//! outlined, whose draft is drawn), `game` names the slot.

use camera::{Camera, ViewRect};
use settings::InterfaceSettings;

use crate::look::Rgb;
use sim::{
    BattleEvent, BattleState, FirstTarget, Fx, LayoutId, MatchState, PackId, PlayerState,
    RoundPlan, Slot, TeamId, UnitId, Vec2, WallLayoutId,
};

/// Everything one frame of the world is drawn from.
#[derive(Clone, PartialEq, Debug)]
pub struct FrameInput<'a> {
    /// The camera (section 10.12). Its current values are what is drawn.
    pub camera: &'a Camera,
    /// The arena view: the rectangle of the window that the screen's docked
    /// panels leave free, in logical pixels, as `ui` reports it. The world
    /// is drawn inside it, with the camera's focus point at its centre.
    pub view: ViewRect,
    /// Physical pixels per logical pixel: the operating system's scale
    /// factor. Sizes the spec gives in pixels (a line one pixel wide, a
    /// health bar at least 3 pixels high) are physical pixels.
    pub scale_factor: f32,
    /// The Interface page of the client settings: reduced motion, team
    /// patterns, health bars (sections 10.6, 11 and 12.11). A setting never
    /// changes the simulation (ST5).
    pub settings: &'a InterfaceSettings,
    /// The time since the program started, in milliseconds, from the clock
    /// `game` reads: marks that last a set time (a splash ring, a death
    /// mark, a hit flash) are timed by it.
    pub now_ms: u64,
    /// The world to draw; `None` on a screen that shows no arena.
    pub world: Option<World<'a>>,
    /// The debug views that are switched on (section 13.7).
    pub debug: DebugViews,
}

/// The arena and what is in it.
#[derive(Clone, PartialEq, Debug)]
pub struct World<'a> {
    /// The layout: the arena's size, its centre line and the deploy zones
    /// (section 12.5).
    pub layout: LayoutId,
    /// The wall layout in use, or none.
    pub wall_layout: WallLayoutId,
    /// Per slot, the team entry 1 to 8 of section 12.6 that slot's units and
    /// projectiles are drawn with; 0 for a slot with no player.
    pub team_entries: [u8; Slot::COUNT],
    /// The slot whose deploy zone is outlined (section 10.5), if any.
    pub outlined_zone: Option<Slot>,
    /// What is in the arena.
    pub scene: Scene<'a>,
}

/// What is in the arena: packs being planned, or a battle.
#[derive(Clone, PartialEq, Debug)]
pub enum Scene<'a> {
    /// The Build screen (section 10.5).
    Planning(PlanningScene<'a>),
    /// The Battle screen, and the final state behind the Result screen
    /// (sections 10.6 and 10.7).
    Battle(BattleScene<'a>),
}

/// The arena of the Build screen (section 10.5).
///
/// The label above each pack's box (its name and the round it was bought) is
/// text, which `ui` draws; nothing of it is here.
#[derive(Clone, PartialEq, Debug)]
pub struct PlanningScene<'a> {
    /// The match state: every player's packs from earlier rounds, and their
    /// techs. Those packs are locked and carry no mark at all.
    pub match_state: &'a MatchState,
    /// The player whose draft plan is drawn.
    pub owner: Slot,
    /// That player's draft plan: this round's own packs. A pack's ID is its
    /// `first_unit_id` (R6.20).
    pub draft: &'a RoundPlan,
    /// That player as the whole draft leaves them (section 20.10, "The
    /// board as the draft leaves it"): whoever makes the scene works it out
    /// when the match state or the draft changes, not the renderer on each
    /// frame. `None` for an owner with no seat.
    pub owner_after: Option<&'a PlayerState>,
    /// R17.16: the first targets of the units of the field with the draft
    /// in it, in ascending unit ID, worked out by whoever makes the scene,
    /// as `owner_after` is. On a round robin's board they are those of the
    /// board's battle (R16.6).
    pub first_targets: &'a [FirstTarget],
    /// Whether the packs of the draft can still be moved: while the player
    /// plans, and no longer once the plan is locked in. While they can, each
    /// is marked by an outline around its box and a tint on the ground
    /// inside it, both in [`PlanningColours::movable`]; otherwise they are
    /// drawn like locked packs, without a mark. The presence of the mark,
    /// not its colour, tells the two apart (R11.4).
    pub draft_movable: bool,
    /// The selected packs, each shown by corner brackets around its box in
    /// [`PlanningColours::selection`]: any pack on the field can be
    /// selected. Each selected pack also draws its focus lines (section
    /// 10.5, UI17): arrowed, dashed lines in the same colour to the enemy
    /// packs its units target first (R17.16).
    pub selection: &'a [PackId],
    /// The packs whose units show their range, each with its units' attack
    /// range and minimum range, techs counted: every selected pack and the
    /// pack under the pointer (section 10.5, A128). The range circles are
    /// dashed, in the light marks colour; a minimum range above 0 is a
    /// see-through area outlined in the minimum range colour. Where those of
    /// one pack overlap only their outer edge is drawn. They follow a
    /// dragged pack.
    pub ranges: &'a [(PackId, Fx, Fx)],
    /// In a round robin, the board the field shows (section 16.8); `None`
    /// in every other mode.
    pub board: Option<PlanningBoard>,
    /// The packs being dragged with the mouse, while a drag is under way.
    pub drag: Option<Drag<'a>>,
    /// The beacon being drawn, beside the one the draft holds (section
    /// 20.10).
    pub beacon: Option<BeaconPreview>,
    /// Whether the grid is shown: lines every 10.
    pub grid: bool,
    /// The interface colours this scene is drawn with.
    pub colours: PlanningColours,
}

/// A round robin's board as the Build screen shows it (section 16.8): the
/// local player's own board in their planning frame. The scene's match
/// state holds the pair's two players, the opponent's packs each with its
/// centre turned a half turn about the arena's centre.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PlanningBoard {
    /// The other player of the pair, or the player a copy is of. Each unit
    /// of their packs is drawn where R16.6 places it, seen in the planning
    /// frame: turned about the arena's centre from where its plan put it.
    pub opponent: Slot,
    /// Whether the local player takes board seat 1, whose army R16.6 turns
    /// in the battle: the board is then the planning frame turned a half
    /// turn.
    pub local_seat_1: bool,
}

/// The three colours of the interface's theme that the Build screen's world
/// is drawn with (sections 10.5 and 12.12, Q212). They are roles of the `ui`
/// theme, not world colours of the look table, so `game` hands them in each
/// frame and each is said once, in the theme.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PlanningColours {
    /// The success colour: the outline and the ground tint of a pack that
    /// can still be moved.
    pub movable: Rgb,
    /// The warning colour: packs dragged over an invalid spot.
    pub invalid: Rgb,
    /// The focus ring colour: the corner brackets of the selection, as the
    /// mockups draw them (Q212).
    pub selection: Rgb,
}

/// A beacon that the player is drawing (section 20.10; R20.25): the points
/// set so far and the one that follows the pointer, the last of them.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BeaconPreview {
    /// The circle's centre.
    pub centre: Vec2,
    /// The bend, once the centre is set.
    pub bend: Option<Vec2>,
    /// The end, once the bend is set.
    pub end: Option<Vec2>,
    /// Whether the last of the points could be set where it is. Where it
    /// could not, its leg is drawn in [`PlanningColours::invalid`], with a
    /// cross at the point.
    pub valid: bool,
}

/// Placed packs of the draft that are being dragged and have not moved yet
/// (section 10.5, "Move"): they are drawn at their place plus the offset.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Drag<'a> {
    /// The packs that move together.
    pub packs: &'a [PackId],
    /// The offset so far, in world units.
    pub delta: Vec2,
    /// Whether the move would be accepted. If not, the dragged packs are
    /// drawn in [`PlanningColours::invalid`], outline and units, and each
    /// carries a cross, so the state does not rest on colour (A93, R11.4).
    /// No sentence says why.
    pub valid: bool,
}

/// The arena of a battle (sections 6.8 and 10.6).
#[derive(Clone, PartialEq, Debug)]
pub struct BattleScene<'a> {
    /// The battle state after the latest tick.
    pub state: &'a BattleState,
    /// Section 6.8: where each unit stood one tick before `state`, in
    /// ascending ID order. A unit that is not listed is drawn where it is.
    pub previous_positions: &'a [(UnitId, Vec2)],
    /// Section 6.8: the fraction of a tick that has passed in real time
    /// since `state`, from 0 up to but not including 1. Each unit is drawn
    /// between its two positions blended by it, in floats, outside `sim`.
    pub tick_fraction: f32,
    /// R6.6: the presentation events of the ticks run since the previous
    /// frame, in order: where a splash landed, where a unit died, which unit
    /// was hit.
    pub events: &'a [BattleEvent],
    /// The units whose cards show: about each living one a dashed circle
    /// at its attack range is drawn, in the light marks colour, and its
    /// minimum range, if above 0, as a see-through disc outlined in the
    /// minimum range colour (section 10.6, A128).
    pub carded_units: &'a [UnitId],
}

/// The views of the debug panel (section 13.7). All are off by default.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct DebugViews {
    /// The distance field of a chosen team, as shaded cells.
    pub distance_field: Option<TeamId>,
    /// The uniform grid.
    pub uniform_grid: bool,
    /// Unit IDs. Section 5.1 gives the debug views to this crate, which has
    /// no text: an ID is digits only, so the world's drawing writes it with
    /// ten digit shapes of its own. `ui` holds only the check box.
    pub unit_ids: bool,
    /// Targets: a line from each unit to its target.
    pub targets: bool,
    /// Hit discs.
    pub hit_discs: bool,
}
