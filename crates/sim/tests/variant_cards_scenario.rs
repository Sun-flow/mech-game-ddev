//! The golden scenario `variants-1` (SPECS.md section 13.8, AC125): a battle
//! in which every variant card of section 20.9 is seen to work, so that the
//! comparison of its digests between Windows and Linux covers them all.

mod common;

use std::collections::BTreeSet;

use common::{assert_starts_as_a_battle, bytes};
use sim::data::{CardCategory, cards, rule_constants};
use sim::num::{Slot, UnitId};
use sim::scenario::{self, Scenario};
use sim::state::{BattleStatus, Ground, TickFrame, step};
use sim::{BattleEvent, BattleState, Card, Unit, UnitKind};

/// The fifteen variant cards, in table order.
fn variants() -> Vec<Card> {
    cards()
        .iter()
        .filter(|row| row.category == CardCategory::Variant)
        .map(|row| row.card)
        .collect()
}

/// The kind of the unit with `id`, which may have died.
fn kind_of(state: &BattleState, id: UnitId) -> Option<UnitKind> {
    state.unit(id).map(|unit| unit.kind)
}

/// Whether `unit` stands on `ground` as R17.19 counts it.
fn stands_on(unit: &Unit, ground: &Ground) -> bool {
    let along_x = i64::from(unit.pos.x.raw()) - i64::from(ground.pos.x.raw());
    let along_y = i64::from(unit.pos.y.raw()) - i64::from(ground.pos.y.raw());
    let radius = i64::from(ground.radius.raw());
    ground.lies() && along_x * along_x + along_y * along_y <= radius * radius
}

/// Whether R8.12 was applied in the tick of `events` to the unit `victim`
/// for a unit of `kind`.
fn hit_by(after: &BattleState, events: &[BattleEvent], victim: UnitId, kind: UnitKind) -> bool {
    events.iter().any(|event| {
        matches!(event, BattleEvent::Hit { victim: hit, attacker, .. }
            if *hit == victim && kind_of(after, *attacker) == Some(kind))
    })
}

/// The variants whose work shows between `before` and `after`, the states
/// before and after one tick, whose events are `events`.
fn seen_in_the_tick(
    before: &BattleState,
    after: &BattleState,
    events: &[BattleEvent],
) -> Vec<Card> {
    let constants = rule_constants();
    let mut seen = Vec::new();
    for (was, is) in before.units.iter().filter_map(|was| {
        let is = after.unit(was.id)?;
        is.alive.then_some((was, is))
    }) {
        let hit_by = |kind| hit_by(after, events, is.id, kind);
        // A gain of exactly 2 is one hit of a Skirmisher, and one of exactly 5
        // a Berserker's: no number of twos makes five.
        let gained = is.armour_lost - was.armour_lost;
        if gained == constants.corrosive_darts_armour {
            seen.push(Card::CorrosiveDarts);
        }
        if gained == constants.rending_blades_armour {
            seen.push(Card::RendingBlades);
        }
        // A mark set in the tick's step 6 or 7 has its full time left; a
        // Sniper's passes through a Scout's time on its way down.
        if is.mark_ticks == constants.tracer_rounds_ticks
            && is.mark_pct == constants.tracer_rounds_pct
        {
            seen.push(Card::TracerRounds);
        }
        if is.mark_ticks == constants.hunters_mark_ticks
            && is.mark_pct == constants.hunters_mark_pct
        {
            seen.push(Card::HuntersMark);
        }
        // The chills of a tick are 8 points (Cryo Rounds), 5 (Frost Bolts,
        // Concussive Blows) and at most one of 1 (Static Barrier), and a
        // gain shows only below the 15 that freeze: 8 is one hit of a
        // Striker alone, as two fives make 10, and 5 one bolt or one blow
        // alone.
        if is.chill == was.chill + constants.cryo_rounds_chill {
            seen.push(Card::CryoRounds);
        }
        // A bolt and a blow give the same chill and the same slow, so each
        // is told by whose hit reached the unit in the tick: a Ranger's and
        // no Sentinel's, or a Sentinel's and no Ranger's.
        let slowed = is.slow_ticks == constants.slow_ticks;
        if is.chill == was.chill + constants.frost_bolts_chill
            && slowed
            && hit_by(UnitKind::Ranger)
            && !hit_by(UnitKind::Sentinel)
        {
            seen.push(Card::FrostBolts);
        }
        if is.chill == was.chill + constants.concussive_blows_chill
            && slowed
            && hit_by(UnitKind::Sentinel)
            && !hit_by(UnitKind::Ranger)
        {
            seen.push(Card::ConcussiveBlows);
        }
        if is.burn_ticks == constants.burn_ticks {
            match kind_of(after, is.burn_by) {
                Some(UnitKind::Interceptor) => seen.push(Card::ScorchFlak),
                Some(UnitKind::Dragoon) => seen.push(Card::FlameLance),
                _ => {}
            }
        }
        // A freeze of 30 ticks that starts in the tick is the hammer's: a
        // chill freezes for 60 and a Seeder's ground for 22.
        if was.frozen_ticks == 0
            && is.frozen_ticks == constants.shock_hammer_frozen_ticks
            && hit_by(UnitKind::Bruiser)
        {
            seen.push(Card::ShockHammer);
        }
        // A slow of 2 has come from a ground or from a barrier in step 4,
        // which reads where the unit stands after its move.
        let on_slowing_ground = after
            .grounds
            .iter()
            .chain(&before.grounds)
            .any(|ground| ground.slows && stands_on(is, ground));
        if was.slow_ticks == 0 && is.slow_ticks > 0 && is.slow_ticks <= 2 && !on_slowing_ground {
            seen.push(Card::StaticBarrier);
        }
    }
    for ground in &after.grounds {
        match kind_of(after, ground.attacker) {
            Some(UnitKind::Seeder) if ground.toxic => seen.push(Card::ToxicCanisters),
            Some(UnitKind::Echo) if ground.toxic => seen.push(Card::ToxicPulse),
            Some(UnitKind::Chaff) if ground.toxic => seen.push(Card::ToxicSwarm),
            Some(UnitKind::Artillery) if ground.burns => seen.push(Card::IncendiaryShells),
            _ => {}
        }
    }
    seen
}

/// Section 13.8: a duel without walls in which each player has one pack of
/// every kind but the Summoner and holds the fifteen variant cards, and
/// nothing else.
#[test]
fn section_13_8_variants_1_has_every_kind_and_every_variant_on_both_sides() {
    assert!(scenario::names().contains(&"variants-1"));
    let Scenario { name, ticks, state } = scenario::build("variants-1").expect("variants-1");
    assert_eq!((name, ticks), ("variants-1", 5_400));
    assert_starts_as_a_battle(name, &state);
    assert!(state.walls.is_empty());
    let variants = variants();
    assert_eq!(variants.len(), 15);
    for slot in [Slot(0), Slot(1)] {
        let player = state.player(slot).expect("a player of the duel");
        let held: Vec<Card> = player.cards.iter().map(|held| held.card).collect();
        assert_eq!(held, variants);
        let kinds: BTreeSet<UnitKind> = state
            .units
            .iter()
            .filter(|unit| unit.owner == slot)
            .map(|unit| unit.kind)
            .collect();
        assert_eq!(kinds.len(), 15);
        assert!(!kinds.contains(&UnitKind::Summoner));
    }
}

/// AC125: every status and every ground of the variants is in play in the
/// run, each seen as the work of its own card; the chill freezes, a toxic
/// ground poisons, a Static Barrier chills and an Incendiary Shell sets a
/// unit burning (R20.30, A255). HR1: the run gives the same states twice.
#[test]
fn ac125_every_variant_is_seen_to_work_in_variants_1() {
    let constants = rule_constants();
    let mut state = scenario::build("variants-1").expect("variants-1").state;
    let mut again = state.clone();
    let mut frame = TickFrame::default();
    let mut frame_again = TickFrame::default();
    let mut seen: BTreeSet<Card> = BTreeSet::new();
    let mut frozen_by_chill = false;
    let mut poisoned_by_ground = false;
    let mut chilled_by_barrier = false;
    let mut burning_by_shell = false;
    loop {
        let before = state.clone();
        let status = step(&mut state, &mut frame);
        assert_eq!(step(&mut again, &mut frame_again), status);
        assert!(bytes(&state) == bytes(&again), "tick {}", state.tick);
        seen.extend(seen_in_the_tick(&before, &state, &frame.events));
        frozen_by_chill |= state
            .units
            .iter()
            .any(|unit| unit.chill_immune == constants.chill_immune_ticks && unit.is_frozen());
        poisoned_by_ground |= before.units.iter().any(|was| {
            was.toxic_stand == constants.toxic_ground_ticks - 1
                && state
                    .unit(was.id)
                    .is_some_and(|is| is.toxic_stand == 0 && is.poison_stacks > 0)
        });
        // A chill of 1 point is a Static Barrier's and no other's.
        chilled_by_barrier |= before.units.iter().any(|was| {
            state
                .unit(was.id)
                .is_some_and(|is| is.alive && is.chill == was.chill + 1)
        });
        // A burn at its full time whose unit is an Artillery is the shell's
        // own: its ground burns without setting `burn_ticks` (R17.19).
        burning_by_shell |= state.units.iter().any(|unit| {
            unit.alive
                && unit.burn_ticks == constants.burn_ticks
                && kind_of(&state, unit.burn_by) == Some(UnitKind::Artillery)
        });
        if status == BattleStatus::Over {
            break;
        }
    }
    let missing: Vec<Card> = variants()
        .into_iter()
        .filter(|card| !seen.contains(card))
        .collect();
    assert!(missing.is_empty(), "not seen in the run: {missing:?}");
    assert!(frozen_by_chill, "no chill froze a unit");
    assert!(poisoned_by_ground, "no toxic ground poisoned a unit");
    assert!(chilled_by_barrier, "no Static Barrier chilled a unit");
    assert!(burning_by_shell, "no Incendiary Shell set a unit burning");
}
