//! What the painter remembers from one frame to the next: each unit's
//! facing (section 12.9: display only, not in the simulation state), the
//! marks that last a set time (sections 10.6 and 12.9), timed by the clock
//! `game` hands in, and the Build screen's first targets (R17.16).

use std::collections::HashMap;

use sim::{
    BattleEvent, FirstTarget, MatchState, Slot, UnitId, first_targets, first_targets_on_board,
};

use super::canvas::{fx, point};
use crate::frame::BattleScene;
use crate::look::{look, proportions};

/// A mark drawn on the ground for a while.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum MarkKind {
    /// A ring where a splash landed, at its radius.
    Splash,
    /// An X where a unit died, of its size.
    Death,
}

/// One timed mark.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Mark {
    /// What it is.
    pub kind: MarkKind,
    /// Where, in world units.
    pub centre: [f32; 2],
    /// The splash's radius, or the unit's.
    pub radius: f32,
    /// The time it is gone, in the clock's milliseconds.
    ends_ms: u64,
}

/// The first targets of the packs the Build screen shows, and the match
/// state they were worked out from.
#[derive(Default)]
struct FirstTargets {
    /// The match state with the draft plan in it, and on a round robin's
    /// board the player in board seat 1.
    of: Option<(MatchState, Option<Slot>)>,
    /// Its units' first targets, in ascending unit ID.
    targets: Vec<FirstTarget>,
}

/// Facings, timed marks and first targets.
#[derive(Default)]
pub(super) struct Memory {
    /// R17.16: kept while the Build screen's packs do not change, so they
    /// are worked out again only after an edit, at most once a frame.
    first_targets: FirstTargets,
    /// The tick count of the battle last drawn.
    tick: Option<u32>,
    /// The way each unit last faced, of length 1, in world units.
    facings: HashMap<UnitId, [f32; 2]>,
    /// Splash rings and death marks.
    marks: Vec<Mark>,
    /// The time each unit's hit flash ends.
    flashes: HashMap<UnitId, u64>,
}

impl Memory {
    /// Forgets the battle's facings and marks: no battle is shown. The
    /// first targets stay, for the next frame of the Build screen.
    pub(super) fn forget(&mut self) {
        let kept = std::mem::take(&mut self.first_targets);
        *self = Memory::default();
        self.first_targets = kept;
    }

    /// R17.16: the first targets of the units of `state`, in ascending unit
    /// ID, worked out again only when `state` or `seat_1` differs from the
    /// last one. `seat_1` is the player in board seat 1 when `state` is a
    /// round robin's board (R16.6).
    pub(super) fn first_targets(
        &mut self,
        state: MatchState,
        seat_1: Option<Slot>,
    ) -> &[FirstTarget] {
        let cache = &mut self.first_targets;
        let of = (state, seat_1);
        if cache.of.as_ref() != Some(&of) {
            cache.targets = match seat_1 {
                Some(slot) => first_targets_on_board(&of.0, slot),
                None => first_targets(&of.0),
            };
            cache.of = Some(of);
        }
        &cache.targets
    }

    /// Section 12.9: remembers the way `unit` faces on the Build screen,
    /// which it keeps in the battle until it has a target or moves.
    pub(super) fn face(&mut self, unit: UnitId, facing: [f32; 2]) {
        self.facings.insert(unit, facing);
    }

    /// Takes in a frame of a battle at `now_ms`: a battle whose tick count
    /// went down is a new one, and the last one's facings and marks are
    /// forgotten; the events since the last frame start their marks; marks
    /// whose time is up are dropped.
    pub(super) fn take_frame(&mut self, scene: &BattleScene<'_>, now_ms: u64) {
        if self.tick.is_some_and(|tick| scene.state.tick < tick) {
            self.forget();
        }
        self.tick = Some(scene.state.tick);
        let times = proportions();
        for event in scene.events {
            match *event {
                BattleEvent::Splash { pos, radius } => self.marks.push(Mark {
                    kind: MarkKind::Splash,
                    centre: point(pos),
                    radius: fx(radius),
                    ends_ms: now_ms.saturating_add(u64::from(times.splash_ring_ms)),
                }),
                BattleEvent::Died { victim, pos, .. } => {
                    if let Some(unit) = scene.state.unit(victim) {
                        self.marks.push(Mark {
                            kind: MarkKind::Death,
                            centre: point(pos),
                            radius: look(unit.kind).radius,
                            ends_ms: now_ms.saturating_add(u64::from(times.death_mark_ms)),
                        });
                    }
                }
                BattleEvent::Hit { victim, .. } => {
                    self.flashes
                        .insert(victim, now_ms.saturating_add(u64::from(times.hit_flash_ms)));
                }
                _ => {}
            }
        }
        self.marks.retain(|mark| now_ms < mark.ends_ms);
        self.flashes.retain(|_, ends_ms| now_ms < *ends_ms);
    }

    /// The splash rings and death marks still drawn.
    pub(super) fn marks(&self) -> &[Mark] {
        &self.marks
    }

    /// Whether `unit`'s fill is lightened by a hit.
    pub(super) fn is_flashing(&self, unit: UnitId) -> bool {
        self.flashes.contains_key(&unit)
    }

    /// Section 12.9: the way `unit` faces. `now` is the way it faces this
    /// frame (its target, else its movement), which is remembered; without
    /// one, the way it last faced; before it has had either, `first`.
    pub(super) fn facing(
        &mut self,
        unit: UnitId,
        now: Option<[f32; 2]>,
        first: [f32; 2],
    ) -> [f32; 2] {
        match now {
            Some(facing) => {
                self.facings.insert(unit, facing);
                facing
            }
            None => self.facings.get(&unit).copied().unwrap_or(first),
        }
    }

    /// Forgets the facings of units for which `keep` is false.
    pub(super) fn keep_facings(&mut self, keep: impl Fn(UnitId) -> bool) {
        self.facings.retain(|unit, _| keep(*unit));
    }
}
