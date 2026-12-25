//! `cards-1`, the golden scenario of the kind upgrades and army-wide cards
//! (SPECS.md section 13.8): what its run shows.

use sim::data::{Card, CardCategory, UnitStats, card_row, unit_stats};
use sim::num::{Fx, Slot};
use sim::scenario;
use sim::state::{BattleStatus, TickFrame, step};
use sim::{BattleState, UnitKind};

fn start() -> BattleState {
    scenario::build("cards-1").expect("the scenario").state
}

/// Section 13.8: "both players hold every army-wide card that acts in battle
/// and player 0 also the eight kind cards that change a stat, each for a
/// kind it fields".
#[test]
fn section_13_8_the_players_of_cards_1_hold_the_cards_of_package_67() {
    let state = start();
    let army_wide: Vec<Card> = sim::data::cards()
        .iter()
        .filter(|row| row.category == CardCategory::ArmyWide && row.card != Card::DrilledCrews)
        .map(|row| row.card)
        .collect();
    for player in &state.players {
        for &card in &army_wide {
            assert!(player.holds_card(card), "{:?} {card:?}", player.slot);
        }
    }
    let mut kind_cards = 0;
    for held in &state.players[0].cards {
        let Some(kind) = held.kind else { continue };
        kind_cards += 1;
        assert!(
            state
                .units
                .iter()
                .any(|unit| unit.owner == Slot(0) && unit.kind == kind),
            "no {kind:?} for {:?}",
            held.card
        );
        assert_ne!(card_row(held.card).category, CardCategory::ArmyWide);
    }
    assert_eq!(kind_cards, 8);
    assert_eq!(state.players[1].cards.len(), army_wide.len());
    // Seven kinds are placed, so Combined Arms is at its most, and Spearhead
    // acts on the Sentinel, the only kind with two packs: Hardened Army's
    // 6/5, then 118/100, then 5/4.
    let UnitStats { hp, .. } = *unit_stats(UnitKind::Sentinel);
    let expected = hp.ratio(6, 5).ratio(118, 100).ratio(5, 4);
    let sentinel = state.players[1].stats[UnitKind::Sentinel as usize];
    assert_eq!(sentinel.max_hp, expected);
}

/// Section 13.8: "its run lasts past tick 600, so Attrition Doctrine acts in
/// it, and a shield, Last Stand's share of HP and a heal of Field Repairs
/// are seen".
#[test]
fn section_13_8_the_run_of_cards_1_shows_the_rules_at_work() {
    let mut state = start();
    let mut frame = TickFrame::default();
    let (mut broken_shield, mut low, mut healed, mut late_attack) = (false, false, false, false);
    loop {
        let before = state.clone();
        let status = step(&mut state, &mut frame);
        for (was, is) in before.units.iter().zip(&state.units) {
            if was.id != is.id {
                break;
            }
            broken_shield |= was.shield_hp > Fx::ZERO && is.shield_hp == Fx::ZERO;
            let max_hp = i64::from(state.stats_of(is).max_hp.raw());
            low |= is.alive && is.hp < was.hp && i64::from(was.hp.raw()) * 5 < max_hp * 2;
            healed |= is.hp > was.hp && is.unhit_ticks >= 60;
        }
        late_attack |= before.tick >= 600
            && frame
                .events
                .iter()
                .any(|event| matches!(event, sim::BattleEvent::Attacked { .. }));
        if status != BattleStatus::Running {
            break;
        }
    }
    assert!(broken_shield, "no shield is used up");
    assert!(low, "no unit is damaged below 2/5 of its HP and lives");
    assert!(healed, "Field Repairs heals nobody");
    assert!(late_attack, "no attack from tick 600 on");
}
