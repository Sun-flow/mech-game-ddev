//! The golden scenarios `tech-NAME` (SPECS.md sections 13.8 and 21.6,
//! AC137): each of techs 41 to 47 is seen to fire in its own.

mod common;

use sim::data::{techs_for, unit_stats};
use sim::num::Slot;
use sim::scenario;
use sim::state::{BattleStatus, TickFrame, step};
use sim::{BattleEvent, BattleState, Tech, Unit, UnitKind};

/// Each scenario with the tech player 0 owns in it, in the order listed.
const SOLOS: [(&str, Tech); 7] = [
    ("tech-final-stand", Tech::FinalStand),
    ("tech-undying", Tech::Undying),
    ("tech-retribution", Tech::Retribution),
    ("tech-elusive", Tech::Elusive),
    ("tech-toxic-skin", Tech::ToxicSkin),
    ("tech-bulk-up", Tech::BulkUp),
    ("tech-regeneration", Tech::Regeneration),
];

fn start(name: &str) -> BattleState {
    let scenario = scenario::build(name).unwrap_or_else(|| panic!("no scenario {name}"));
    scenario.state
}

/// Runs `name` to its end and calls `look` with the state before and after
/// each tick and the tick's events.
fn watch(name: &str, mut look: impl FnMut(&BattleState, &BattleState, &[BattleEvent])) {
    let mut state = start(name);
    let mut frame = TickFrame::default();
    loop {
        let before = state.clone();
        let status = step(&mut state, &mut frame);
        look(&before, &state, &frame.events);
        if status == BattleStatus::Over {
            return;
        }
    }
}

/// Whether some unit of player 0 passes `test`, given as it was and as it is.
fn any(before: &BattleState, after: &BattleState, test: impl Fn(&Unit, &Unit) -> bool) -> bool {
    let mine = after.units.iter().filter(|unit| unit.owner == Slot(0));
    mine.filter_map(|is| Some((before.unit(is.id)?, is)))
        .any(|(was, is)| test(was, is))
}

/// Section 13.8: "Each is a duel without walls in which player 0 owns that
/// one tech, for every kind that may have it and that player 0 fields,
/// player 1 owns none"; they are listed after `sim`'s other scenarios.
#[test]
fn section_13_8_each_new_tech_has_a_scenario_of_its_own() {
    let names = scenario::names();
    let last = &names[names.len() - SOLOS.len()..];
    assert!(last.iter().eq(SOLOS.iter().map(|(name, _)| name)));
    for (name, tech) in SOLOS {
        let state = start(name);
        assert!(state.walls.is_empty() && state.players.len() == 2, "{name}");
        for player in &state.players {
            for kind in UnitKind::ALL {
                for other in Tech::ALL {
                    let fielded = state
                        .units
                        .iter()
                        .any(|unit| unit.owner == Slot(0) && unit.kind == kind);
                    let expected =
                        player.slot == Slot(0) && other == tech && techs_for(kind).contains(&tech);
                    let owned = player.techs[kind as usize].has(other);
                    assert_eq!(owned, expected, "{name} {:?} {kind:?}", player.slot);
                    assert!(!owned || fielded, "{name} fields no {kind:?}");
                }
            }
        }
    }
}

/// R21.4: a Berserker becomes intangible, attacks meanwhile, and is
/// tangible again.
#[test]
fn section_13_8_final_stand_is_seen_to_fire() {
    let (mut fired, mut attacked, mut ended) = (false, false, false);
    watch("tech-final-stand", |before, after, events| {
        fired |= any(before, after, |was, is| {
            !was.final_stand_used && is.final_stand_used && is.is_intangible()
        });
        ended |= any(before, after, |was, is| {
            is.alive && was.is_intangible() && !is.is_intangible()
        });
        attacked |= events.iter().any(|event| match event {
            BattleEvent::Attacked { attacker, .. } => {
                before.unit(*attacker).is_some_and(Unit::is_intangible)
            }
            _ => false,
        });
    });
    assert!(fired && attacked && ended, "{fired} {attacked} {ended}");
}

/// R21.6: a Berserker falls, revives at 3/10 of its HP, has haste, and dies
/// the second time.
#[test]
fn section_13_8_undying_is_seen_to_fire() {
    let (mut fell, mut returned, mut died) = (false, false, false);
    watch("tech-undying", |before, after, _| {
        fell |= any(before, after, |was, is| {
            !was.is_reviving() && is.is_reviving() && is.alive
        });
        returned |= any(before, after, |was, is| {
            was.is_reviving() && !is.is_reviving() && is.haste_ticks > 0
        });
        died |= any(before, after, |was, is| {
            was.alive && was.undying_used && !is.alive
        });
    });
    assert!(fell && returned && died, "{fell} {returned} {died}");
}

/// R21.5: a Berserker attacks in a tick in which its cooldown did not start
/// again: a counterattack. An attack of step 6 makes one attack and spends
/// the cooldown; a counter is one more `Attacked` event.
#[test]
fn section_13_8_retribution_is_seen_to_fire() {
    let mut counters = 0;
    watch("tech-retribution", |before, after, events| {
        for unit in after.units.iter().filter(|unit| unit.owner == Slot(0)) {
            let attacks = events
                .iter()
                .filter(|event| {
                    matches!(event, BattleEvent::Attacked { attacker, .. } if *attacker == unit.id)
                })
                .count();
            let was = before.unit(unit.id).expect("a unit of the battle");
            let own = usize::from(unit.cooldown > was.cooldown);
            counters += attacks.saturating_sub(own);
        }
    });
    assert!(counters > 0);
}

/// R21.7, R21.8: a Scout gathers stacks, is shrouded, and dodges, a shot and
/// a blow, by the shroud and by a roll.
#[test]
fn section_13_8_elusive_is_seen_to_fire() {
    let (mut shrouded, mut by_shroud, mut by_roll) = (false, false, false);
    let (mut a_shot, mut a_blow) = (false, false);
    watch("tech-elusive", |before, after, events| {
        shrouded |= any(before, after, |was, is| !was.shrouded && is.shrouded);
        by_shroud |= any(before, after, |was, is| was.shrouded && !is.shrouded);
        for event in events {
            // Nobody fields a Sniper, so what is dodged without being a
            // projectile is a blow.
            if let BattleEvent::Dodged { unit, projectile } = event {
                by_roll |= before.unit(*unit).is_some_and(|was| !was.shrouded);
                a_shot |= projectile.is_some();
                a_blow |= projectile.is_none();
            }
        }
    });
    assert!(shrouded && by_shroud && by_roll);
    assert!(a_shot && a_blow, "{a_shot} {a_blow}");
}

/// R21.9: enemies that strike a Bruiser are poisoned by it, one from afar
/// and one from beside it.
#[test]
fn section_13_8_toxic_skin_is_seen_to_fire() {
    let mut poisoned = Vec::new();
    watch("tech-toxic-skin", |_, after, _| {
        let enemies = after.units.iter().filter(|unit| unit.owner == Slot(1));
        for unit in enemies.filter(|unit| unit.poison_stacks > 0) {
            let by = after.unit(unit.poison_by).expect("who poisoned it");
            assert_eq!((by.owner, by.kind), (Slot(0), UnitKind::Bruiser));
            poisoned.push(unit.kind);
        }
    });
    assert!(poisoned.contains(&UnitKind::Striker));
    assert!(poisoned.contains(&UnitKind::Bruiser));
}

/// R21.10: a Bruiser is bulked up and gains HP while it is, and its ten
/// seconds run out on a living one.
#[test]
fn section_13_8_bulk_up_is_seen_to_fire() {
    let (mut fired, mut healed, mut ended) = (false, false, false);
    watch("tech-bulk-up", |before, after, _| {
        fired |= any(before, after, |was, is| {
            !was.is_bulked_up() && is.is_bulked_up()
        });
        healed |= any(before, after, |was, is| is.is_bulked_up() && is.hp > was.hp);
        ended |= any(before, after, |was, is| {
            is.alive && was.is_bulked_up() && !is.is_bulked_up()
        });
    });
    assert!(fired && healed && ended, "{fired} {healed} {ended}");
}

/// R21.11: each of the four kinds that may have Regeneration is seen to
/// regain HP, and only in a tick T with T % 15 = 0.
#[test]
fn section_13_8_regeneration_is_seen_to_fire() {
    let mut healed: Vec<UnitKind> = Vec::new();
    watch("tech-regeneration", |before, after, _| {
        for is in after.units.iter().filter(|unit| unit.owner == Slot(0)) {
            let was = before.unit(is.id).expect("a unit of the battle");
            if is.hp > was.hp {
                assert!(before.tick.is_multiple_of(15), "tick {}", before.tick);
                assert!(is.hp <= unit_stats(is.kind).hp);
                healed.push(is.kind);
            }
        }
    });
    for kind in [
        UnitKind::Bruiser,
        UnitKind::Sentinel,
        UnitKind::Dragoon,
        UnitKind::Seeder,
    ] {
        assert!(healed.contains(&kind), "no {kind:?} regained HP");
    }
}
