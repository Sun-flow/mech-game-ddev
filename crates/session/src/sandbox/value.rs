//! What the sandbox's charts show (SPECS.md section 23.4): an army's total
//! value and its splits (R23.14), the value its living units carry
//! (R23.15) and the shares of damage (R23.16). `ui` only draws these
//! numbers (R23.17).

use sim::data::{CardCost, UnitKind, card_row, pack};
use sim::rules::tech_cost;
use sim::{BattleState, MatchState, PackId, Unit, UnitId};

use super::board::{Board, BoardCard, PackKey, Side, SideId};

/// R23.14: the four parts of a total value, in gold.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct ValueParts {
    /// The cost of each pack (section 12.2).
    pub units: u32,
    /// That cost once for each level above 1 (R17.10).
    pub levels: u32,
    /// For each kind, 200 for its first tech or tech level, 400 for its
    /// second and so on (R8.22).
    pub techs: u32,
    /// The cost of each card held (section 12.17).
    pub cards: u32,
}

impl ValueParts {
    /// The four parts together.
    pub fn total(&self) -> u32 {
        self.units
            .saturating_add(self.levels)
            .saturating_add(self.techs)
            .saturating_add(self.cards)
    }

    fn add(&mut self, other: ValueParts) {
        self.units = self.units.saturating_add(other.units);
        self.levels = self.levels.saturating_add(other.levels);
        self.techs = self.techs.saturating_add(other.techs);
        self.cards = self.cards.saturating_add(other.cards);
    }
}

/// How a chart is split (section 23.4).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Split {
    /// "Unit type": one row for each kind.
    UnitType,
    /// "Pack": one row for each pack.
    Pack,
}

/// What a row of a split stands for.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RowKey {
    /// A kind.
    Kind(UnitKind),
    /// A pack, named by its kind's pack name and `number`, its place from
    /// 1 among the side's packs of that kind in the order they were added,
    /// as "Rangers 2"; a kind with one pack has no number.
    Pack {
        /// The pack.
        key: PackKey,
        /// Its kind.
        kind: UnitKind,
        /// Its number among the side's packs of its kind, unless it is the
        /// only one.
        number: Option<u32>,
    },
    /// "Other cards": the cards that name no kind; in the alive value also
    /// what was paid for a kind without a pack.
    OtherCards,
    /// "Techs and cards": what belongs to no one pack.
    TechsAndCards,
}

/// One row of the split of the total value.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ValueRow {
    /// The row's side.
    pub side: SideId,
    /// What it stands for.
    pub key: RowKey,
    /// Its value, by part.
    pub parts: ValueParts,
}

/// One row of the split of the alive value.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AliveRow {
    /// The row's side.
    pub side: SideId,
    /// What it stands for.
    pub key: RowKey,
    /// The value its living units carry now.
    pub alive: u32,
    /// The value its units carried at the start.
    pub start: u32,
}

/// R23.16: the three measures of damage.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Measure {
    /// Damage dealt.
    Dealt,
    /// Damage soaked.
    Soaked,
    /// Kills.
    Kills,
}

impl Measure {
    /// The measure of one unit: for damage a raw `Fx` sum, as the
    /// statistics of R8.16 keep it, and for kills their number.
    fn of(self, unit: &Unit) -> i64 {
        match self {
            Measure::Dealt => unit.damage_dealt,
            Measure::Soaked => unit.damage_soaked,
            Measure::Kills => i64::from(unit.kills),
        }
    }
}

/// One row of a damage chart.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct DamageRow {
    /// The row's side.
    pub side: SideId,
    /// What it stands for.
    pub key: RowKey,
    /// Its measure: for damage a raw `Fx` sum, for kills their number.
    pub value: i64,
    /// Its share of its own side's total, in whole per cent, rounded to
    /// the nearest; 0 with a total of 0 (A285).
    pub share: u8,
}

/// R23.16: a damage chart: each side's total, as what the percentages are
/// of (A284), and the rows, highest first.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DamageChart {
    /// Each side's total of the measure: yours, then the enemy's.
    pub totals: [i64; 2],
    /// The rows of both sides.
    pub rows: Vec<DamageRow>,
}

/// R23.14: what `held` costs on `side`: its cost of section 12.17, "a free
/// one 0, and Veteran three quarters of its kind's pack cost for each pack
/// of that kind the side has". "No card changes a price here."
pub fn card_cost(side: &Side, held: &BoardCard) -> u32 {
    match card_row(held.card).cost {
        CardCost::Gold(gold) => gold,
        CardCost::PerPackOfKind { n, d } => held.kind.map_or(0, |kind| {
            let each = pack(kind).cost.saturating_mul(n) / d.max(1);
            each.saturating_mul(side.packs_of(kind))
        }),
    }
}

/// R23.14: what `side` paid for the techs of `kind`: 200 for the first
/// tech or tech level, 400 for the second, and so on (R8.22).
pub fn techs_cost(side: &Side, kind: UnitKind) -> u32 {
    let owned = side.techs.iter().filter(|owned| owned.kind == kind).count();
    (0..u32::try_from(owned).unwrap_or(u32::MAX))
        .map(tech_cost)
        .fold(0, u32::saturating_add)
}

/// What the side's cards that name `kind` cost together (R23.14).
fn cards_cost_of_kind(side: &Side, kind: UnitKind) -> u32 {
    side.cards
        .iter()
        .filter(|held| held.names() == Some(kind))
        .map(|held| card_cost(side, held))
        .fold(0, u32::saturating_add)
}

/// What the side's cards that name no kind cost together (R23.14).
fn other_cards_cost(side: &Side) -> u32 {
    side.cards
        .iter()
        .filter(|held| held.names().is_none())
        .map(|held| card_cost(side, held))
        .fold(0, u32::saturating_add)
}

/// R23.14: the units and levels of one pack: its cost, and that cost once
/// for each level above 1.
fn pack_parts(kind: UnitKind, level: u8) -> ValueParts {
    let cost = pack(kind).cost;
    ValueParts {
        units: cost,
        levels: cost.saturating_mul(u32::from(level.saturating_sub(1))),
        techs: 0,
        cards: 0,
    }
}

/// R23.14: the total value of `side`, by part: what it would have cost in
/// a match.
pub fn side_value(side: &Side) -> ValueParts {
    let mut parts = ValueParts::default();
    for placed in &side.packs {
        parts.add(pack_parts(placed.kind, placed.level));
    }
    for kind in UnitKind::ALL {
        parts.techs = parts.techs.saturating_add(techs_cost(side, kind));
    }
    for held in &side.cards {
        parts.cards = parts.cards.saturating_add(card_cost(side, held));
    }
    parts
}

/// R23.14: what goes to `kind` in the split by unit type: its packs'
/// units and levels, its techs, and the cards that name it.
fn kind_parts(side: &Side, kind: UnitKind) -> ValueParts {
    let mut parts = ValueParts::default();
    for placed in side.packs.iter().filter(|placed| placed.kind == kind) {
        parts.add(pack_parts(placed.kind, placed.level));
    }
    parts.techs = techs_cost(side, kind);
    parts.cards = cards_cost_of_kind(side, kind);
    parts
}

/// The kinds `side` has a row for in a split by unit type: those it has a
/// pack of, in the order of section 12.1.
fn kinds_fielded(side: &Side) -> impl Iterator<Item = UnitKind> + '_ {
    UnitKind::ALL
        .into_iter()
        .filter(|&kind| side.packs.iter().any(|placed| placed.kind == kind))
}

/// The rows of the side's packs for a split by pack, by kind in the order
/// of section 12.1 and then in the order added, each with its place among
/// the side's packs.
fn pack_keys(side: &Side) -> Vec<(usize, RowKey)> {
    let mut keys = Vec::with_capacity(side.packs.len());
    for kind in kinds_fielded(side) {
        let several = side.packs_of(kind) > 1;
        let of_kind = side
            .packs
            .iter()
            .enumerate()
            .filter(|(_, placed)| placed.kind == kind);
        for (number, (index, placed)) in (1u32..).zip(of_kind) {
            keys.push((
                index,
                RowKey::Pack {
                    key: placed.key,
                    kind,
                    number: several.then_some(number),
                },
            ));
        }
    }
    keys
}

/// R23.14: the total value of both sides split by `split`: "one list of
/// both sides' rows, highest first, by what it measures; on a tie your
/// army first, then the order of section 12.1, then the order added".
/// The rows of a side add up to its total.
pub fn value_rows(board: &Board, split: Split) -> Vec<ValueRow> {
    let mut rows = Vec::new();
    for side in SideId::BOTH {
        let army = board.side(side);
        let mut row = |key, parts: ValueParts| rows.push(ValueRow { side, key, parts });
        match split {
            Split::UnitType => {
                // "units, levels and techs go to their kind, as does a card
                // that names a kind", a kind without a pack too.
                for kind in UnitKind::ALL {
                    let parts = kind_parts(army, kind);
                    if parts.total() > 0 || army.packs_of(kind) > 0 {
                        row(RowKey::Kind(kind), parts);
                    }
                }
                let cards = other_cards_cost(army);
                if cards > 0 {
                    let parts = ValueParts {
                        cards,
                        ..ValueParts::default()
                    };
                    row(RowKey::OtherCards, parts);
                }
            }
            Split::Pack => {
                for (index, key) in pack_keys(army) {
                    if let Some(placed) = army.packs.get(index) {
                        row(key, pack_parts(placed.kind, placed.level));
                    }
                }
                let whole = side_value(army);
                let parts = ValueParts {
                    units: 0,
                    levels: 0,
                    ..whole
                };
                if parts.total() > 0 {
                    row(RowKey::TechsAndCards, parts);
                }
            }
        }
    }
    // The rows stand in the order of a tie; the sort keeps it.
    rows.sort_by_key(|row| std::cmp::Reverse(row.parts.total()));
    rows
}

/// R23.15: what one unit that starts a battle carries of its side's total
/// value: three whole numbers of gold.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Carry {
    /// The unit.
    pub(super) unit: UnitId,
    /// Its side.
    pub(super) side: SideId,
    /// Its pack's place among its side's packs.
    pub(super) pack: usize,
    /// Its kind.
    pub(super) kind: UnitKind,
    /// "Its share of its pack: the pack's cost, once for each level,
    /// spread evenly over the pack's units".
    pub(super) of_pack: u32,
    /// "Its share of its kind: what the side paid for the kind's techs and
    /// for the cards that name the kind".
    pub(super) of_kind: u32,
    /// "Its share of the rest: what the side's other cards cost, and the
    /// techs and cards of kinds it has no pack of".
    pub(super) of_rest: u32,
}

impl Carry {
    /// The three numbers together.
    pub(super) fn total(&self) -> u32 {
        self.of_pack
            .saturating_add(self.of_kind)
            .saturating_add(self.of_rest)
    }
}

/// R23.15: `total` spread over units in proportion to `weights`: "each
/// spread rounds a unit's share down, and the gold left over goes one each
/// to the first units". Weights that are all 0 count as equal.
fn spread(total: u32, weights: &[u32]) -> Vec<u32> {
    let sum: u64 = weights.iter().map(|&weight| u64::from(weight)).sum();
    let even = sum == 0;
    let sum = if even {
        u64::try_from(weights.len()).unwrap_or(u64::MAX)
    } else {
        sum
    };
    if sum == 0 {
        return Vec::new();
    }
    let mut shares: Vec<u32> = weights
        .iter()
        .map(|&weight| {
            let weight = if even { 1 } else { u64::from(weight) };
            u32::try_from(u64::from(total) * weight / sum).unwrap_or(u32::MAX)
        })
        .collect();
    let given: u64 = shares.iter().map(|&share| u64::from(share)).sum();
    let mut left = u64::from(total).saturating_sub(given);
    // Less is left than there are units, so one pass gives it all out.
    for share in &mut shares {
        if left == 0 {
            break;
        }
        *share = share.saturating_add(1);
        left -= 1;
    }
    shares
}

/// R23.15: what every unit that starts a battle of `board` carries, in ID
/// order; `state` is the match state the battle is created from, whose
/// packs are the board's in the same order, numbered for this battle.
pub(super) fn carries(board: &Board, state: &MatchState) -> Vec<Carry> {
    let mut all = Vec::new();
    for side in SideId::BOTH {
        let army = board.side(side);
        let Some(player) = state.player(side.slot()) else {
            continue;
        };
        // The side's units in ID order: pack after pack, as numbered.
        let mut units: Vec<Carry> = Vec::new();
        for (index, (placed, numbered)) in army.packs.iter().zip(&player.packs).enumerate() {
            let size = pack(placed.kind).size;
            let parts = pack_parts(placed.kind, placed.level);
            let weights = vec![1; usize::try_from(size).unwrap_or(0)];
            let shares = spread(parts.total(), &weights);
            for (offset, of_pack) in (0u32..).zip(shares) {
                units.push(Carry {
                    unit: UnitId(numbered.first_unit_id.0.saturating_add(offset)),
                    side,
                    pack: index,
                    kind: placed.kind,
                    of_pack,
                    of_kind: 0,
                    of_rest: 0,
                });
            }
        }
        units.sort_by_key(|carry| carry.unit);
        let mut rest = side_value(army).total();
        for kind in kinds_fielded(army) {
            let paid = techs_cost(army, kind).saturating_add(cards_cost_of_kind(army, kind));
            let of_kind: Vec<usize> = (0..units.len())
                .filter(|&at| units.get(at).is_some_and(|carry| carry.kind == kind))
                .collect();
            let weights: Vec<u32> = of_kind
                .iter()
                .filter_map(|&at| units.get(at).map(|carry| carry.of_pack))
                .collect();
            for (at, share) in of_kind.into_iter().zip(spread(paid, &weights)) {
                if let Some(carry) = units.get_mut(at) {
                    carry.of_kind = share;
                }
            }
        }
        for carry in &units {
            rest = rest.saturating_sub(carry.of_pack.saturating_add(carry.of_kind));
        }
        let weights: Vec<u32> = units.iter().map(|carry| carry.of_pack).collect();
        for (carry, share) in units.iter_mut().zip(spread(rest, &weights)) {
            carry.of_rest = share;
        }
        all.extend(units);
    }
    all.sort_by_key(|carry| carry.unit);
    all
}

/// Whether the unit `carry` is of lives in `battle`: "a reviving unit is
/// living and keeps what it carries".
fn lives(carry: &Carry, battle: &BattleState) -> bool {
    battle
        .units
        .binary_search_by_key(&carry.unit, |unit| unit.id)
        .ok()
        .and_then(|at| battle.units.get(at))
        .is_some_and(|unit| unit.alive)
}

/// R23.15: the alive value of each side in `battle`: what its living units
/// carry.
pub(super) fn alive_values(carries: &[Carry], battle: &BattleState) -> [u32; 2] {
    let mut alive = [0u32; 2];
    for carry in carries.iter().filter(|carry| lives(carry, battle)) {
        if let Some(sum) = alive.get_mut(carry.side.index()) {
            *sum = sum.saturating_add(carry.total());
        }
    }
    alive
}

/// R23.15: the alive value split by `split`: "split by unit type, a living
/// unit's first two numbers go to its kind, and the third ones are the row
/// 'Other cards' ...; split by pack, its first number goes to its pack,
/// and the other two are the row 'Techs and cards'". Each row has what it
/// carried at the start too.
pub(super) fn alive_rows(
    board: &Board,
    carries: &[Carry],
    battle: &BattleState,
    split: Split,
) -> Vec<AliveRow> {
    let mut rows = Vec::new();
    for side in SideId::BOTH {
        let army = board.side(side);
        let own: Vec<(&Carry, bool)> = carries
            .iter()
            .filter(|carry| carry.side == side)
            .map(|carry| (carry, lives(carry, battle)))
            .collect();
        // The sum of `part` over the side's units that `of` holds for: all
        // of them, and the living.
        let sums = |of: &dyn Fn(&Carry) -> bool, part: &dyn Fn(&Carry) -> u32| {
            let mut start = 0u32;
            let mut alive = 0u32;
            for (carry, living) in own.iter().filter(|(carry, _)| of(carry)) {
                start = start.saturating_add(part(carry));
                if *living {
                    alive = alive.saturating_add(part(carry));
                }
            }
            (alive, start)
        };
        let mut row = |key, (alive, start): (u32, u32)| {
            rows.push(AliveRow {
                side,
                key,
                alive,
                start,
            });
        };
        match split {
            Split::UnitType => {
                for kind in kinds_fielded(army) {
                    let of_kind = |carry: &Carry| carry.kind == kind;
                    let part = |carry: &Carry| carry.of_pack.saturating_add(carry.of_kind);
                    row(RowKey::Kind(kind), sums(&of_kind, &part));
                }
                let rest = sums(&|_| true, &|carry| carry.of_rest);
                if rest.1 > 0 {
                    row(RowKey::OtherCards, rest);
                }
            }
            Split::Pack => {
                for (index, key) in pack_keys(army) {
                    let of_pack = |carry: &Carry| carry.pack == index;
                    row(key, sums(&of_pack, &|carry| carry.of_pack));
                }
                let part = |carry: &Carry| carry.of_kind.saturating_add(carry.of_rest);
                let rest = sums(&|_| true, &part);
                if rest.1 > 0 {
                    row(RowKey::TechsAndCards, rest);
                }
            }
        }
    }
    rows.sort_by_key(|row| std::cmp::Reverse(row.alive));
    rows
}

/// R23.16: the chart of `measure` in `battle`, split by `split`: "a
/// spawned unit counting for its pack and for that pack's kind". `packs`
/// holds each side's pack IDs of this battle, in the order of the board's
/// packs.
pub(super) fn damage_chart(
    board: &Board,
    packs: &[Vec<PackId>; 2],
    battle: &BattleState,
    measure: Measure,
    split: Split,
) -> DamageChart {
    let mut totals = [0i64; 2];
    let mut rows = Vec::new();
    for side in SideId::BOTH {
        let army = board.side(side);
        let ids = packs.get(side.index()).map_or(&[][..], Vec::as_slice);
        // Each pack's measure, by its place among the side's packs.
        let mut by_pack = vec![0i64; army.packs.len()];
        for unit in battle.units.iter().filter(|unit| unit.owner == side.slot()) {
            let place = ids.iter().position(|&id| id == unit.pack_id);
            if let Some(sum) = place.and_then(|place| by_pack.get_mut(place)) {
                *sum = sum.saturating_add(measure.of(unit));
            }
        }
        let total = by_pack
            .iter()
            .fold(0i64, |sum, &value| sum.saturating_add(value));
        if let Some(sum) = totals.get_mut(side.index()) {
            *sum = total;
        }
        let mut row = |key, value: i64| {
            rows.push(DamageRow {
                side,
                key,
                value,
                share: share_of(value, total),
            });
        };
        match split {
            Split::UnitType => {
                for kind in kinds_fielded(army) {
                    let value = army
                        .packs
                        .iter()
                        .zip(&by_pack)
                        .filter(|(placed, _)| placed.kind == kind)
                        .fold(0i64, |sum, (_, &value)| sum.saturating_add(value));
                    row(RowKey::Kind(kind), value);
                }
            }
            Split::Pack => {
                for (index, key) in pack_keys(army) {
                    row(key, by_pack.get(index).copied().unwrap_or(0));
                }
            }
        }
    }
    rows.sort_by_key(|row| std::cmp::Reverse(row.value));
    DamageChart { totals, rows }
}

/// R23.16: `value` as a share of `total`, "rounded to the nearest whole
/// per cent; with a total of 0 the share is 0%".
fn share_of(value: i64, total: i64) -> u8 {
    if total <= 0 || value <= 0 {
        return 0;
    }
    let (value, total) = (i128::from(value), i128::from(total));
    let share = (value * 200 + total) / (total * 2);
    u8::try_from(share.min(100)).unwrap_or(100)
}

#[cfg(test)]
mod tests {
    use super::{share_of, spread};

    /// R23.15: "each spread rounds a unit's share down, and the gold left
    /// over goes one each to the first units".
    #[test]
    fn r23_15_a_spread_gives_out_exactly_the_total() {
        assert_eq!(spread(200, &[1, 1, 1]), [67, 67, 66]);
        assert_eq!(
            spread(100, &[1; 18]),
            [[6; 10].as_slice(), &[5; 8]].concat()
        );
        assert_eq!(
            spread(600, &[67, 67, 66, 67, 67, 66, 67, 67, 66]),
            [67, 67, 66, 67, 67, 66, 67, 67, 66]
        );
        assert_eq!(spread(7, &[0, 0, 0]), [3, 2, 2]);
        assert_eq!(spread(7, &[]), Vec::<u32>::new());
        assert_eq!(spread(0, &[5, 5]), [0, 0]);
    }

    /// R23.16: "rounded to the nearest whole per cent; with a total of 0
    /// the share is 0%".
    #[test]
    fn r23_16_a_share_is_rounded_to_the_nearest_per_cent() {
        assert_eq!(share_of(1, 3), 33);
        assert_eq!(share_of(2, 3), 67);
        assert_eq!(share_of(1, 200), 1);
        assert_eq!(share_of(1, 201), 0);
        assert_eq!(share_of(5, 5), 100);
        assert_eq!(share_of(0, 0), 0);
        assert_eq!(share_of(4, 0), 0);
    }
}
