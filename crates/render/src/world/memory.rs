//! What the painter remembers from one frame to the next: each unit's
//! facing (section 12.9: display only, not in the simulation state) and
//! the marks that last a set time (sections 10.6 and 12.9), timed by the
//! clock `game` hands in.

use std::collections::HashMap;

use sim::{BattleEvent, UnitId};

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

/// Facings and timed marks.
#[derive(Default)]
pub(super) struct Memory {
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
    /// Forgets everything: no battle is shown.
    pub(super) fn forget(&mut self) {
        *self = Memory::default();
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
