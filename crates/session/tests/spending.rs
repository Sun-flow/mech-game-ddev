//! AC113 of SPECS.md section 18.12, its clauses about `session`: "For a
//! scripted match, the Spending chart's bars equal the plans' costs summed
//! by hand for units, techs and levels, a sold tech counting nowhere; the
//! Round result shows each player's spending of the round" (R18.12, R18.13;
//! sections 10.7 and 10.8), and the round's statistics by pack that the
//! measure switch shows (R18.14; section 8.8, UN15).
//!
//! Two sessions play a duel on the in-memory transport through the public
//! interface. Every expected number below is written out by hand from the
//! prices of sections 12.2 and 12.4: a Chaff, Scout or Sniper pack 100, a
//! Striker pack 200; a tech 200 + 200 x (techs and tech levels already
//! owned for that kind), R8.22 step 4; a pack level the pack's cost, R17.10.

mod api {
    pub use session::*;
}
mod support;

use session::view::{
    DamageRow, PackDamage, PhaseView, PlayerRoundStatistics, RoundSpending, RoundStatistics,
};
use session::{Command, DraftEdit};
use sim::data::SKIP_GOLD;
use sim::{PackId, Slot, Tech, UnitKind};
use support::{FRAME_MS, PLAIN, Table, fixed_delay};

/// The two players: Kestrel hosts in slot 0, Halcyon joined in slot 1.
const KESTREL: usize = 0;
const HALCYON: usize = 1;

/// A draft edit that must be accepted.
fn edit(table: &mut Table, client: usize, edit: DraftEdit) {
    table.ok(client, Command::Draft(edit));
}

/// The client buys a tech for a kind (R8.22 step 4).
fn buy_tech(table: &mut Table, client: usize, kind: UnitKind, tech: Tech) {
    edit(table, client, DraftEdit::BuyTech { kind, tech });
}

/// The pack the client placed first in an earlier round.
fn first_pack(table: &Table, client: usize) -> PackId {
    table.in_match(client, |view| {
        let player = view
            .state
            .players
            .iter()
            .find(|p| p.slot == view.local_slot);
        let placed = player.and_then(|player| player.packs.first());
        PackId(placed.expect("a placed pack").first_unit_id.0)
    })
}

/// The last pack of the client's draft plan.
fn last_draft_pack(table: &Table, client: usize) -> PackId {
    table.in_match(client, |view| match &view.phase {
        PhaseView::Build(build) => PackId(
            build
                .plan
                .packs
                .last()
                .expect("a bought pack")
                .first_unit_id
                .0,
        ),
        other => panic!("not in a build phase: {other:?}"),
    })
}

/// What a client's Result screen shows of the round: each player's "Spent"
/// (R18.13), the damage rows, and each pack's statistics summed here from
/// the final state on the screen.
struct Shown {
    spent: Vec<RoundSpending>,
    damage: Vec<DamageRow>,
    from_units: Vec<PackDamage>,
}

fn shown(table: &Table, client: usize) -> Shown {
    table.in_match(client, |view| match &view.phase {
        PhaseView::Result(result) => {
            let damage = result.damage.expect("a counted round").to_vec();
            let from_units = damage
                .iter()
                .flat_map(|row| &row.packs)
                .map(|part| {
                    let units = || {
                        result
                            .battle
                            .units
                            .iter()
                            .filter(|unit| unit.pack_id == part.pack)
                    };
                    PackDamage {
                        pack: part.pack,
                        damage_dealt: units().map(|unit| unit.damage_dealt).sum(),
                        damage_soaked: units().map(|unit| unit.damage_soaked).sum(),
                        kills: units().map(|unit| unit.kills).sum(),
                    }
                })
                .collect();
            Shown {
                spent: result.spent.to_vec(),
                damage,
                from_units,
            }
        }
        other => panic!("client {client} is not on the Result screen: {other:?}"),
    })
}

/// Both lock in, the battle is fought and verified, and each client's
/// Result screen is read; then both continue.
fn fight(table: &mut Table) -> Shown {
    table.lock_in_all();
    table.until_results_final(200_000);
    let (host, joiner) = (shown(table, KESTREL), shown(table, HALCYON));
    assert_eq!(host.spent, joiner.spent, "both clients show the same");
    assert_eq!(host.damage, joiner.damage);
    table.continue_all();
    host
}

fn spent(slot: u8, units: u32, techs: u32, levels: u32) -> RoundSpending {
    RoundSpending {
        slot: Slot(slot),
        units,
        techs,
        levels,
        cards: 0,
        from_cards: 0,
    }
}

/// The same in a round from 2 on: neither player takes a card, and a skip
/// gives 50 gold (section 20.10, "Statistics").
fn skipped(spent: RoundSpending) -> RoundSpending {
    RoundSpending {
        from_cards: SKIP_GOLD,
        ..spent
    }
}

/// One player's bar of "Spending": the three sums up to a round.
fn bar(slot: u8, units: u32, techs: u32, levels: u32) -> PlayerRoundStatistics {
    PlayerRoundStatistics {
        slot: Slot(slot),
        army_value: units,
        unit_gold: units,
        tech_gold: techs,
        level_gold: levels,
        card_gold: 0,
        gold_from_cards: 0,
    }
}

/// The match statistics of the client's Game over screen.
fn statistics(table: &Table, client: usize) -> Vec<RoundStatistics> {
    table.in_match(client, |view| match &view.phase {
        PhaseView::GameOver(over) => over.statistics.to_vec(),
        other => panic!("client {client} is not on Game over: {other:?}"),
    })
}

/// AC113. The match, with each plan's cost summed by hand; gold is 100 to
/// start and 200 x the round's number each round (R8.20):
///
/// | Round | Kestrel buys | units, techs, levels | Halcyon buys | units, techs, levels |
/// | --- | --- | --- | --- | --- |
/// | 1 | Strikers 200 | 200, 0, 0 | Chaff 100; Hardened Frame for Chaff 200 | 100, 200, 0 |
/// | 2 | Range Boost for Strikers 200 | 0, 200, 0 | a level for the Chaff 100 | 0, 0, 100 |
/// | 3 | a Sniper 100; Armour Boost for Strikers, their second tech, 400 | 100, 400, 0 | Scouts 100; Hardened Frame level 2 for Chaff, their second purchase, 400 | 100, 400, 0 |
/// | 4 | a Sniper, sold again | 0, 0, 0 | Frenzy for Chaff, undone | 0, 0, 0 |
///
/// The Chaff can level in round 2 because in round 1 they killed the three
/// Strikers, a tier 2 pack that gives 720 experience in all, which is a
/// tier 1 pack's threshold (section 12.4); the test checks that the level
/// was bought.
///
/// "A sold tech counting nowhere": selling a tech is the work of another
/// package. What holds here, and is what makes that true once a tech can be
/// sold, is that spending is read from the plans as they were applied: what
/// is bought and taken back in a build phase, round 4's Sniper and tech, is
/// in no plan and counts nowhere.
#[test]
fn ac113_the_spending_of_a_scripted_match_equals_the_plans_costs_summed_by_hand() {
    assert_eq!((PLAIN.starting_gold, PLAIN.gold_per_round), (100, 200));
    let mut table = Table::duel(59, fixed_delay(0), PLAIN);

    // Round 1.
    table.buy(KESTREL, UnitKind::Striker, 100, 100);
    table.buy_far(HALCYON, UnitKind::Chaff, 100, 100);
    buy_tech(&mut table, HALCYON, UnitKind::Chaff, Tech::HardenedFrame);
    let round_1 = fight(&mut table);
    assert_eq!(round_1.spent, [spent(0, 200, 0, 0), spent(1, 100, 200, 0)]);

    // R18.14: each pack's damage dealt, damage soaked and kills for the
    // round are those of its units (section 8.8, UN15), and in a battle of
    // two packs what one dealt the other soaked.
    let parts: Vec<PackDamage> = round_1
        .damage
        .iter()
        .flat_map(|row| row.packs.clone())
        .collect();
    assert_eq!(parts, round_1.from_units);
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0].damage_dealt, parts[1].damage_soaked);
    assert_eq!(parts[1].damage_dealt, parts[0].damage_soaked);
    let chaff = first_pack(&table, HALCYON);
    let chaff_part = parts.iter().find(|part| part.pack == chaff).expect("Chaff");
    assert_eq!(chaff_part.kills, 3, "the Chaff killed the three Strikers");
    assert!(chaff_part.damage_soaked > 0 && chaff_part.damage_dealt > 0);

    // Round 2.
    buy_tech(&mut table, KESTREL, UnitKind::Striker, Tech::RangeBoost);
    edit(&mut table, HALCYON, DraftEdit::BuyLevel { pack: chaff });
    let round_2 = fight(&mut table);
    assert_eq!(
        round_2.spent,
        [skipped(spent(0, 0, 200, 0)), skipped(spent(1, 0, 0, 100))]
    );
    let level = table.in_match(KESTREL, |view| view.state.players[1].packs[0].level);
    assert_eq!(level, 2, "the plan's level was applied");

    // Round 3: each player's second purchase for a kind costs 400.
    table.buy(KESTREL, UnitKind::Sniper, 300, 100);
    buy_tech(&mut table, KESTREL, UnitKind::Striker, Tech::ArmourBoost);
    table.buy_far(HALCYON, UnitKind::Scout, 300, 100);
    buy_tech(&mut table, HALCYON, UnitKind::Chaff, Tech::HardenedFrame);
    let round_3 = fight(&mut table);
    assert_eq!(
        round_3.spent,
        [
            skipped(spent(0, 100, 400, 0)),
            skipped(spent(1, 100, 400, 0))
        ]
    );

    // Round 4: what is bought and taken back is in no plan.
    edit(
        &mut table,
        KESTREL,
        DraftEdit::Buy {
            kind: UnitKind::Sniper,
        },
    );
    let sold = last_draft_pack(&table, KESTREL);
    edit(&mut table, KESTREL, DraftEdit::Refund { packs: vec![sold] });
    buy_tech(&mut table, HALCYON, UnitKind::Chaff, Tech::Frenzy);
    edit(&mut table, HALCYON, DraftEdit::Undo);
    let round_4 = fight(&mut table);
    assert_eq!(
        round_4.spent,
        [skipped(spent(0, 0, 0, 0)), skipped(spent(1, 0, 0, 0))]
    );

    // Game over: a bar is the player's spending up to that round.
    if table.end(KESTREL).is_none() {
        table.ok(HALCYON, Command::Surrender);
    }
    table.until(FRAME_MS, 5_000, "game over", |table| {
        table.end(KESTREL).is_some() && table.end(HALCYON).is_some()
    });
    let bars: Vec<(u32, Vec<PlayerRoundStatistics>)> = statistics(&table, KESTREL)
        .into_iter()
        .map(|mut round| {
            // Each skip of rounds 2 to `round` gave its 50 gold.
            for player in &mut round.players {
                assert_eq!(player.gold_from_cards, SKIP_GOLD * (round.round - 1));
                player.gold_from_cards = 0;
            }
            (round.round, round.players)
        })
        .collect();
    assert_eq!(
        bars,
        [
            // 200 | 100 + 200.
            (1, vec![bar(0, 200, 0, 0), bar(1, 100, 200, 0)]),
            // + 200 of techs | + 100 of levels.
            (2, vec![bar(0, 200, 200, 0), bar(1, 100, 200, 100)]),
            // 200 + 100, 200 + 400 | 100 + 100, 200 + 400, 100.
            (3, vec![bar(0, 300, 600, 0), bar(1, 200, 600, 100)]),
            // Nothing more.
            (4, vec![bar(0, 300, 600, 0), bar(1, 200, 600, 100)]),
        ]
    );
    assert_eq!(statistics(&table, HALCYON), statistics(&table, KESTREL));
}
