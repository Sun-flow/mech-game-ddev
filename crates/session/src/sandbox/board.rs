//! The sandbox's board: two armies on the duel's arena, a wall layout and a
//! seed (SPECS.md section 23.1).

use sim::data::{
    Card, CardCategory, Tech, UnitKind, card_row, layout, pack, techs_for, wall_layout,
};
use sim::field::blocked_rect;
use sim::rules::situation::{Situation, SituationFault, StartingOffer};
use sim::rules::{can_be_cross_trained, may_place_beacon, pack_box, rects_overlap};
use sim::{
    BeaconFault, LayoutId, MatchRules, MatchState, OwnedTech, PlannedBeacon, Rect, Slot, Vec2,
    WallLayoutId,
};

/// R23.4: the most units a board holds, both sides together (A285).
pub const MOST_UNITS: u32 = 2_000;

/// R23.4: the highest level of a pack (A287).
pub const HIGHEST_LEVEL: u8 = 9;

/// R23.1: the highest seed.
pub const HIGHEST_SEED: u32 = 999_999_999;

/// R23.1: the two sides of a board.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum SideId {
    /// "Your army": slot 0 of the layout.
    Yours,
    /// "Enemy army": slot 1.
    Enemy,
}

impl SideId {
    /// Both sides, yours first.
    pub const BOTH: [SideId; 2] = [SideId::Yours, SideId::Enemy];

    /// The side's slot of the `duel` layout.
    pub fn slot(self) -> Slot {
        Slot(self.index_u8())
    }

    /// The side whose slot is `slot`, if it is one of the duel's.
    pub fn of_slot(slot: Slot) -> Option<SideId> {
        match slot.0 {
            0 => Some(SideId::Yours),
            1 => Some(SideId::Enemy),
            _ => None,
        }
    }

    /// The other side.
    pub fn other(self) -> SideId {
        match self {
            SideId::Yours => SideId::Enemy,
            SideId::Enemy => SideId::Yours,
        }
    }

    /// The side's place in a list of both: 0 or 1.
    pub fn index(self) -> usize {
        usize::from(self.index_u8())
    }

    fn index_u8(self) -> u8 {
        match self {
            SideId::Yours => 0,
            SideId::Enemy => 1,
        }
    }
}

/// The name a pack keeps on its board from the moment it is added, whatever
/// is added, moved or removed around it. It is not a unit ID: the units are
/// numbered anew for every battle (R23.2).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct PackKey(pub u32);

/// One pack of a side.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BoardPack {
    /// The pack's name on this board.
    pub key: PackKey,
    /// The kind of its units.
    pub kind: UnitKind,
    /// Its centre.
    pub centre: Vec2,
    /// Whether it is rotated (R8.23).
    pub rotated: bool,
    /// Its level, 1 to 9 (R23.4).
    pub level: u8,
}

impl BoardPack {
    /// R8.24: the pack's box.
    pub fn pack_box(&self) -> Rect {
        pack_box(self.kind, self.centre, self.rotated)
    }
}

/// One card a side holds (R23.5). `kind` is the kind a template was added
/// with, or Cross-Training's; `tech` is Cross-Training's. Every other card
/// has neither.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BoardCard {
    /// The card.
    pub card: Card,
    /// The kind it was added with, for a template and for Cross-Training.
    pub kind: Option<UnitKind>,
    /// The tech it was added with, for Cross-Training.
    pub tech: Option<Tech>,
}

impl BoardCard {
    /// R23.14: the kind the card names: a template's, a variant's or
    /// Cross-Training's. `None` for every other card.
    pub fn names(&self) -> Option<UnitKind> {
        let row = card_row(self.card);
        if row.is_template() || self.card == Card::CrossTraining {
            self.kind
        } else if row.category == CardCategory::Variant {
            row.names
        } else {
            None
        }
    }
}

/// R23.5: whether `card` acts in a single battle: 37 of the 72 do. The
/// others do nothing in the sandbox and count in the total value alone.
pub fn acts_in_the_sandbox(card: Card) -> bool {
    matches!(
        card.number(),
        11..=17 | 25 | 36..=39 | 41..=64 | 71
    )
}

/// One army of a board (R23.1).
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Side {
    /// The packs, in the order they were added.
    pub packs: Vec<BoardPack>,
    /// The techs its kinds own, in the order they were added; a level of a
    /// tech is one more entry.
    pub techs: Vec<OwnedTech>,
    /// The cards it holds, in the order they were added.
    pub cards: Vec<BoardCard>,
    /// Its beacon, if one is drawn (R23.4).
    pub beacon: Option<PlannedBeacon>,
}

impl Side {
    /// The level the side owns `tech` at for `kind`; 0 when it does not.
    pub fn tech_level(&self, kind: UnitKind, tech: Tech) -> u8 {
        let wanted = OwnedTech { kind, tech };
        let count = self.techs.iter().filter(|&&owned| owned == wanted).count();
        u8::try_from(count).unwrap_or(u8::MAX)
    }

    /// R23.4: whether `kind` can own `tech` on this side: section 12.3
    /// lists it for the kind, or Cross-Training gives it.
    pub fn tech_applies(&self, kind: UnitKind, tech: Tech) -> bool {
        techs_for(kind).contains(&tech)
            || self.cards.iter().any(|held| {
                held.card == Card::CrossTraining
                    && held.kind == Some(kind)
                    && held.tech == Some(tech)
            })
    }

    /// R23.4: whether the side holds a card that lets it draw a beacon.
    pub fn may_have_beacon(&self) -> bool {
        self.cards
            .iter()
            .any(|held| matches!(held.card, Card::MobileBeacon | Card::CommandBeacon))
    }

    /// How many units the side's packs place.
    pub fn units(&self) -> u32 {
        self.packs
            .iter()
            .map(|placed| pack(placed.kind).size)
            .fold(0, u32::saturating_add)
    }

    /// How many packs of `kind` the side has.
    pub fn packs_of(&self, kind: UnitKind) -> u32 {
        let count = self
            .packs
            .iter()
            .filter(|placed| placed.kind == kind)
            .count();
        u32::try_from(count).unwrap_or(u32::MAX)
    }

    /// The place among the cards of `card`, added with `kind` where it is a
    /// template: R23.4 lets a side hold a card once, and a template once
    /// for each kind.
    pub(super) fn card_index(&self, card: Card, kind: Option<UnitKind>) -> Option<usize> {
        let template = card_row(card).is_template();
        self.cards
            .iter()
            .position(|held| held.card == card && (!template || held.kind == kind))
    }
}

/// A board (R23.1).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Board {
    /// The two armies: yours, then the enemy's.
    pub sides: [Side; 2],
    /// The wall layout, or [`WallLayoutId::NONE`].
    pub walls: WallLayoutId,
    /// The seed its battles are created with, 1 to 999,999,999 (R23.12).
    pub seed: u32,
    /// The key the next pack added gets: above every key in use.
    pub next_key: u32,
}

impl Default for Board {
    fn default() -> Board {
        Board::new()
    }
}

/// Why a board is not one of section 23.1. Each names what is at fault.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum BoardFault {
    /// The wall layout is not none or one of the duel's.
    Walls,
    /// The seed is not from 1 to 999,999,999.
    Seed,
    /// Two packs share a key, or one is not below `next_key`.
    Keys,
    /// More than 2,000 units.
    Units,
    /// A pack's level is not 1 to 9, or its kind cannot be placed.
    Pack(SideId),
    /// A pack stands where R8.24 does not allow it.
    Placement(SideId),
    /// A tech its kind cannot own, or at a level it does not have.
    Tech(SideId),
    /// A card held twice, or without the kind or tech it needs, or with
    /// one it does not take.
    Card(SideId),
    /// A beacon R20.25 does not allow.
    Beacon(SideId, BeaconFault),
    /// `sim` refuses the board as a situation.
    Situation(SituationFault),
}

impl Board {
    /// R23.1: a new board: no packs, techs or cards, no walls, no beacon,
    /// seed 1.
    pub fn new() -> Board {
        Board {
            sides: [Side::default(), Side::default()],
            walls: WallLayoutId::NONE,
            seed: 1,
            next_key: 1,
        }
    }

    /// One side.
    pub fn side(&self, side: SideId) -> &Side {
        match side {
            SideId::Yours => &self.sides[0],
            SideId::Enemy => &self.sides[1],
        }
    }

    /// One side, for changing.
    pub(super) fn side_mut(&mut self, side: SideId) -> &mut Side {
        match side {
            SideId::Yours => &mut self.sides[0],
            SideId::Enemy => &mut self.sides[1],
        }
    }

    /// How many units the board's packs place, both sides together.
    pub fn units(&self) -> u32 {
        self.sides[0].units().saturating_add(self.sides[1].units())
    }

    /// The pack named `key` and its side.
    pub fn pack(&self, key: PackKey) -> Option<(SideId, &BoardPack)> {
        SideId::BOTH.into_iter().find_map(|side| {
            self.side(side)
                .packs
                .iter()
                .find(|placed| placed.key == key)
                .map(|placed| (side, placed))
        })
    }

    /// Whether the two boards hold the same armies, walls and seed, packs
    /// in the same order, whatever the packs' keys.
    pub fn same_as(&self, other: &Board) -> bool {
        let same_side = |a: &Side, b: &Side| {
            a.techs == b.techs
                && a.cards == b.cards
                && a.beacon == b.beacon
                && a.packs.len() == b.packs.len()
                && a.packs.iter().zip(&b.packs).all(|(a, b)| {
                    (a.kind, a.centre, a.rotated, a.level) == (b.kind, b.centre, b.rotated, b.level)
                })
        };
        self.walls == other.walls
            && self.seed == other.seed
            && same_side(&self.sides[0], &other.sides[0])
            && same_side(&self.sides[1], &other.sides[1])
    }

    /// R23.2: the board as a situation of round 1: no kind banned, no
    /// offer, `gold` 0, each side's packs in the order they were added with
    /// experience 0, numbered anew from each side's first counter, and its
    /// techs and cards, each card as taken in round 1.
    pub fn situation(&self) -> Situation {
        let rules = MatchRules::standard();
        let mut situation = Situation::new(LayoutId::Duel, &rules, 1);
        situation.offer = StartingOffer::None;
        for side in SideId::BOTH {
            let Some(player) = situation.player_mut(side.slot()) else {
                continue;
            };
            let army = self.side(side);
            player.gold = 0;
            for placed in &army.packs {
                player.place(placed.kind, u32::from(placed.level), placed.centre);
                if let Some(last) = player.packs.last_mut() {
                    last.rotated = placed.rotated;
                }
            }
            player.techs.clone_from(&army.techs);
            for held in &army.cards {
                // R23.5: "where the situation must name a kind or a tech
                // for another card, it holds the first of section 12.1 and
                // of section 12.3, which the sandbox neither shows nor
                // reads".
                let row = card_row(held.card);
                let takes_kind = row.asks.kind || row.is_template() || held.card == Card::WildDrop;
                let kind = held.kind.or(takes_kind.then_some(UnitKind::ALL[0]));
                let tech = held.tech.or(row.asks.tech.then_some(Tech::ALL[0]));
                player.hold(held.card, kind, tech);
            }
        }
        situation
    }

    /// R23.2: the match state a battle of the board is created from: the
    /// situation, started with the rules a lobby starts on, and each side's
    /// beacon set "where a plan's would stand, after `sim`'s own check of
    /// R20.25". `Err` for a board `sim` refuses.
    pub fn match_state(&self) -> Result<MatchState, BoardFault> {
        let mut state = self
            .situation()
            .start(LayoutId::Duel, self.walls, MatchRules::standard())
            .map_err(BoardFault::Situation)?;
        for side in SideId::BOTH {
            let Some(beacon) = self.side(side).beacon else {
                continue;
            };
            let allowed = state
                .player(side.slot())
                .map_or(Err(BeaconFault::NoCard), |player| {
                    may_place_beacon(&state, player, &beacon)
                });
            allowed.map_err(|fault| BoardFault::Beacon(side, fault))?;
            if let Some(player) = state.player_mut(side.slot()) {
                player.beacon = Some(beacon);
            }
        }
        Ok(state)
    }

    /// Whether the board is one of section 23.1, within the limits of
    /// R23.4, and one `sim` takes as a situation; or what is at fault.
    pub fn check(&self) -> Result<(), BoardFault> {
        let allowed =
            self.walls == WallLayoutId::NONE || layout(LayoutId::Duel).allows_walls(self.walls);
        require(allowed, BoardFault::Walls)?;
        require((1..=HIGHEST_SEED).contains(&self.seed), BoardFault::Seed)?;
        let mut keys: Vec<PackKey> = self
            .sides
            .iter()
            .flat_map(|side| side.packs.iter().map(|placed| placed.key))
            .collect();
        let named = keys.len();
        keys.sort_unstable();
        keys.dedup();
        require(
            keys.len() == named && keys.iter().all(|key| key.0 < self.next_key),
            BoardFault::Keys,
        )?;
        require(self.units() <= MOST_UNITS, BoardFault::Units)?;
        let walls = blocked_rects(self.walls);
        for side in SideId::BOTH {
            let army = self.side(side);
            require(
                army.packs.iter().all(|placed| {
                    (1..=HIGHEST_LEVEL).contains(&placed.level) && !placed.kind.is_spawned_kind()
                }),
                BoardFault::Pack(side),
            )?;
            require(
                stands_validly(side, army, &walls),
                BoardFault::Placement(side),
            )?;
            require(cards_are_whole(army), BoardFault::Card(side))?;
            require(techs_are_whole(army), BoardFault::Tech(side))?;
        }
        self.match_state().map(|_| ())
    }
}

/// `fault` unless `holds`.
fn require(holds: bool, fault: BoardFault) -> Result<(), BoardFault> {
    if holds { Ok(()) } else { Err(fault) }
}

/// The deploy zone of `side` on the duel's arena.
pub(super) fn deploy_zone(side: SideId) -> Rect {
    layout(LayoutId::Duel)
        .seat(side.slot())
        .map_or(EMPTY, |seat| seat.deploy_zone)
}

/// A rectangle nothing fits in, for a seat the layout does not have.
const EMPTY: Rect = Rect {
    min: Vec2::ZERO,
    max: Vec2::ZERO,
};

/// R8.2: the blocked rectangles of the walls of `walls`; none without
/// walls.
pub(super) fn blocked_rects(walls: WallLayoutId) -> Vec<Rect> {
    wall_layout(walls)
        .into_iter()
        .flat_map(|row| row.walls)
        .map(blocked_rect)
        .collect()
}

/// R8.24: whether `placed`, a pack's box, stands validly for `side` beside
/// `others`, the boxes of the side's other packs, and `walls`.
pub(super) fn box_is_valid(side: SideId, placed: &Rect, others: &[Rect], walls: &[Rect]) -> bool {
    let zone = deploy_zone(side);
    let inside = placed.min.x >= zone.min.x
        && placed.min.y >= zone.min.y
        && placed.max.x <= zone.max.x
        && placed.max.y <= zone.max.y;
    inside
        && !others.iter().any(|other| rects_overlap(placed, other))
        && !walls.iter().any(|wall| rects_overlap(placed, wall))
}

/// R23.4, first point: every pack of `army` stands where R8.24 allows it.
fn stands_validly(side: SideId, army: &Side, walls: &[Rect]) -> bool {
    let boxes: Vec<Rect> = army.packs.iter().map(BoardPack::pack_box).collect();
    boxes.iter().enumerate().all(|(index, placed)| {
        let before = boxes.get(..index).unwrap_or_default();
        box_is_valid(side, placed, before, walls)
    })
}

/// R23.4: "a kind owns only the techs section 12.3 lists for it and the
/// one Cross-Training gives it, each up to its highest level".
fn techs_are_whole(army: &Side) -> bool {
    army.techs.iter().all(|owned| {
        !owned.kind.is_spawned_kind()
            && army.tech_applies(owned.kind, owned.tech)
            && army.tech_level(owned.kind, owned.tech) <= owned.tech.levels()
    })
}

/// R23.4: "a side holds a card once, one marked 'Again' too, and a template
/// card once for each kind it is open to"; R23.5: a template has its kind,
/// Cross-Training its kind and tech, and no other card has either.
fn cards_are_whole(army: &Side) -> bool {
    army.cards.iter().enumerate().all(|(index, held)| {
        let row = card_row(held.card);
        let asked_well = match (row.open_to, held.card) {
            (Some(open_to), _) => {
                held.tech.is_none() && held.kind.is_some_and(|kind| open_to.holds(kind))
            }
            (None, Card::CrossTraining) => match (held.kind, held.tech) {
                (Some(kind), Some(tech)) => can_be_cross_trained(kind, tech),
                _ => false,
            },
            (None, _) => held.kind.is_none() && held.tech.is_none(),
        };
        asked_well && army.card_index(held.card, held.kind) == Some(index)
    })
}

/// R23.6: the half turn about the arena's centre: (x, y) goes to (2,000 -
/// x, 3,500 - y).
pub(super) fn half_turned(point: Vec2) -> Vec2 {
    let arena = layout(LayoutId::Duel);
    Vec2 {
        x: arena.arena_width - point.x,
        y: arena.arena_height - point.y,
    }
}

/// R23.6: a beacon after the half turn: each of its three points.
pub(super) fn beacon_half_turned(beacon: &PlannedBeacon) -> PlannedBeacon {
    PlannedBeacon {
        centre: half_turned(beacon.centre),
        bend: half_turned(beacon.bend),
        end: half_turned(beacon.end),
    }
}

/// The half size of the box of a pack of `kind`, turned as `rotated` says.
pub(super) fn half_size(kind: UnitKind, rotated: bool) -> Vec2 {
    pack_box(kind, Vec2::ZERO, rotated).max
}
