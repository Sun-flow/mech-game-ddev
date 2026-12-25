//! A side of a balance battle: its packs and techs, and where its packs
//! stand. The battle is created exactly as a match creates one (R8.14),
//! from a match state that holds both sides.

use sim::data::{CardCategory, card_row, layout, pack, techs_for};
use sim::rules::{HeldCard, MatchState, OwnedTech, check_placement, new_match, tech_cost};
use sim::scenario::place_pack;
use sim::state::create_battle;
use sim::{BattleState, Card, Fx, LayoutId, Rng, Slot, Tech, UnitKind, Vec2, WallLayoutId};

/// Packs of one kind that a side fields alike: at one level, in the kind's
/// line or on the flank.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Packs {
    /// The kind.
    pub kind: UnitKind,
    /// How many packs.
    pub count: u32,
    /// The level of each (R17.6): 1 unless a suite file says otherwise.
    pub level: u32,
    /// Whether they stand on the flank, beside the lines (section 13.5).
    pub flank: bool,
}

impl Packs {
    /// `count` packs of `kind` at level 1, in the kind's line.
    pub fn plain(kind: UnitKind, count: u32) -> Packs {
        Packs {
            kind,
            count,
            level: 1,
            flank: false,
        }
    }

    /// The gold they cost: a pack's cost for the pack and again for each
    /// level above 1 (R17.10).
    pub fn cost(&self) -> u32 {
        pack(self.kind).cost * self.count * self.level
    }
}

/// One side's army: packs of each kind, and the techs it owns.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Side {
    /// Its packs, in the order given.
    pub packs: Vec<Packs>,
    /// Kinds placed in another line than [`line_of`] gives them.
    pub lines: Vec<(UnitKind, usize)>,
    /// Owned techs, in the order given; a tech the kind cannot have is
    /// dropped when the battle is built.
    pub techs: Vec<(UnitKind, Tech)>,
    /// Reinforcement cards it holds, in the order taken (section 13.5).
    pub cards: Vec<SideCard>,
}

/// A reinforcement card a side holds, with its kind for a template
/// (section 13.5). It costs nothing here: `balance` measures what a card
/// adds to an army, not what it costs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SideCard {
    /// The card.
    pub card: Card,
    /// The kind a template is held for, `None` for any other card.
    pub kind: Option<UnitKind>,
}

impl SideCard {
    /// The card a text `NAME[:KIND]` names; the error says what is wrong
    /// with it. "KIND [is] a kind the template is open to, which a template
    /// needs and no other card may have", and "only a card that changes a
    /// battle by being held is accepted".
    pub fn named(text: &str) -> Result<SideCard, String> {
        let (name, kind) = match text.split_once(':') {
            Some((name, kind)) => (name, Some(kind)),
            None => (text, None),
        };
        let card = Card::ALL
            .into_iter()
            .find(|card| card.identifier() == name)
            .ok_or_else(|| format!("no card \"{name}\""))?;
        if !changes_a_battle(card) {
            return Err(format!(
                "the card {name} changes no battle by being held: write what it gives as packs, levels or techs"
            ));
        }
        let kind = kind
            .map(|kind| kind_named(kind).ok_or_else(|| format!("no kind \"{kind}\"")))
            .transpose()?;
        match (card_row(card).open_to, kind) {
            (Some(_), None) => Err(format!("the card {name} needs a kind, as {name}:KIND")),
            (None, Some(_)) => Err(format!("the card {name} takes no kind")),
            (Some(open_to), Some(kind)) if !open_to.holds(kind) => Err(format!(
                "the card {name} is not open to {}",
                kind.name().to_lowercase()
            )),
            _ => Ok(SideCard { card, kind }),
        }
    }

    /// The card as a label writes it: `improved:Ranger`, `munitions`.
    fn label(&self) -> String {
        let name = self.card.identifier();
        self.kind.map_or_else(
            || name.to_string(),
            |kind| format!("{name}:{}", kind.name()),
        )
    }
}

/// Section 13.5: whether holding `card` changes a battle: "the kind
/// upgrades but Elite and Veteran, Mass-Produced, the army-wide cards but
/// Drilled Crews, and the variants".
fn changes_a_battle(card: Card) -> bool {
    match card_row(card).category {
        CardCategory::KindUpgrade => !matches!(card, Card::Elite | Card::Veteran),
        CardCategory::ArmyWide => card != Card::DrilledCrews,
        CardCategory::Variant => true,
        CardCategory::Economy => card == Card::MassProduced,
        CardCategory::UnitDrop | CardCategory::Deployment | CardCategory::TechAndVeterancy => false,
    }
}

impl Side {
    /// Gives the side `card`: "a side holds one once for each kind: a card
    /// given again adds nothing".
    pub fn hold(&mut self, card: SideCard) {
        if !self.cards.contains(&card) {
            self.cards.push(card);
        }
    }

    /// The side with `packs`, each kind in its own line, and no techs.
    pub fn of_packs(packs: Vec<(UnitKind, u32)>) -> Side {
        Side {
            packs: packs
                .into_iter()
                .map(|(kind, count)| Packs::plain(kind, count))
                .collect(),
            ..Side::default()
        }
    }

    /// `count` packs of `kind`, no techs.
    pub fn mono(kind: UnitKind, count: u32) -> Side {
        Side::of_packs(vec![(kind, count)])
    }

    /// The gold the side costs: its packs with their levels, and its techs
    /// at the price of section 12.4 (200 + 200 for each tech already owned
    /// for that kind).
    pub fn cost(&self) -> u32 {
        let packs: u32 = self.packs.iter().map(Packs::cost).sum();
        let techs: u32 = (0..self.techs.len())
            .map(|index| tech_price(&self.techs[..index], self.techs[index].0))
            .sum();
        packs + techs
    }

    /// A short label: `3xStriker+Striker:range_boost`; packs above level
    /// 1 end in `.L` and their level, packs on the flank in `.flank`. Its
    /// cards come last, as `improved:Ranger`.
    pub fn label(&self) -> String {
        let mut parts: Vec<String> = self
            .packs
            .iter()
            .filter(|packs| packs.count > 0)
            .map(|packs| {
                let level = if packs.level > 1 {
                    format!(".L{}", packs.level)
                } else {
                    String::new()
                };
                let flank = if packs.flank { ".flank" } else { "" };
                format!("{}x{}{level}{flank}", packs.count, packs.kind.name())
            })
            .collect();
        parts.extend(
            self.techs
                .iter()
                .map(|&(kind, tech)| format!("{}:{}", kind.name(), tech.identifier())),
        );
        parts.extend(self.cards.iter().map(SideCard::label));
        parts.join("+")
    }
}

impl Side {
    /// The line the side places `kind` in.
    pub fn line(&self, kind: UnitKind) -> usize {
        self.lines
            .iter()
            .find(|&&(k, _)| k == kind)
            .map_or_else(|| line_of(kind), |&(_, line)| line.min(2))
    }
}

/// The price of one more tech for `kind` for a side that owns `owned`:
/// that of R8.22 for the techs it already owns for that kind.
pub fn tech_price(owned: &[(UnitKind, Tech)], kind: UnitKind) -> u32 {
    let for_kind = owned.iter().filter(|&&(other, _)| other == kind).count();
    tech_cost(u32::try_from(for_kind).unwrap_or(0))
}

/// The kind named `name` (case ignored).
pub fn kind_named(name: &str) -> Option<UnitKind> {
    UnitKind::ALL
        .into_iter()
        .find(|&kind| kind.name().eq_ignore_ascii_case(name))
}

/// The tech whose identifier is `name`.
pub fn tech_named(name: &str) -> Option<Tech> {
    Tech::ALL
        .into_iter()
        .find(|&tech| tech.identifier() == name)
}

/// Which line of the formation a kind stands in: 0 is the front.
///
/// Melee kinds, the armoured Dragoon and the fast Scout stand in front;
/// the middle-range shooters and the Shield, whose barrier covers them,
/// behind them; the long-range kinds at the back.
pub fn line_of(kind: UnitKind) -> usize {
    match kind {
        UnitKind::Sentinel
        | UnitKind::Bruiser
        | UnitKind::Berserker
        | UnitKind::Chaff
        | UnitKind::Dragoon
        | UnitKind::Scout => 0,
        // The Seeder stands in the middle line with the Striker (section
        // 17.11).
        UnitKind::Striker
        | UnitKind::Skirmisher
        | UnitKind::Interceptor
        | UnitKind::Shield
        | UnitKind::Seeder
        // The Summoner stands in the middle line, with the Shield, as its
        // role says (section 13.5).
        | UnitKind::Summoner => 1,
        // No side places a Thrall (R21.13); its row is the front's.
        UnitKind::Thrall => 0,
        // The Echo stands in the back line with the Ranger (section 17.11).
        UnitKind::Ranger | UnitKind::Artillery | UnitKind::Sniper | UnitKind::Echo => 2,
    }
}

/// The battle's layout: the two sides of a duel.
const LAYOUT: LayoutId = LayoutId::Duel;

/// The match's round: the one `place_pack` gives every pack.
const ROUND: u32 = 1;

/// The x of the middle line of the duel arena, between the two zones.
const MIDDLE_X: i32 = 1_000;

/// The least distance from the middle line to the front edge of each line,
/// front line first: the front lines start 160 apart, and a long-range
/// army stands back even when it has no front line.
const LINE_DEPTHS: [i32; 3] = [80, 160, 260];

/// The gap between two lines, and between two packs of a line.
const GAP: i32 = 10;

/// How far beyond the end of the side's longest line its flank starts.
const FLANK_GAP: i32 = 300;

/// The y of the middle of the arena, where each line is centred.
const MIDDLE_Y: i32 = 1_750;

/// How far, at most, a line's centre is moved along y by the seed.
const JITTER_Y: u64 = 40;

/// The longest a line may be along y before the next packs start a new
/// line behind it.
const LONGEST_LINE: i32 = 1_560;

/// The match state with both sides placed in formation, and the battle
/// created from it with `seed` as round seed.
///
/// `a` is in slot `a_slot` (0 or 1) and `b` in the other. Each pack is
/// rotated, so that its long side runs along the front. Each line is filled
/// from the middle outwards, alternating sides, its centre moved by up to
/// 40 by the seed. A pack that cannot be placed (a wall) is moved back in
/// steps of 10; a pack of a line that still finds no place is left out,
/// and a pack of the flank that finds none is the error [`NoPlace`]
/// (section 13.5). Each line's front edge is at least its depth of
/// [`LINE_DEPTHS`] from the middle line, and behind the line before it.
pub fn build_battle(
    a: &Side,
    b: &Side,
    a_slot: u8,
    walls: u8,
    seed: u64,
) -> Result<BattleState, NoPlace> {
    let wall_layout = if layout(LAYOUT).allows_walls(WallLayoutId(walls)) {
        WallLayoutId(walls)
    } else {
        WallLayoutId::NONE
    };
    let mut state = new_match(LAYOUT, wall_layout);
    state.round = ROUND;
    let mut rng = Rng::from_seed(seed);
    let sides = if a_slot == 0 { [a, b] } else { [b, a] };
    for (index, side) in sides.into_iter().enumerate() {
        let slot = Slot(u8::try_from(index).unwrap_or(0));
        place_side(&mut state, slot, side, &mut rng)?;
        if let Some(player) = state.player_mut(slot) {
            player.techs = owned_techs(side);
            player.cards = held_cards(side);
        }
    }
    Ok(create_battle(&state, seed))
}

/// A pack of the flank that has no valid place (R8.24): its row runs out
/// of the deploy zone, or a wall stands there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoPlace {
    /// The pack's kind.
    pub kind: UnitKind,
}

/// The side's techs that its kinds can have, in the order given.
fn owned_techs(side: &Side) -> Vec<OwnedTech> {
    side.techs
        .iter()
        .filter(|&&(kind, tech)| techs_for(kind).contains(&tech))
        .map(|&(kind, tech)| OwnedTech { kind, tech })
        .collect()
}

/// The side's cards, "held as if taken this round" (section 13.5).
fn held_cards(side: &Side) -> Vec<HeldCard> {
    side.cards
        .iter()
        .map(|&SideCard { card, kind }| HeldCard {
            card,
            kind,
            tech: None,
            round: ROUND,
            used: false,
        })
        .collect()
}

/// One pack to place: its kind and its level.
type Placing = (UnitKind, u32);

/// Places the packs of one side for the player in `slot`, line by line,
/// then those of the flank: a row of their own at the front line's depth,
/// on the side of larger y, the first [`FLANK_GAP`] beyond the furthest
/// any line of the side reaches along y and each further one [`GAP`]
/// beyond the one before. The seed moves the lines and, with them, where
/// the flank starts. A pack of the flank that finds no place is an error.
fn place_side(
    state: &mut MatchState,
    slot: Slot,
    side: &Side,
    rng: &mut Rng,
) -> Result<(), NoPlace> {
    let placings = |wanted: &dyn Fn(&Packs) -> bool| -> Vec<Placing> {
        side.packs
            .iter()
            .filter(|packs| wanted(packs))
            .flat_map(|packs| std::iter::repeat_n((packs.kind, packs.level), packs.count as usize))
            .collect()
    };
    // Depth of the front edge of the next row, from the middle line.
    let mut depth = 0;
    // The largest y any line reaches: where the flank's side of the lines
    // ends. A side without lines has its flank beside the arena's middle.
    let mut reach = MIDDLE_Y;
    for (line, &least) in LINE_DEPTHS.iter().enumerate() {
        let in_line = placings(&|packs| !packs.flank && side.line(packs.kind) == line);
        if in_line.is_empty() {
            continue;
        }
        depth = depth.max(least);
        let jitter = i32::try_from(rng.next_u64() % (2 * JITTER_Y + 1)).unwrap_or(0)
            - i32::try_from(JITTER_Y).unwrap_or(0);
        for row in split_rows(&in_line) {
            let row_depth = row
                .iter()
                .map(|&(kind, _)| along_x(kind))
                .max()
                .unwrap_or(0);
            for ((kind, level), y) in row_positions(&row, MIDDLE_Y + jitter) {
                // The pack's centre, `depth` + half its depth from the middle.
                let behind = depth + along_x(kind) / 2;
                // A pack of a line that finds no place is left out.
                let _ = place_at(state, slot, (kind, level), behind, y);
                reach = reach.max(y + along_y(kind) / 2);
            }
            depth += row_depth + GAP;
        }
    }
    let mut edge = reach + FLANK_GAP;
    for (kind, level) in placings(&|packs| packs.flank) {
        let behind = LINE_DEPTHS[0] + along_x(kind) / 2;
        if !place_at(state, slot, (kind, level), behind, edge + along_y(kind) / 2) {
            return Err(NoPlace { kind });
        }
        edge += along_y(kind) + GAP;
    }
    Ok(())
}

/// Places one rotated pack at its level, `behind` from the middle line at
/// `y`, or further back where that is not a valid place ([`find_place`]);
/// a pack that finds no place is left out, and the answer is false.
fn place_at(
    state: &mut MatchState,
    slot: Slot,
    (kind, level): Placing,
    behind: i32,
    y: i32,
) -> bool {
    let Some(centre) = find_place(state, slot, kind, behind, y) else {
        return false;
    };
    place_pack(state, slot, kind, centre, true);
    if let Some(placed) = state
        .player_mut(slot)
        .and_then(|player| player.packs.last_mut())
    {
        placed.level = level.max(1);
    }
    true
}

/// The packs of one line split into rows no longer than [`LONGEST_LINE`].
fn split_rows(placings: &[Placing]) -> Vec<Vec<Placing>> {
    let mut rows: Vec<Vec<Placing>> = vec![Vec::new()];
    let mut length = 0;
    for &placing in placings {
        let extent = along_y(placing.0) + GAP;
        if length + extent > LONGEST_LINE && !rows.last().is_none_or(Vec::is_empty) {
            rows.push(Vec::new());
            length = 0;
        }
        length += extent;
        if let Some(row) = rows.last_mut() {
            row.push(placing);
        }
    }
    rows
}

/// The y of each pack's centre in a row centred on `centre_y`: the first
/// pack in the middle, then one on each side in turn.
fn row_positions(row: &[Placing], centre_y: i32) -> Vec<(Placing, i32)> {
    let mut low = centre_y; // lowest y taken so far
    let mut high = centre_y; // highest y taken so far
    let mut out = Vec::with_capacity(row.len());
    for (index, &placing) in row.iter().enumerate() {
        let extent = along_y(placing.0);
        let y = if index == 0 {
            low = centre_y - extent / 2;
            high = low + extent;
            centre_y
        } else if index % 2 == 1 {
            let y = high + GAP + extent / 2;
            high += GAP + extent;
            y
        } else {
            let y = low - GAP - extent / 2;
            low -= GAP + extent;
            y
        };
        out.push((placing, y));
    }
    out
}

/// A valid centre (R8.24) for one more pack of `kind` of the player in
/// `slot`, `behind` from the middle line at `y`, moved back in steps of 10
/// until valid, ten tries at most.
fn find_place(state: &MatchState, slot: Slot, kind: UnitKind, behind: i32, y: i32) -> Option<Vec2> {
    for step in 0..10 {
        let back = behind + step * 10;
        let x = if slot.0 == 0 {
            MIDDLE_X - back
        } else {
            MIDDLE_X + back
        };
        let centre = Vec2 {
            x: Fx::from_int(x),
            y: Fx::from_int(y),
        };
        if check_placement(state, slot, &[], kind, centre, true).is_ok() {
            return Some(centre);
        }
    }
    None
}

/// A rotated pack's extent along x (towards the enemy), rounded up.
fn along_x(kind: UnitKind) -> i32 {
    pack(kind).height.ceil()
}

/// A rotated pack's extent along y (along the front), rounded up.
fn along_y(kind: UnitKind) -> i32 {
    pack(kind).width.ceil()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cost_counts_packs_and_rising_tech_prices() {
        let side = Side {
            techs: vec![
                (UnitKind::Striker, Tech::RangeBoost),
                (UnitKind::Striker, Tech::RapidFire),
                (UnitKind::Artillery, Tech::BlastRadius),
            ],
            ..Side::of_packs(vec![(UnitKind::Striker, 3), (UnitKind::Artillery, 1)])
        };
        assert_eq!(side.cost(), 600 + 300 + 200 + 400 + 200);
    }

    #[test]
    fn every_pack_of_a_large_army_is_placed() {
        let a = Side::mono(UnitKind::Chaff, 12);
        let b = Side::mono(UnitKind::Dragoon, 6);
        let battle = build_battle(&a, &b, 0, 0, 1).expect("no flank");
        let count = |slot: u8| battle.units.iter().filter(|u| u.owner.0 == slot).count();
        assert_eq!(count(0), 12 * 18);
        assert_eq!(count(1), 6 * 4);
    }

    #[test]
    fn names_round_trip() {
        for kind in UnitKind::ALL {
            assert_eq!(kind_named(kind.name()), Some(kind));
        }
        for tech in Tech::ALL {
            assert_eq!(tech_named(tech.identifier()), Some(tech));
        }
    }

    /// Section 13.5: "`balance` places the Echo in the back line with the
    /// Ranger and the Seeder in the middle line with the Striker".
    #[test]
    fn section_13_5_the_echo_stands_in_the_back_line_and_the_seeder_in_the_middle_line() {
        assert_eq!(line_of(UnitKind::Echo), line_of(UnitKind::Ranger));
        assert_eq!(line_of(UnitKind::Echo), 2);
        assert_eq!(line_of(UnitKind::Seeder), line_of(UnitKind::Striker));
        assert_eq!(line_of(UnitKind::Seeder), 1);
    }

    /// Section 13.5: a pack with `"level": N` is created at that level, and
    /// costs its pack's cost once per level (R17.10).
    #[test]
    fn section_13_5_a_pack_with_a_level_is_created_at_that_level_and_costs_it() {
        let a = Side {
            packs: vec![
                Packs::plain(UnitKind::Striker, 1),
                Packs {
                    level: 2,
                    ..Packs::plain(UnitKind::Echo, 2)
                },
            ],
            ..Side::default()
        };
        assert_eq!(a.cost(), 200 + 2 * 200 * 2);
        assert_eq!(a.label(), "1xstriker+2xecho.L2");
        let battle = build_battle(&a, &Side::mono(UnitKind::Chaff, 1), 0, 0, 1).expect("no flank");
        let levels = |kind: UnitKind| -> Vec<u8> {
            battle
                .units
                .iter()
                .filter(|unit| unit.owner.0 == 0 && unit.kind == kind)
                .map(|unit| unit.level)
                .collect()
        };
        assert_eq!(levels(UnitKind::Striker), vec![1; 3]);
        // Two packs of one Echo each.
        assert_eq!(levels(UnitKind::Echo), vec![2; 2]);
        let echo = battle
            .units
            .iter()
            .find(|unit| unit.kind == UnitKind::Echo)
            .expect("an Echo");
        // R17.7: HP doubles at level 2.
        assert_eq!(battle.stats_of(echo).max_hp, Fx::from_int(3_600));
    }

    /// Section 13.5: packs on the flank stand in a row of their own at the
    /// front line's depth, on the side of larger y, the first 300 beyond
    /// the furthest any line of the side reaches and each further one 10
    /// beyond the one before; the lines stand as they do without them.
    #[test]
    fn section_13_5_a_flank_pack_stands_beside_the_lines_at_the_front_depth() {
        let lines = vec![(UnitKind::Sentinel, 2), (UnitKind::Artillery, 1)];
        let plain = Side::of_packs(lines.clone());
        let mut flanked = Side::of_packs(lines);
        flanked.packs.push(Packs {
            flank: true,
            ..Packs::plain(UnitKind::Berserker, 2)
        });
        let enemy = Side::mono(UnitKind::Chaff, 1);
        for (slot, seed) in [(0u8, 1u64), (1, 7)] {
            let without = build_battle(&plain, &enemy, slot, 0, seed).expect("no flank");
            let with = build_battle(&flanked, &enemy, slot, 0, seed).expect("a place");
            let of_side = |battle: &BattleState, flank: bool| -> Vec<Vec2> {
                battle
                    .units
                    .iter()
                    .filter(|unit| unit.owner.0 == slot)
                    .filter(|unit| (unit.kind == UnitKind::Berserker) == flank)
                    .map(|unit| unit.pos)
                    .collect()
            };
            assert_eq!(of_side(&with, false), of_side(&without, false));
            let reach = of_side(&with, false)
                .iter()
                .map(|pos| pos.y)
                .max()
                .expect("units in the lines");
            let berserkers = of_side(&with, true);
            assert_eq!(
                berserkers.len(),
                2 * pack(UnitKind::Berserker).size as usize
            );
            let lowest = berserkers.iter().map(|pos| pos.y).min().expect("placed");
            // The pack's edge is 300 beyond the lines' furthest pack edge,
            // so its units are at least that far beyond their units.
            assert!(lowest >= reach + Fx::from_int(FLANK_GAP), "slot {slot}");
            assert!(lowest < reach + Fx::from_int(FLANK_GAP + 60), "slot {slot}");
            // The front line's depth: no unit further than its pack's
            // depth behind the 80 of the front line.
            let deepest = LINE_DEPTHS[0] + along_x(UnitKind::Berserker);
            for pos in &berserkers {
                let from_x = pos.x - Fx::from_int(MIDDLE_X);
                let from_middle = Fx::from_raw(from_x.raw().abs());
                assert!(from_middle >= Fx::from_int(LINE_DEPTHS[0]), "slot {slot}");
                assert!(from_middle <= Fx::from_int(deepest), "slot {slot}");
            }
        }
    }

    /// The packs of slot 0 after `side` is placed with `seed`: each pack's
    /// kind with the lowest and the highest y of its box.
    fn placed_boxes(side: &Side, seed: u64) -> Result<Vec<(UnitKind, i32, i32)>, NoPlace> {
        let mut state = new_match(LAYOUT, WallLayoutId::NONE);
        state.round = ROUND;
        place_side(&mut state, Slot(0), side, &mut Rng::from_seed(seed))?;
        let packs = &state.player(Slot(0)).expect("slot 0").packs;
        Ok(packs
            .iter()
            .map(|placed| {
                let half = Fx::from_int(along_y(placed.kind)).ratio(1, 2);
                let whole = |value: Fx| value.raw() / Fx::ONE.raw();
                (
                    placed.kind,
                    whole(placed.centre.y - half),
                    whole(placed.centre.y + half),
                )
            })
            .collect())
    }

    /// Section 13.5: "the first pack's near edge 300 beyond the furthest
    /// any line of their side reaches along the front" and "the seed moves
    /// them only with the lines": the gap is 300 from the lines' edge on
    /// the flank's own side, whichever way the seed moved each line, also
    /// when it moved every line away from the flank. Each line here has an
    /// odd number of packs, so it reaches as far on each side of its
    /// centre, and a line moved away from the flank ends further from the
    /// arena's middle on the other side than on the flank's.
    #[test]
    fn section_13_5_the_flank_starts_300_beyond_the_lines_whichever_way_the_seed_moves_them() {
        let mut side = Side::of_packs(vec![(UnitKind::Sentinel, 3), (UnitKind::Artillery, 1)]);
        side.packs.push(Packs {
            flank: true,
            ..Packs::plain(UnitKind::Berserker, 2)
        });
        // Seeds whose lines all moved towards smaller y, and the others.
        let mut moved_away = 0;
        let mut moved_towards = 0;
        for seed in 1..=40 {
            let boxes = placed_boxes(&side, seed).expect("a place");
            let in_lines = || {
                boxes
                    .iter()
                    .filter(|&&(kind, _, _)| kind != UnitKind::Berserker)
            };
            let flank: Vec<_> = boxes
                .iter()
                .filter(|&&(kind, _, _)| kind == UnitKind::Berserker)
                .collect();
            assert_eq!((in_lines().count(), flank.len()), (4, 2), "seed {seed}");
            let reach = in_lines().map(|&(_, _, high)| high).max().expect("lines");
            // A pack's box is cut to whole numbers here, and the formation
            // halves an odd extent downwards: 1 at most between them.
            assert!((flank[0].1 - reach - 300).abs() <= 1, "seed {seed}");
            assert!((flank[1].1 - flank[0].2 - 10).abs() <= 1, "seed {seed}");
            // The first pack of a line stands at the line's centre: the
            // arena's middle, moved by the seed.
            let centres: Vec<i32> = [UnitKind::Sentinel, UnitKind::Artillery]
                .into_iter()
                .filter_map(|kind| in_lines().find(|&&(k, _, _)| k == kind))
                .map(|&(_, low, high)| (low + high) / 2)
                .collect();
            if centres.iter().all(|&y| y < MIDDLE_Y - 10) {
                moved_away += 1;
            }
            if centres.iter().all(|&y| y > MIDDLE_Y + 10) {
                moved_towards += 1;
            }
        }
        assert!(
            moved_away > 0,
            "a seed moves every line away from the flank"
        );
        assert!(moved_towards > 0, "a seed moves every line towards it");
    }

    /// Section 13.5: "a pack on the flank that has no valid place there,
    /// because its row runs out of the deploy zone or a wall stands in it,
    /// is an error". Twelve packs of Sentinels reach y 2,435 at most, so
    /// the flank starts at 2,735 at most and at 2,655 at least: one pack of
    /// Berserkers (105 along y) has room before y 3,500 and eight, which
    /// with their gaps are 910 long, have not.
    #[test]
    fn section_13_5_a_flank_pack_with_no_place_is_an_error() {
        let flank = |count: u32| {
            let mut side = Side::mono(UnitKind::Sentinel, 12);
            side.packs.push(Packs {
                flank: true,
                ..Packs::plain(UnitKind::Berserker, count)
            });
            side
        };
        let enemy = Side::mono(UnitKind::Chaff, 1);
        for slot in 0..2 {
            assert_eq!(
                build_battle(&flank(8), &enemy, slot, 0, 1).err(),
                Some(NoPlace {
                    kind: UnitKind::Berserker
                }),
                "slot {slot}"
            );
        }
        // The same line is placed without the flank, and a pack of a line
        // that finds no place is still left out without an error.
        assert!(build_battle(&flank(0), &enemy, 0, 0, 1).is_ok());
        assert!(build_battle(&flank(1), &enemy, 0, 0, 1).is_ok());
    }
}
