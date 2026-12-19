//! Running one balance battle to its end and measuring it.

use sim::data::pack;
use sim::rules::{RoundOutcome, round_result};
use sim::state::{BattleStatus, TickFrame, step};
use sim::{BattleEvent, Fx, UnitKind};

use super::army::{Side, build_battle};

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
    /// Units spawned during the battle (Scavenge).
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
        for &(kind, count) in &side.packs {
            kinds[kind as usize].gold += pack(kind).cost * count;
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

/// Runs a battle between `a` and `b` to its end.
pub fn run_battle(a: &Side, b: &Side, a_slot: u8, walls: u8, seed: u64) -> BattleResult {
    let mut state = build_battle(a, b, a_slot, walls, seed);
    let mut frame = TickFrame::default();
    let mut tallies = [SideTally::new(a), SideTally::new(b)];
    let side_of = |slot: u8| usize::from(slot != a_slot);
    for unit in &state.units {
        tallies[side_of(unit.owner.0)].kinds[unit.kind as usize].units += 1;
    }
    let mut absorbed = [0i64; 2];
    loop {
        for unit in state.units.iter().filter(|u| u.alive) {
            tallies[side_of(unit.owner.0)].kinds[unit.kind as usize].alive_ticks += 1;
        }
        let status = step(&mut state, &mut frame);
        for event in &frame.events {
            match *event {
                BattleEvent::RocketIntercepted { interceptor, .. } => {
                    tallies[side_of(interceptor.owner().0)].intercepts += 1;
                }
                BattleEvent::BarrierHit {
                    unit, absorbed: hp, ..
                } => {
                    absorbed[side_of(unit.owner().0)] += i64::from(hp.raw());
                }
                BattleEvent::Spawned { unit, .. } => {
                    if let Some(spawned) = state.unit(unit) {
                        tallies[side_of(spawned.owner.0)].kinds[spawned.kind as usize].spawned += 1;
                    }
                }
                _ => {}
            }
        }
        if status == BattleStatus::Over {
            break;
        }
    }
    for (index, side) in tallies.iter_mut().enumerate() {
        side.absorbed = absorbed[index] / ONE;
    }
    for unit in &state.units {
        let tally = &mut tallies[side_of(unit.owner.0)].kinds[unit.kind as usize];
        tally.damage += unit.damage_dealt;
        tally.soaked += unit.damage_soaked;
        tally.kills += unit.kills;
        if unit.alive {
            tally.survivors += 1;
            let max = state.stats_of(unit).max_hp.raw().max(1);
            let value = u64::from(pack(unit.kind).unit_value);
            let hp = u64::try_from(unit.hp.raw().max(0)).unwrap_or(0);
            tally.value_left_milli += value * 1_000 * hp / u64::try_from(max).unwrap_or(1);
        }
    }
    for side in &mut tallies {
        for kind in &mut side.kinds {
            kind.damage /= ONE;
            kind.soaked /= ONE;
        }
    }
    let result = round_result(&state);
    let outcome = match result.outcome {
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
    };
    let [ta, tb] = tallies;
    BattleResult {
        seed,
        a_slot,
        outcome,
        ticks: state.tick,
        a: ta,
        b: tb,
    }
}
