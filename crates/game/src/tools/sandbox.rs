//! The sandbox's battle (SPECS.md section 13.7): Run places the packs of the
//! setup with the AI's placement rule (R8.34) from one generator seeded with
//! the seed, side 0 first, then side 1, kinds in the order of section 12.1,
//! leaving out a pack for which the rule finds no place; it applies every
//! checked tech in the order of section 12.3, without gold or the limits of
//! R8.22; and it creates the battle with the seed as round seed. `game`
//! shows it through a view it builds itself, with `PlayMode::Sandbox`.

use protocol::MatchId;
use protocol::message::BattleSpeed;
use session::view::{BattleView, MatchView, PhaseView, Place, PlayMode, View};
use sim::data::{layout, pack, techs_for};
use sim::rules::{MatchState, OwnedTech, PlacedPack, PlannedPack, check_placement, new_match};
use sim::state::create_battle;
use sim::{
    BattleEvent, BattleState, Fx, LayoutId, Rect, Rng, Slot, UnitId, UnitKind, Vec2, WallLayoutId,
};
use ui::debug::{SandboxSetup, SandboxSide, SandboxSpeed};

use super::runner::Runner;
use super::views::{duel_players, quiet_escape};

#[cfg(test)]
mod tests;

/// Section 13.7: "here up to 32 ticks may run per frame".
pub const MOST_TICKS_PER_FRAME: u32 = 32;

/// Section 13.7: "a count from 0 to 10 for each pack kind".
pub const MOST_PACKS_OF_A_KIND: u8 = 10;

/// R8.34: the random positions tried before the scan.
const RANDOM_TRIES: usize = 20;

/// R8.34: a random x lies within 50 of the middle of the zone.
const X_SPREAD: i64 = 50;

/// R8.34: the step of the scan, in x and in y.
const SCAN_STEP: usize = 10;

/// The layout of the sandbox: the two sides of a duel.
const SANDBOX_LAYOUT: LayoutId = LayoutId::Duel;

/// The round the sandbox's packs carry: the battle of a first round.
const SANDBOX_ROUND: u32 = 1;

/// Section 13.7, Run: the match state the setup gives and the battle created
/// from it. A pure function of the setup.
pub fn build_battle(setup: &SandboxSetup) -> (MatchState, BattleState) {
    let walls = if layout(SANDBOX_LAYOUT).allows_walls(setup.wall_layout) {
        setup.wall_layout
    } else {
        WallLayoutId::NONE
    };
    let mut state = new_match(SANDBOX_LAYOUT, walls);
    state.round = SANDBOX_ROUND;
    let mut rng = Rng::from_seed(setup.seed);
    for (index, side) in setup.sides.iter().enumerate() {
        let slot = Slot(u8::try_from(index).unwrap_or(u8::MAX));
        let planned = place_side(&state, slot, side, &mut rng);
        let techs = checked_techs(side);
        if let Some(player) = state.player_mut(slot) {
            player.next_unit_counter = next_counter(&planned, player.next_unit_counter);
            player.packs = planned
                .iter()
                .filter_map(|planned| {
                    Some(PlacedPack {
                        kind: UnitKind::from_number(planned.kind)?,
                        centre: planned.centre,
                        rotated: planned.rotated,
                        first_unit_id: planned.first_unit_id,
                        round: SANDBOX_ROUND,
                        level: 1,
                        xp: 0,
                    })
                })
                .collect();
            player.techs = techs;
        }
    }
    let battle = create_battle(&state, setup.seed);
    (state, battle)
}

/// The packs of one side, in the order of section 12.1, each placed by
/// R8.34 against the packs placed before it; a pack with no place is left
/// out. Each takes the next free unit counter (R8.22).
fn place_side(
    state: &MatchState,
    slot: Slot,
    side: &SandboxSide,
    rng: &mut Rng,
) -> Vec<PlannedPack> {
    let mut planned: Vec<PlannedPack> = Vec::new();
    let mut counter = state
        .player(slot)
        .map_or(1, |player| player.next_unit_counter);
    for kind in UnitKind::ALL {
        let count = side
            .packs
            .get(kind as usize)
            .copied()
            .unwrap_or(0)
            .min(MOST_PACKS_OF_A_KIND);
        for _ in 0..count {
            let Some(centre) = find_position(state, slot, &planned, kind, rng) else {
                continue;
            };
            planned.push(PlannedPack {
                kind: kind as u8,
                centre,
                rotated: false,
                first_unit_id: UnitId::from_parts(slot, counter),
            });
            counter = counter.saturating_add(pack(kind).size);
        }
    }
    planned
}

/// The unit counter after the packs of `planned`.
fn next_counter(planned: &[PlannedPack], first: u32) -> u32 {
    planned
        .iter()
        .filter_map(|planned| UnitKind::from_number(planned.kind))
        .fold(first, |counter, kind| {
            counter.saturating_add(pack(kind).size)
        })
}

/// Every checked tech of the side, kinds in the order of section 12.1 and
/// each kind's techs in the order of section 12.3, each once: the sandbox
/// checks a tech or leaves it. A level for a tech the kind cannot have is
/// not a tech of that kind and is ignored.
fn checked_techs(side: &SandboxSide) -> Vec<OwnedTech> {
    let mut techs = Vec::new();
    for kind in UnitKind::ALL {
        let Some(levels) = side.techs.get(kind as usize) else {
            continue;
        };
        for &tech in techs_for(kind) {
            if levels.has(tech) {
                techs.push(OwnedTech { kind, tech });
            }
        }
    }
    techs
}

/// A deploy zone in whole numbers: x0 to x1 and y0 to y1 of R8.34.
struct Zone {
    x0: i64,
    x1: i64,
    y0: i64,
    y1: i64,
}

/// R8.34: the centre of a pack of `kind`, not rotated, for `slot`, valid
/// (R8.24) against the match state and the `earlier` packs; `None` when no
/// position is found. Up to 20 random tries, each drawing x before y; then
/// a scan of the zone, row by row from its lowest corner, in steps of 10.
///
/// The AI's own copy of this rule is private to the `ai` crate, so the
/// sandbox carries this one; both follow the words of R8.34.
fn find_position(
    state: &MatchState,
    slot: Slot,
    earlier: &[PlannedPack],
    kind: UnitKind,
    rng: &mut Rng,
) -> Option<Vec2> {
    let zone = deploy_zone(state, slot)?;
    let row = pack(kind);
    let half_width = half_rounded_up(row.width);
    let half_height = half_rounded_up(row.height);
    let is_valid = |x: i64, y: i64| {
        whole_point(x, y)
            .filter(|&centre| check_placement(state, slot, earlier, kind, centre, false).is_ok())
    };
    let middle_x = (zone.x0 + zone.x1).div_euclid(2);
    let y_choices = u64::try_from(zone.y1 - zone.y0 - 2 * half_height + 1).unwrap_or(0);
    if y_choices > 0 {
        for _ in 0..RANDOM_TRIES {
            let x_offset = rng.next_u64() % (2 * X_SPREAD.unsigned_abs() + 1);
            let y_offset = rng.next_u64() % y_choices;
            let x = middle_x + i64::try_from(x_offset).ok()? - X_SPREAD;
            let y = zone.y0 + half_height + i64::try_from(y_offset).ok()?;
            if let Some(centre) = is_valid(x, y) {
                return Some(centre);
            }
        }
    }
    let xs = (zone.x0 + half_width..=zone.x1 - half_width).step_by(SCAN_STEP);
    (zone.y0 + half_height..=zone.y1 - half_height)
        .step_by(SCAN_STEP)
        .flat_map(|y| xs.clone().map(move |x| (x, y)))
        .find_map(|(x, y)| is_valid(x, y))
}

/// The deploy zone of the seat of `slot`, its edges rounded down to whole
/// numbers.
fn deploy_zone(state: &MatchState, slot: Slot) -> Option<Zone> {
    let seat = layout(state.layout)
        .seats
        .iter()
        .find(|seat| seat.slot == slot)?;
    let Rect { min, max } = seat.deploy_zone;
    Some(Zone {
        x0: whole_part(min.x),
        x1: whole_part(max.x),
        y0: whole_part(min.y),
        y1: whole_part(max.y),
    })
}

/// The whole part of `value`, rounded down.
fn whole_part(value: Fx) -> i64 {
    i64::from(value.raw()).div_euclid(i64::from(Fx::ONE.raw()))
}

/// R8.34: half of `length`, rounded up to a whole number.
fn half_rounded_up(length: Fx) -> i64 {
    let two = 2 * i64::from(Fx::ONE.raw());
    let raw = i64::from(length.raw());
    raw.div_euclid(two) + i64::from(raw.rem_euclid(two) != 0)
}

/// The point (`x`, `y`), when both fit an `Fx`.
fn whole_point(x: i64, y: i64) -> Option<Vec2> {
    Some(Vec2 {
        x: Fx::from_int(i32::try_from(x).ok()?),
        y: Fx::from_int(i32::try_from(y).ok()?),
    })
}

/// The sandbox between frames: its speed choice, whether it is paused, and
/// the battle that Run created, until Reset or Back.
#[derive(Debug)]
pub struct Sandbox {
    speed: SandboxSpeed,
    paused: bool,
    run: Option<SandboxRun>,
    /// How many times Run was pressed: each battle has a match ID of its
    /// own, so the camera starts again for it (section 10.12).
    runs: u32,
    corrupt_tick: Option<u32>,
}

/// A battle of the sandbox.
#[derive(Debug)]
struct SandboxRun {
    match_id: MatchId,
    state: MatchState,
    runner: Runner,
}

impl Sandbox {
    /// The sandbox with no battle, at 1x. `corrupt_tick` is the fault
    /// injection, which applies to every battle on this client (section
    /// 13.7).
    pub fn new(corrupt_tick: Option<u32>) -> Sandbox {
        Sandbox {
            speed: SandboxSpeed::X1,
            paused: false,
            run: None,
            runs: 0,
            corrupt_tick,
        }
    }

    /// Run: a new battle from the setup, running.
    pub fn run(&mut self, setup: &SandboxSetup) {
        let (state, battle) = build_battle(setup);
        self.runs = self.runs.wrapping_add(1);
        self.paused = false;
        self.run = Some(SandboxRun {
            match_id: sandbox_match_id(self.runs),
            state,
            runner: Runner::new(battle, self.corrupt_tick),
        });
    }

    /// Pause: a running battle stops, a paused one goes on.
    pub fn toggle_pause(&mut self) {
        self.paused = !self.paused;
    }

    /// Step: the battle stops, and runs one tick.
    pub fn step(&mut self) -> Vec<BattleEvent> {
        self.paused = true;
        match &mut self.run {
            Some(run) => run.runner.step_once(None).events,
            None => Vec::new(),
        }
    }

    /// Reset: the battle is dropped.
    pub fn reset(&mut self) {
        self.run = None;
        self.paused = false;
    }

    /// The speed choice: it acts at once.
    pub fn set_speed(&mut self, speed: SandboxSpeed) {
        self.speed = speed;
    }

    /// Whether there is a battle to show.
    pub fn has_battle(&self) -> bool {
        self.run.is_some()
    }

    /// One frame: the ticks due at the speed chosen, at most 32.
    pub fn advance(&mut self, elapsed_ms: u64) -> super::runner::Advanced {
        let speed = if self.paused { 0 } else { self.speed as u32 };
        match &mut self.run {
            Some(run) => run
                .runner
                .advance(elapsed_ms, speed, MOST_TICKS_PER_FRAME, None),
            None => super::runner::Advanced::default(),
        }
    }

    /// The view of the battle, on the Battle screen's view; `None` without
    /// one, when the session's own view is shown.
    pub fn view(&self) -> Option<View<'_>> {
        let run = self.run.as_ref()?;
        let speed = self.speed as u32;
        Some(battle_view(
            run.match_id,
            &run.state,
            &run.runner,
            speed,
            self.paused,
        ))
    }
}

/// The match ID of the sandbox's battle number `runs`: never sent, never
/// written; it tells one battle's camera from the next.
fn sandbox_match_id(runs: u32) -> MatchId {
    let mut bytes = [0_u8; 16];
    bytes[..4].copy_from_slice(b"sbox");
    bytes[12..].copy_from_slice(&runs.to_le_bytes());
    MatchId(bytes)
}

/// The view of a battle `game` runs itself, in the sandbox or the bench
/// scene: the Battle screen with two players, the local one in slot 0.
pub fn battle_view<'a>(
    match_id: MatchId,
    state: &'a MatchState,
    runner: &'a Runner,
    speed: u32,
    paused: bool,
) -> View<'a> {
    View {
        place: Place::Match(MatchView {
            mode: PlayMode::Sandbox,
            match_id,
            local_slot: Slot(0),
            players: duel_players(state, BattleSpeed::X1),
            state,
            phase: PhaseView::Battle(BattleView {
                round: state.round.max(SANDBOX_ROUND),
                attempt: 0,
                battle: runner.battle(),
                previous_positions: runner.previous_positions(),
                tick_fraction: runner.tick_fraction(speed),
                speed_in_use: BattleSpeed::X1,
            }),
            escape: quiet_escape(),
            paused,
            last_digest: Some(runner.last_digest()),
            last_round: None,
            match_check: None,
            round_robin: None,
        }),
        online: session::view::OnlineView::default(),
    }
}
