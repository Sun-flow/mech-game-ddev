//! Running one balance battle to its end and measuring it.

use sim::data::unit_value_of;
use sim::rules::{RoundOutcome, round_result};
use sim::state::{BattleStatus, TickFrame, step};
use sim::{BattleEvent, BattleState, Fx, UnitKind};

use super::army::{NoPlace, Side, build_battle};

/// How a battle ended, from side A's point of view.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    /// Only A has living units.
    AWins,
    /// Only B has living units.
    BWins,
    /// Neither has.
    Draw,
    /// Both still had units at the longest battle (R8.15).
    Timeout,
}

impl Outcome {
    /// The code written in tables: `A`, `B`, `D` or `T`.
    pub fn code(self) -> char {
        match self {
            Outcome::AWins => 'A',
            Outcome::BWins => 'B',
            Outcome::Draw => 'D',
            Outcome::Timeout => 'T',
        }
    }

    /// Side A's score: 2 for a win, 1 for a draw or timeout, 0 for a loss
    /// (half points, so that sums stay whole).
    pub fn a_points(self) -> u32 {
        match self {
            Outcome::AWins => 2,
            Outcome::BWins => 0,
            Outcome::Draw | Outcome::Timeout => 1,
        }
    }
}

/// What one kind of one side did in a battle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KindTally {
    /// Gold of its packs.
    pub gold: u32,
    /// Units at the start.
    pub units: u32,
    /// Units spawned during the battle (Scavenge, Chaff Bay).
    pub spawned: u32,
    /// HP removed from enemies, in whole HP (rounded down at the end).
    pub damage: i64,
    /// HP and barrier HP it took, in whole HP.
    pub soaked: i64,
    /// Kills.
    pub kills: u32,
    /// The sum over ticks of its living units: unit-ticks alive.
    pub alive_ticks: u64,
    /// Units alive at the end.
    pub survivors: u32,
    /// Its value left at the end: unit value x HP fraction, summed, in
    /// thousandths of gold.
    pub value_left_milli: u64,
}

/// One side's measurements.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SideTally {
    /// The side's cost in gold, packs and techs.
    pub cost: u32,
    /// The gold of its packs alone.
    pub pack_gold: u32,
    /// Per kind, in table order.
    pub kinds: [KindTally; UnitKind::COUNT],
    /// Rockets its Interceptors shot down.
    pub intercepts: u32,
    /// Projectile damage its barriers absorbed, in whole HP.
    pub absorbed: i64,
}

impl SideTally {
    fn new(side: &Side) -> SideTally {
        let mut kinds = [KindTally::default(); UnitKind::COUNT];
        for packs in &side.packs {
            kinds[packs.kind as usize].gold += packs.cost();
        }
        SideTally {
            cost: side.cost(),
            pack_gold: kinds.iter().map(|k| k.gold).sum(),
            kinds,
            intercepts: 0,
            absorbed: 0,
        }
    }

    /// Value left, in whole gold, rounded down.
    pub fn value_left(&self) -> u64 {
        self.kinds.iter().map(|k| k.value_left_milli).sum::<u64>() / 1_000
    }

    /// Value left as a percentage of the pack gold, rounded down.
    pub fn value_left_pct(&self) -> u64 {
        if self.pack_gold == 0 {
            return 0;
        }
        (self.value_left() * 100 / u64::from(self.pack_gold)).min(100)
    }

    /// Damage dealt by every kind, in whole HP.
    pub fn damage(&self) -> i64 {
        self.kinds.iter().map(|k| k.damage).sum()
    }
}

/// One battle's result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BattleResult {
    /// The seed: placement jitter and round seed.
    pub seed: u64,
    /// The slot side A stood in.
    pub a_slot: u8,
    /// How it ended.
    pub outcome: Outcome,
    /// Ticks run.
    pub ticks: u32,
    /// Side A.
    pub a: SideTally,
    /// Side B.
    pub b: SideTally,
}

/// Raw `Fx` units per whole HP.
const ONE: i64 = Fx::ONE.raw() as i64;

/// What both sides did in a battle while it runs: side A's measurements
/// first. Damage and absorbed HP are summed in raw `Fx` units and cut to
/// whole HP once, at the end.
struct Tallies {
    sides: [SideTally; 2],
    /// The slot side A stands in; every other slot is side B's.
    a_slot: u8,
    /// Projectile damage each side's barriers absorbed, in raw `Fx` units.
    absorbed_raw: [i64; 2],
}

impl Tallies {
    fn new(a: &Side, b: &Side, a_slot: u8) -> Tallies {
        Tallies {
            sides: [SideTally::new(a), SideTally::new(b)],
            a_slot,
            absorbed_raw: [0; 2],
        }
    }

    /// The side of the player in `slot`: 0 for A, 1 for B.
    fn side_of(&self, slot: u8) -> usize {
        usize::from(slot != self.a_slot)
    }

    /// The tally of `kind` on the side of the player in `slot`. A Thrall,
    /// which has no pack and no row, counts for the Summoner, as its
    /// statistics count for its Summoner's pack (R21.13): a stand-in of
    /// package 76, until package 79 says how the suites count spawns.
    fn kind_mut(&mut self, slot: u8, kind: UnitKind) -> &mut KindTally {
        let side = self.side_of(slot);
        &mut self.sides[side].kinds[kind.tech_kind() as usize]
    }

    /// Before the first tick: the units each kind starts with.
    fn count_units_at_start(&mut self, state: &BattleState) {
        for unit in &state.units {
            self.kind_mut(unit.owner.0, unit.kind).units += 1;
        }
    }

    /// Before each tick: one unit-tick for every living unit.
    fn count_living_units(&mut self, state: &BattleState) {
        for unit in state.units.iter().filter(|u| u.alive) {
            self.kind_mut(unit.owner.0, unit.kind).alive_ticks += 1;
        }
    }

    /// After each tick: the rockets shot down, the damage barriers
    /// absorbed and the units spawned in it.
    fn count_events(&mut self, state: &BattleState, events: &[BattleEvent]) {
        for event in events {
            match *event {
                BattleEvent::RocketIntercepted { interceptor, .. } => {
                    let side = self.side_of(interceptor.owner().0);
                    self.sides[side].intercepts += 1;
                }
                BattleEvent::BarrierHit {
                    unit, absorbed: hp, ..
                } => {
                    let side = self.side_of(unit.owner().0);
                    self.absorbed_raw[side] += i64::from(hp.raw());
                }
                BattleEvent::Spawned { unit, .. } => {
                    if let Some(spawned) = state.unit(unit) {
                        self.kind_mut(spawned.owner.0, spawned.kind).spawned += 1;
                    }
                }
                _ => {}
            }
        }
    }

    /// After the last tick: what each unit dealt, soaked and killed, who
    /// survived and with what value left; then the sums in whole HP. Gives
    /// side A's measurements and side B's.
    fn finish(mut self, state: &BattleState) -> [SideTally; 2] {
        for (side, absorbed_raw) in self.sides.iter_mut().zip(self.absorbed_raw) {
            side.absorbed = absorbed_raw / ONE;
        }
        for unit in &state.units {
            let tally = self.kind_mut(unit.owner.0, unit.kind);
            tally.damage += unit.damage_dealt;
            tally.soaked += unit.damage_soaked;
            tally.kills += unit.kills;
            if unit.alive {
                tally.survivors += 1;
                let max = state.stats_of(unit).max_hp.raw().max(1);
                // A level costs its pack's cost again (R17.10), so a unit
                // is worth its value once per level.
                // A Thrall, which has no pack, has the 15 of R21.13.
                let value = u64::from(unit_value_of(unit.kind)) * u64::from(unit.level.max(1));
                let hp = u64::try_from(unit.hp.raw().max(0)).unwrap_or(0);
                tally.value_left_milli += value * 1_000 * hp / u64::try_from(max).unwrap_or(1);
            }
        }
        for side in &mut self.sides {
            for kind in &mut side.kinds {
                kind.damage /= ONE;
                kind.soaked /= ONE;
            }
        }
        self.sides
    }
}

/// How a battle that is over ended for side A (R8.16): a win goes to the
/// side of the first living unit.
fn outcome_of(state: &BattleState, a_slot: u8) -> Outcome {
    match round_result(state).outcome {
        RoundOutcome::Draw => Outcome::Draw,
        RoundOutcome::Timeout => Outcome::Timeout,
        RoundOutcome::Win => {
            let winner_slot = state
                .units
                .iter()
                .find(|u| u.alive)
                .map_or(a_slot, |u| u.owner.0);
            if winner_slot == a_slot {
                Outcome::AWins
            } else {
                Outcome::BWins
            }
        }
    }
}

/// Runs a battle between `a` and `b` to its end; the error of
/// [`build_battle`] when a pack of a flank has no place.
pub fn run_battle(
    a: &Side,
    b: &Side,
    a_slot: u8,
    walls: u8,
    seed: u64,
) -> Result<BattleResult, NoPlace> {
    let mut state = build_battle(a, b, a_slot, walls, seed)?;
    let mut frame = TickFrame::default();
    let mut tallies = Tallies::new(a, b, a_slot);
    tallies.count_units_at_start(&state);
    loop {
        tallies.count_living_units(&state);
        let status = step(&mut state, &mut frame);
        tallies.count_events(&state, &frame.events);
        if status == BattleStatus::Over {
            break;
        }
    }
    let outcome = outcome_of(&state, a_slot);
    let [a, b] = tallies.finish(&state);
    Ok(BattleResult {
        seed,
        a_slot,
        outcome,
        ticks: state.tick,
        a,
        b,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::balance::army::Packs;

    /// Section 13.5: a side's value lost is measured against its pack gold,
    /// which counts a pack's levels, and a unit is worth its value once per
    /// level: a level 2 army at full HP has all of its value left.
    #[test]
    fn section_13_5_a_levelled_pack_counts_its_levels_in_gold_and_value() {
        let a = Side {
            packs: vec![Packs {
                level: 2,
                ..Packs::plain(UnitKind::Sniper, 2)
            }],
            ..Side::default()
        };
        let b = Side::mono(UnitKind::Chaff, 1);
        // Before the first tick every unit has full HP.
        let state = build_battle(&a, &b, 0, 0, 1).expect("no flank");
        let [tally, _] = Tallies::new(&a, &b, 0).finish(&state);
        let gold = 2 * 2 * sim::data::pack(UnitKind::Sniper).cost;
        assert_eq!(tally.pack_gold, gold);
        assert_eq!(tally.cost, gold);
        assert_eq!(tally.kinds[UnitKind::Sniper as usize].gold, gold);
        assert_eq!(tally.value_left(), u64::from(gold));
        assert_eq!(tally.value_left_pct(), 100);
    }
}
