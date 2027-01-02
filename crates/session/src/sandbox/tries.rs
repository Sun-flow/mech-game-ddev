//! The tries of a board and what changed from one to the next (SPECS.md
//! rule R23.13 and section 23.6, "Result").

use sim::data::{Tech, UnitKind};
use sim::{OwnedTech, Vec2, WallLayoutId};

use super::board::{Board, BoardCard, Side, SideId};

/// R23.13: how many tries a board keeps: the 20 newest (A285).
pub const TRIES_KEPT: usize = 20;

/// R23.13: how a try ended, by R8.16.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TryResult {
    /// One side won.
    Won(SideId),
    /// No unit was left: a draw.
    Draw,
    /// The time ran out with both sides alive.
    TimeRanOut,
}

/// R23.13: what a try keeps of one side.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct TrySide {
    /// How many units it began with.
    pub units_at_start: u32,
    /// How many units it ended with, those spawned in the battle
    /// included, so it can be the higher of the two.
    pub units_at_end: u32,
    /// Its alive value at the start (R23.15): its total value.
    pub alive_at_start: u32,
    /// Its alive value at the end.
    pub alive_at_end: u32,
}

/// R23.13: a battle of a board that reached its end.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Try {
    /// Its number, from 1; "the numbers go on counting".
    pub number: u32,
    /// The board as it was fought, its seed included.
    pub board: Board,
    /// The version of the game that fought it.
    pub version: String,
    /// How it ended.
    pub result: TryResult,
    /// The tick it ended on.
    pub end_tick: u32,
    /// What it keeps of each side: yours, then the enemy's.
    pub sides: [TrySide; 2],
}

/// What happened to a side's beacon between two tries.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum BeaconChange {
    /// "Beacon": one was drawn.
    Drawn,
    /// "no Beacon": it was removed.
    Removed,
    /// "Moved beacon".
    Moved,
}

/// One difference between a try's board and that of the try before it
/// (section 23.6). `ui` writes it out.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum Change {
    /// "+1 Rangers", "-2 Chaff": how many more or fewer packs of the kind.
    Packs {
        /// The side.
        side: SideId,
        /// The kind.
        kind: UnitKind,
        /// How many more packs, below zero for fewer.
        by: i32,
    },
    /// "Rangers: levels 1, 1, 2": the levels of the kind's packs in rising
    /// order, "when they are not those of before and the count is the
    /// same".
    Levels {
        /// The side.
        side: SideId,
        /// The kind.
        kind: UnitKind,
        /// The levels now, in rising order.
        levels: Vec<u8>,
    },
    /// "Pierce for Rangers", "Armour II for Rangers", "no Pierce for
    /// Rangers": the level a tech reached going up or down; 0 for a tech
    /// that is gone.
    Tech {
        /// The side.
        side: SideId,
        /// The kind.
        kind: UnitKind,
        /// The tech.
        tech: Tech,
        /// The level it is at now.
        level: u8,
    },
    /// "Last Stand", "no Last Stand", "Reinforced for Rangers",
    /// "Cross-Training for Chaff: Armour".
    Card {
        /// The side.
        side: SideId,
        /// The card, with the kind and the tech it was asked for.
        card: BoardCard,
        /// Whether the side holds it now.
        held: bool,
    },
    /// "Beacon", "no Beacon", "Moved beacon".
    Beacon {
        /// The side.
        side: SideId,
        /// What happened to it.
        change: BeaconChange,
    },
    /// "Moved Rangers": packs of the kind moved or turned (P82.9).
    Moved {
        /// The side.
        side: SideId,
        /// The kind.
        kind: UnitKind,
    },
    /// "Walls: Two pillars": the walls now.
    Walls(WallLayoutId),
}

/// Section 23.6: what a try's row says under "What changed".
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum WhatChanged {
    /// "First board": the first try.
    FirstBoard,
    /// "Earlier tries not kept": the oldest try kept after earlier ones
    /// were dropped.
    EarlierNotKept,
    /// The differences, in the order of section 23.6; `ui` writes the
    /// first two and "and N more".
    Changes(Vec<Change>),
    /// "New seed": nothing differs but the seed.
    NewSeed,
    /// "Nothing".
    Nothing,
}

/// Section 23.6: what changed for the try at `index` of `tries`, which are
/// in the order of their numbers.
pub fn what_changed(tries: &[Try], index: usize) -> WhatChanged {
    let Some(this) = tries.get(index) else {
        return WhatChanged::Nothing;
    };
    if this.number <= 1 {
        return WhatChanged::FirstBoard;
    }
    let Some(before) = index.checked_sub(1).and_then(|before| tries.get(before)) else {
        return WhatChanged::EarlierNotKept;
    };
    let changes = changes_between(&before.board, &this.board);
    if !changes.is_empty() {
        WhatChanged::Changes(changes)
    } else if before.board.seed != this.board.seed {
        WhatChanged::NewSeed
    } else {
        WhatChanged::Nothing
    }
}

/// The differences between two boards, in the order of section 23.6: "for
/// your army and then for the enemy's, the packs of each kind, its levels,
/// the techs, the cards, the beacon, then packs moved or turned; then the
/// walls".
pub fn changes_between(before: &Board, now: &Board) -> Vec<Change> {
    let mut changes = Vec::new();
    for side in SideId::BOTH {
        side_changes(side, before.side(side), now.side(side), &mut changes);
    }
    if before.walls != now.walls {
        changes.push(Change::Walls(now.walls));
    }
    changes
}

/// The differences of one side.
fn side_changes(side: SideId, before: &Side, now: &Side, changes: &mut Vec<Change>) {
    // The kinds whose packs are as many as before, for the levels and the
    // moves.
    let mut same_count = Vec::new();
    for kind in UnitKind::ALL {
        let (was, is) = (before.packs_of(kind), now.packs_of(kind));
        if was == is {
            if is > 0 {
                same_count.push(kind);
            }
            continue;
        }
        let by = i64::from(is) - i64::from(was);
        changes.push(Change::Packs {
            side,
            kind,
            by: i32::try_from(by).unwrap_or(0),
        });
    }
    for &kind in &same_count {
        let levels = levels_of(now, kind);
        if levels != levels_of(before, kind) {
            changes.push(Change::Levels { side, kind, levels });
        }
    }
    // The techs in the order the side has them now, then those it lost.
    let mut techs: Vec<OwnedTech> = Vec::new();
    for &owned in now.techs.iter().chain(&before.techs) {
        if !techs.contains(&owned) {
            techs.push(owned);
        }
    }
    for OwnedTech { kind, tech } in techs {
        let level = now.tech_level(kind, tech);
        if level != before.tech_level(kind, tech) {
            changes.push(Change::Tech {
                side,
                kind,
                tech,
                level,
            });
        }
    }
    for &card in now.cards.iter().filter(|card| !before.cards.contains(card)) {
        changes.push(Change::Card {
            side,
            card,
            held: true,
        });
    }
    for &card in before.cards.iter().filter(|card| !now.cards.contains(card)) {
        changes.push(Change::Card {
            side,
            card,
            held: false,
        });
    }
    let beacon = match (before.beacon, now.beacon) {
        (None, Some(_)) => Some(BeaconChange::Drawn),
        (Some(_), None) => Some(BeaconChange::Removed),
        (Some(was), Some(is)) if was != is => Some(BeaconChange::Moved),
        _ => None,
    };
    if let Some(change) = beacon {
        changes.push(Change::Beacon { side, change });
    }
    for kind in same_count {
        if places_of(now, kind) != places_of(before, kind) {
            changes.push(Change::Moved { side, kind });
        }
    }
}

/// The levels of the side's packs of `kind`, in rising order.
fn levels_of(army: &Side, kind: UnitKind) -> Vec<u8> {
    let mut levels: Vec<u8> = army
        .packs
        .iter()
        .filter(|placed| placed.kind == kind)
        .map(|placed| placed.level)
        .collect();
    levels.sort_unstable();
    levels
}

/// Where the side's packs of `kind` stand and how they are turned, taken
/// together: in one order whatever order they were added in (P82.9).
fn places_of(army: &Side, kind: UnitKind) -> Vec<(i32, i32, bool)> {
    let mut places: Vec<(i32, i32, bool)> = army
        .packs
        .iter()
        .filter(|placed| placed.kind == kind)
        .map(|placed| {
            let Vec2 { x, y } = placed.centre;
            (x.raw(), y.raw(), placed.rotated)
        })
        .collect();
    places.sort_unstable();
    places
}
