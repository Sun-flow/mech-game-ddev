//! Boards for the unit tests of this crate.

use sim::rules::{MatchState, PlacedPack, new_match};
use sim::{Fx, LayoutId, Slot, UnitId, UnitKind, Vec2, WallLayoutId};

pub(crate) fn point(x: i32, y: i32) -> Vec2 {
    Vec2 {
        x: Fx::from_int(x),
        y: Fx::from_int(y),
    }
}

/// A match on `layout` without walls, in round 2.
pub(crate) fn match_on(layout: LayoutId) -> MatchState {
    let mut state = new_match(layout, WallLayoutId::NONE);
    state.round = 2;
    state
}

/// A pack of `kind` from round 1 at level 1, at `centre`.
pub(crate) fn pack_at(kind: UnitKind, centre: Vec2, rotated: bool) -> PlacedPack {
    PlacedPack {
        kind,
        centre,
        rotated,
        first_unit_id: UnitId::from_parts(Slot(0), 1),
        round: 1,
        level: 1,
        xp: 0,
        paid: sim::data::pack(kind).cost,
    }
}

/// Gives the player in `slot` the packs `placed`, each with unit IDs of its
/// own.
pub(crate) fn give(state: &mut MatchState, slot: Slot, placed: &[PlacedPack]) {
    let player = state.player_mut(slot).expect("a player in the slot");
    for (index, pack) in placed.iter().enumerate() {
        let counter = u32::try_from(1 + 100 * (player.packs.len() + index)).unwrap();
        player.packs.push(PlacedPack {
            first_unit_id: UnitId::from_parts(slot, counter),
            ..*pack
        });
    }
}
