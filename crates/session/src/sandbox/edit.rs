//! The edits of a board (SPECS.md section 23.2, rules R23.7 and R23.8).
//!
//! An edit is applied to a copy of the board: it is made whole or not at
//! all, and the board it leaves is checked as section 23.1 asks before it
//! takes the place of the one before.

use sim::data::{Card, Tech, UnitKind, card_row, layout, pack};
use sim::rules::{can_be_cross_trained, rects_overlap};
use sim::{BeaconFault, LayoutId, OwnedTech, PlannedBeacon, Rect, Vec2, WallLayoutId};

use super::arrange::arrange;
use super::board::{
    Board, BoardCard, BoardFault, BoardPack, HIGHEST_LEVEL, HIGHEST_SEED, MOST_UNITS, PackKey,
    Side, SideId, beacon_half_turned, blocked_rects, box_is_valid, deploy_zone, half_size,
    half_turned,
};
use crate::RandomSource;
use crate::draft::{drops_rotated, free_spot};

/// Where an edit puts a pack: its centre and whether it is rotated.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Placement {
    /// The pack.
    pub pack: PackKey,
    /// Its new centre.
    pub centre: Vec2,
    /// Whether it is rotated there.
    pub rotated: bool,
}

/// R23.7: one edit of a board. "Fight again" is
/// [`Sandbox::fight_again`](super::Sandbox::fight_again).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Edit {
    /// Puts a pack of `kind` at `level` on `side`, at the free spot nearest
    /// the centre of its deploy zone.
    AddPack {
        /// The side.
        side: SideId,
        /// The kind.
        kind: UnitKind,
        /// Level 1, or the level of the list's row it was added to.
        level: u8,
    },
    /// Adds a pack of the same kind, level and rotation for each of these
    /// packs, at the free spot nearest it.
    Duplicate(Vec<PackKey>),
    /// Moves or rotates packs of one side (R8.25): each stands where its
    /// placement says, several as one block.
    Place(Vec<Placement>),
    /// Takes these packs off the board; the side keeps its techs.
    Remove(Vec<PackKey>),
    /// Sets the level of each of these packs.
    SetLevel(Vec<PackKey>, u8),
    /// Adds `tech`, or its next level, for `kind` on `side`.
    AddTechLevel {
        /// The side.
        side: SideId,
        /// The kind.
        kind: UnitKind,
        /// The tech.
        tech: Tech,
    },
    /// Takes one level of `tech` away: the last entry of that tech.
    RemoveTechLevel {
        /// The side.
        side: SideId,
        /// The kind.
        kind: UnitKind,
        /// The tech.
        tech: Tech,
    },
    /// Takes `tech` away, every level.
    RemoveTech {
        /// The side.
        side: SideId,
        /// The kind.
        kind: UnitKind,
        /// The tech.
        tech: Tech,
    },
    /// Moves these packs of one side to the other by the half turn.
    SwitchSide(Vec<PackKey>),
    /// Adds a card to `side`: a template with its kind, Cross-Training
    /// with its kind and its tech, any other card with neither.
    AddCard {
        /// The side.
        side: SideId,
        /// The card.
        card: Card,
        /// The kind of a template or of Cross-Training.
        kind: Option<UnitKind>,
        /// The tech of Cross-Training.
        tech: Option<Tech>,
    },
    /// Drops a card of `side`: a template is named with its kind.
    DropCard {
        /// The side.
        side: SideId,
        /// The card.
        card: Card,
        /// The kind a template was added with.
        kind: Option<UnitKind>,
    },
    /// Draws the beacon of `side`, in place of the one before.
    DrawBeacon {
        /// The side.
        side: SideId,
        /// The beacon.
        beacon: PlannedBeacon,
    },
    /// Removes the beacon of `side`.
    RemoveBeacon(SideId),
    /// Makes the other side a copy of this one, by the half turn.
    Mirror(SideId),
    /// Exchanges the two sides whole, by the half turn.
    SwapArmies,
    /// Takes every pack, tech and card, and the beacon, off a side.
    ClearSide(SideId),
    /// Takes up every pack of both sides and places them again (R23.10).
    Arrange,
    /// Chooses the walls: none or a wall layout of the duel.
    SetWalls(WallLayoutId),
    /// Sets the seed to a number from 1 to 999,999,999.
    SetSeed(u32),
    /// Sets the seed to a random one that is not the board's (R23.12).
    RandomSeed,
    /// Makes the board what it was for the try with this number.
    OpenTry(u32),
}

/// R23.8: why an edit is not made. The board is as before.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EditRefusal {
    /// A battle runs: nothing about a board changes then (A280).
    InBattle,
    /// "No room on this side".
    NoRoom,
    /// "A board holds at most 2,000 units".
    TooManyUnits,
    /// "This side holds that card already".
    CardHeld,
    /// A beacon that is not allowed, with the reason section 10.5 words.
    Beacon(BeaconFault),
    /// Anything the screens do not offer: a pack, a try, a level, a tech
    /// or a card that does not exist or does not fit, a spot that is not
    /// valid, packs of both sides in one edit.
    NotValid,
}

/// What an edit that was made added: the keys of its new packs, in order,
/// which a Duplicate makes the selection.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Applied {
    /// The packs the edit added.
    pub added: Vec<PackKey>,
}

/// Applies `edit` to `board`, which the caller has copied: on a refusal it
/// is thrown away. `try_board` gives the board of a try by its number.
pub(super) fn apply(
    board: &mut Board,
    edit: &Edit,
    random: &mut dyn RandomSource,
    try_board: &dyn Fn(u32) -> Option<Board>,
) -> Result<Applied, EditRefusal> {
    let mut applied = Applied::default();
    match edit {
        Edit::AddPack { side, kind, level } => {
            require(level_exists(*level) && !kind.is_spawned_kind())?;
            let rotated = layout(LayoutId::Duel)
                .seat(side.slot())
                .is_some_and(|seat| drops_rotated(seat.camera_up));
            let key = add_pack(board, *side, *kind, *level, rotated, None)?;
            applied.added.push(key);
        }
        Edit::Duplicate(keys) => {
            for (side, index) in named(board, keys)? {
                let Some(&copied) = board.side(side).packs.get(index) else {
                    return Err(EditRefusal::NotValid);
                };
                let near = Some(copied.centre);
                let key = add_pack(board, side, copied.kind, copied.level, copied.rotated, near)?;
                applied.added.push(key);
            }
        }
        Edit::Place(placements) => {
            let keys: Vec<PackKey> = placements.iter().map(|placement| placement.pack).collect();
            let packs = named(board, &keys)?;
            require(one_side(&packs).is_some() || packs.is_empty())?;
            for placement in placements {
                let (side, index) = find(board, placement.pack).ok_or(EditRefusal::NotValid)?;
                if let Some(placed) = board.side_mut(side).packs.get_mut(index) {
                    placed.centre = placement.centre;
                    placed.rotated = placement.rotated;
                }
            }
        }
        Edit::Remove(keys) => {
            named(board, keys)?;
            for side in &mut board.sides {
                side.packs.retain(|placed| !keys.contains(&placed.key));
            }
        }
        Edit::SetLevel(keys, level) => {
            require(level_exists(*level))?;
            for (side, index) in named(board, keys)? {
                if let Some(placed) = board.side_mut(side).packs.get_mut(index) {
                    placed.level = *level;
                }
            }
        }
        Edit::AddTechLevel { side, kind, tech } => {
            let army = board.side_mut(*side);
            require(
                army.tech_applies(*kind, *tech) && army.tech_level(*kind, *tech) < tech.levels(),
            )?;
            army.techs.push(OwnedTech {
                kind: *kind,
                tech: *tech,
            });
        }
        Edit::RemoveTechLevel { side, kind, tech } => {
            let wanted = OwnedTech {
                kind: *kind,
                tech: *tech,
            };
            let army = board.side_mut(*side);
            let last = army.techs.iter().rposition(|&owned| owned == wanted);
            army.techs.remove(last.ok_or(EditRefusal::NotValid)?);
        }
        Edit::RemoveTech { side, kind, tech } => {
            let army = board.side_mut(*side);
            require(army.tech_level(*kind, *tech) > 0)?;
            remove_tech(army, *kind, *tech);
        }
        Edit::SwitchSide(keys) => switch_side(board, keys)?,
        Edit::AddCard {
            side,
            card,
            kind,
            tech,
        } => add_card(board.side_mut(*side), *card, *kind, *tech)?,
        Edit::DropCard { side, card, kind } => {
            let army = board.side_mut(*side);
            let index = army.card_index(*card, *kind).ok_or(EditRefusal::NotValid)?;
            let dropped = army.cards.remove(index);
            // "Dropping Cross-Training takes the tech it gave away with
            // it, every level."
            if let (Card::CrossTraining, Some(kind), Some(tech)) =
                (dropped.card, dropped.kind, dropped.tech)
            {
                remove_tech(army, kind, tech);
            }
            // "Dropping the last card that allows a beacon takes the
            // beacon away."
            if !army.may_have_beacon() {
                army.beacon = None;
            }
        }
        Edit::DrawBeacon { side, beacon } => {
            let army = board.side_mut(*side);
            if !army.may_have_beacon() {
                return Err(EditRefusal::Beacon(BeaconFault::NoCard));
            }
            army.beacon = Some(*beacon);
        }
        Edit::RemoveBeacon(side) => board.side_mut(*side).beacon = None,
        Edit::Mirror(from) => {
            let copied = turned_side(board.side(*from));
            let mut next_key = board.next_key;
            let mirrored = Side {
                packs: copied
                    .packs
                    .into_iter()
                    .map(|placed| {
                        let key = PackKey(next_key);
                        next_key = next_key.saturating_add(1);
                        applied.added.push(key);
                        BoardPack { key, ..placed }
                    })
                    .collect(),
                ..copied
            };
            board.next_key = next_key;
            *board.side_mut(from.other()) = mirrored;
            if board.units() > MOST_UNITS {
                return Err(EditRefusal::TooManyUnits);
            }
        }
        Edit::SwapArmies => {
            let yours = turned_side(board.side(SideId::Yours));
            let enemy = turned_side(board.side(SideId::Enemy));
            board.sides = [enemy, yours];
        }
        Edit::ClearSide(side) => *board.side_mut(*side) = Side::default(),
        Edit::Arrange => arrange(board)?,
        Edit::SetWalls(walls) => set_walls(board, *walls)?,
        Edit::SetSeed(seed) => {
            require((1..=HIGHEST_SEED).contains(seed))?;
            board.seed = *seed;
        }
        Edit::RandomSeed => board.seed = random_seed(board.seed, random),
        Edit::OpenTry(number) => {
            let opened = try_board(*number).ok_or(EditRefusal::NotValid)?;
            // The keys go on from the highest either board gave out.
            let next_key = board.next_key.max(opened.next_key);
            *board = Board { next_key, ..opened };
        }
    }
    board.check().map_err(refusal_of)?;
    Ok(applied)
}

/// The refusal for a board that an edit left outside section 23.1.
fn refusal_of(fault: BoardFault) -> EditRefusal {
    match fault {
        BoardFault::Units => EditRefusal::TooManyUnits,
        BoardFault::Beacon(_, fault) => EditRefusal::Beacon(fault),
        _ => EditRefusal::NotValid,
    }
}

/// `NotValid` unless `holds`.
fn require(holds: bool) -> Result<(), EditRefusal> {
    if holds {
        Ok(())
    } else {
        Err(EditRefusal::NotValid)
    }
}

/// R23.4: whether a pack can have `level`.
fn level_exists(level: u8) -> bool {
    (1..=HIGHEST_LEVEL).contains(&level)
}

/// The side and the place among its packs of the pack named `key`.
fn find(board: &Board, key: PackKey) -> Option<(SideId, usize)> {
    SideId::BOTH.into_iter().find_map(|side| {
        let index = board
            .side(side)
            .packs
            .iter()
            .position(|placed| placed.key == key)?;
        Some((side, index))
    })
}

/// The packs `keys` name, each once, in the order they were added, yours
/// first. "An edit that names several packs is made for all of them or
/// for none": a key that names no pack refuses the edit.
fn named(board: &Board, keys: &[PackKey]) -> Result<Vec<(SideId, usize)>, EditRefusal> {
    let mut packs = Vec::with_capacity(keys.len());
    for &key in keys {
        packs.push(find(board, key).ok_or(EditRefusal::NotValid)?);
    }
    packs.sort_unstable();
    packs.dedup();
    Ok(packs)
}

/// The side all of `packs` are on, when there is one.
fn one_side(packs: &[(SideId, usize)]) -> Option<SideId> {
    let &(side, _) = packs.first()?;
    packs
        .iter()
        .all(|&(other, _)| other == side)
        .then_some(side)
}

/// The boxes of the packs of `army`, but the one at `except`.
fn boxes_but(army: &Side, except: Option<usize>) -> Vec<Rect> {
    army.packs
        .iter()
        .enumerate()
        .filter(|&(index, _)| Some(index) != except)
        .map(|(_, placed)| placed.pack_box())
        .collect()
}

/// R23.7, "Add a pack": a new pack of `kind` on `side` at the free spot
/// nearest `near`, or nearest the centre of the deploy zone, "by the
/// search of R8.25, with its margin first and without it after".
fn add_pack(
    board: &mut Board,
    side: SideId,
    kind: UnitKind,
    level: u8,
    rotated: bool,
    near: Option<Vec2>,
) -> Result<PackKey, EditRefusal> {
    if board.units().saturating_add(pack(kind).size) > MOST_UNITS {
        return Err(EditRefusal::TooManyUnits);
    }
    let walls = blocked_rects(board.walls);
    let others = boxes_but(board.side(side), None);
    let zone = deploy_zone(side);
    let centre = free_spot(&zone, half_size(kind, rotated), &others, &walls, near, true)
        .ok_or(EditRefusal::NoRoom)?;
    let key = PackKey(board.next_key);
    board.next_key = board.next_key.saturating_add(1);
    board.side_mut(side).packs.push(BoardPack {
        key,
        kind,
        centre,
        rotated,
        level,
    });
    Ok(key)
}

/// Takes `tech` for `kind` off `army`, every level.
fn remove_tech(army: &mut Side, kind: UnitKind, tech: Tech) {
    let wanted = OwnedTech { kind, tech };
    army.techs.retain(|&owned| owned != wanted);
}

/// R23.7, "Switch side": the packs go "to the other side by the half turn
/// (R23.6), or, where one cannot stand there, to the free spot nearest
/// that place" (P82.8), in the order they were added.
fn switch_side(board: &mut Board, keys: &[PackKey]) -> Result<(), EditRefusal> {
    let packs = named(board, keys)?;
    let Some(from) = one_side(&packs) else {
        return require(packs.is_empty());
    };
    let to = from.other();
    let walls = blocked_rects(board.walls);
    let zone = deploy_zone(to);
    let moving: Vec<BoardPack> = packs
        .iter()
        .filter_map(|&(_, index)| board.side(from).packs.get(index).copied())
        .collect();
    board
        .side_mut(from)
        .packs
        .retain(|placed| !keys.contains(&placed.key));
    for placed in moving {
        let others = boxes_but(board.side(to), None);
        let turned = BoardPack {
            centre: half_turned(placed.centre),
            ..placed
        };
        let centre = if box_is_valid(to, &turned.pack_box(), &others, &walls) {
            turned.centre
        } else {
            let half = half_size(placed.kind, placed.rotated);
            free_spot(&zone, half, &others, &walls, Some(turned.centre), false)
                .ok_or(EditRefusal::NoRoom)?
        };
        board
            .side_mut(to)
            .packs
            .push(BoardPack { centre, ..turned });
    }
    Ok(())
}

/// R23.7, "Add a card", with what R23.5 lets a card be added with.
fn add_card(
    army: &mut Side,
    card: Card,
    kind: Option<UnitKind>,
    tech: Option<Tech>,
) -> Result<(), EditRefusal> {
    let row = card_row(card);
    let held = match (row.open_to, card) {
        (Some(open_to), _) => {
            let kind = kind.ok_or(EditRefusal::NotValid)?;
            require(open_to.holds(kind))?;
            BoardCard {
                card,
                kind: Some(kind),
                tech: None,
            }
        }
        (None, Card::CrossTraining) => {
            let (kind, tech) = kind.zip(tech).ok_or(EditRefusal::NotValid)?;
            require(can_be_cross_trained(kind, tech))?;
            BoardCard {
                card,
                kind: Some(kind),
                tech: Some(tech),
            }
        }
        // "No other card asks for anything."
        (None, _) => BoardCard {
            card,
            kind: None,
            tech: None,
        },
    };
    if army.card_index(card, held.kind).is_some() {
        return Err(EditRefusal::CardHeld);
    }
    army.cards.push(held);
    Ok(())
}

/// R23.6: a side as it stands after the half turn: its packs, with their
/// keys, levels and rotations, its techs, its cards and its beacon.
fn turned_side(army: &Side) -> Side {
    Side {
        packs: army
            .packs
            .iter()
            .map(|placed| BoardPack {
                centre: half_turned(placed.centre),
                ..*placed
            })
            .collect(),
        techs: army.techs.clone(),
        cards: army.cards.clone(),
        beacon: army.beacon.as_ref().map(beacon_half_turned),
    }
}

/// R23.7, "Choose the walls": "a pack whose box overlaps a blocked
/// rectangle of the new walls moves to the free spot nearest where it
/// stood, and a beacon whose path touches one is taken away"; R23.8: it is
/// "refused with 'No room on this side' when a pack would find no place".
fn set_walls(board: &mut Board, walls: WallLayoutId) -> Result<(), EditRefusal> {
    require(walls == WallLayoutId::NONE || layout(LayoutId::Duel).allows_walls(walls))?;
    board.walls = walls;
    let blocked = blocked_rects(walls);
    for side in SideId::BOTH {
        let zone = deploy_zone(side);
        for index in 0..board.side(side).packs.len() {
            let Some(&placed) = board.side(side).packs.get(index) else {
                continue;
            };
            let covered = placed.pack_box();
            if !blocked.iter().any(|wall| rects_overlap(&covered, wall)) {
                continue;
            }
            let others = boxes_but(board.side(side), Some(index));
            let half = half_size(placed.kind, placed.rotated);
            let centre = free_spot(&zone, half, &others, &blocked, Some(placed.centre), false)
                .ok_or(EditRefusal::NoRoom)?;
            if let Some(moved) = board.side_mut(side).packs.get_mut(index) {
                moved.centre = centre;
            }
        }
    }
    // A beacon the new walls do not allow goes; the board without it is
    // asked again.
    for _ in SideId::BOTH {
        if let Err(BoardFault::Beacon(side, _)) = board.match_state() {
            board.side_mut(side).beacon = None;
        }
    }
    Ok(())
}

/// R23.12: "a random seed is 1 plus the remainder of 8 bytes of the random
/// source (R5.3), read as a little-endian number, divided by 999,999,999,
/// drawn again while it is the number the board has".
fn random_seed(current: u32, random: &mut dyn RandomSource) -> u32 {
    for _ in 0..MOST_DRAWS {
        let mut bytes = [0u8; 8];
        random.fill(&mut bytes);
        let drawn = u64::from_le_bytes(bytes) % u64::from(HIGHEST_SEED);
        let seed = u32::try_from(drawn).unwrap_or(0).saturating_add(1);
        if seed != current {
            return seed;
        }
    }
    // A source that keeps giving the board's own number is broken; the
    // button still gives another number.
    next_seed(current)
}

/// How often a random seed is drawn before the source counts as broken: a
/// working one gives the board's number once in a thousand million draws.
const MOST_DRAWS: u32 = 64;

/// R23.12: the seed "Fight again" gives: "adds 1 to the board's seed, after
/// the highest going on from 1".
pub(super) fn next_seed(seed: u32) -> u32 {
    if seed >= HIGHEST_SEED { 1 } else { seed + 1 }
}
