//! R8.33: what the counter-picking builder knows of the last round that
//! counted: whether another team won it, and the opposing army that fought
//! it, counted by category.

use ai::{CategoryCounts, LastRound, opposing_army, won_by_another_team};
use sim::rules::{LpLoss, PlacedPack, RoundOutcome, RoundResult, new_match};
use sim::state::create_battle;
use sim::{
    BattleState, Category, Fx, LayoutId, Slot, TeamId, UnitId, UnitKind, Vec2, WallLayoutId,
};

fn pack(slot: u8, kind: UnitKind, counter: u32, x: i32, y: i32) -> PlacedPack {
    PlacedPack {
        kind,
        centre: Vec2 {
            x: Fx::from_int(x),
            y: Fx::from_int(y),
        },
        rotated: false,
        first_unit_id: UnitId::from_parts(Slot(slot), counter),
        round: 1,
        level: 1,
        xp: 0,
    }
}

/// A duel's battle at tick 0. Player 0 fielded Strikers (3 ranged),
/// Sentinels (2 frontline), Chaff (18 swarm) and Shields (2 support);
/// player 1 fielded Dragoons (4 frontline) and a Sniper (1 ranged).
fn battle() -> BattleState {
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    state.round = 1;
    state.players[0].packs = vec![
        pack(0, UnitKind::Striker, 1, 100, 100),
        pack(0, UnitKind::Sentinel, 4, 100, 300),
        pack(0, UnitKind::Chaff, 6, 100, 500),
        pack(0, UnitKind::Shield, 24, 100, 700),
    ];
    state.players[1].packs = vec![
        pack(1, UnitKind::Dragoon, 1, 860, 100),
        pack(1, UnitKind::Sniper, 5, 860, 300),
    ];
    create_battle(&state, 1)
}

fn result(outcome: RoundOutcome, winner_team: Option<u8>) -> RoundResult {
    RoundResult {
        outcome,
        winner_team: winner_team.map(TeamId),
        lp_losses: vec![
            LpLoss {
                slot: Slot(0),
                loss: 0,
            },
            LpLoss {
                slot: Slot(1),
                loss: 0,
            },
        ],
    }
}

#[test]
fn r8_33_the_opposing_army_counts_every_unit_of_the_other_teams_by_category() {
    let battle = battle();
    assert_eq!(
        opposing_army(&battle, TeamId(1)),
        CategoryCounts {
            frontline: 2,
            ranged: 3,
            support: 2,
            swarm: 18,
        }
    );
    assert_eq!(
        opposing_army(&battle, TeamId(0)),
        CategoryCounts {
            frontline: 4,
            ranged: 1,
            support: 0,
            swarm: 0,
        }
    );
}

#[test]
fn r8_33_the_echo_counts_as_ranged() {
    // R8.33: ranged is Striker, Ranger, Artillery, Sniper, Echo. Player 1
    // adds a pack of Echoes: 2 more ranged units.
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    state.round = 1;
    state.players[0].packs = vec![pack(0, UnitKind::Striker, 1, 100, 100)];
    state.players[1].packs = vec![
        pack(1, UnitKind::Sniper, 1, 860, 300),
        pack(1, UnitKind::Echo, 2, 860, 500),
    ];
    let battle = create_battle(&state, 1);
    assert_eq!(
        opposing_army(&battle, TeamId(0)),
        CategoryCounts {
            frontline: 0,
            ranged: 3,
            support: 0,
            swarm: 0,
        }
    );
}

#[test]
fn r8_33_the_seeder_counts_as_support() {
    // R8.33: support is Shield, Interceptor, Seeder. Player 1 adds a pack
    // of Seeders to a pack of Shields: 2 + 2 support units.
    let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
    state.round = 1;
    state.players[0].packs = vec![pack(0, UnitKind::Striker, 1, 100, 100)];
    state.players[1].packs = vec![
        pack(1, UnitKind::Shield, 1, 860, 300),
        pack(1, UnitKind::Seeder, 3, 860, 500),
    ];
    let battle = create_battle(&state, 1);
    assert_eq!(
        opposing_army(&battle, TeamId(0)),
        CategoryCounts {
            frontline: 0,
            ranged: 0,
            support: 4,
            swarm: 0,
        }
    );
}

#[test]
fn r8_33_units_that_died_count_and_units_spawned_in_the_battle_do_not() {
    // The army at the start of the battle: a unit that died later still
    // fought it; a Chaff spawned by Scavenge (R8.10) was not there.
    let mut battle = battle();
    for unit in battle.units.iter_mut().filter(|unit| unit.owner == Slot(0)) {
        unit.alive = false;
    }
    let mut spawned = battle
        .units
        .iter()
        .find(|unit| unit.kind == UnitKind::Chaff)
        .cloned()
        .expect("player 0 has Chaff");
    spawned.id = UnitId::spawned(Slot(0), 1);
    battle.units.push(spawned);
    assert_eq!(
        opposing_army(&battle, TeamId(1)),
        CategoryCounts {
            frontline: 2,
            ranged: 3,
            support: 2,
            swarm: 18,
        }
    );
}

#[test]
fn r8_33_counts_are_read_by_category_and_summed_to_n() {
    let counts = CategoryCounts {
        frontline: 2,
        ranged: 3,
        support: 5,
        swarm: 7,
    };
    assert_eq!(counts.of(Category::Frontline), 2);
    assert_eq!(counts.of(Category::Ranged), 3);
    assert_eq!(counts.of(Category::Support), 5);
    assert_eq!(counts.of(Category::Swarm), 7);
    assert_eq!(counts.total(), 17);
    assert_eq!(CategoryCounts::default().total(), 0);
}

#[test]
fn r8_33_only_a_win_by_another_team_is_a_lost_round() {
    let ai_team = TeamId(1);
    assert!(won_by_another_team(
        &result(RoundOutcome::Win, Some(0)),
        ai_team
    ));
    assert!(!won_by_another_team(
        &result(RoundOutcome::Win, Some(1)),
        ai_team
    ));
    assert!(!won_by_another_team(
        &result(RoundOutcome::Draw, None),
        ai_team
    ));
    assert!(!won_by_another_team(
        &result(RoundOutcome::Timeout, None),
        ai_team
    ));
}

#[test]
fn r8_33_the_last_round_is_read_from_its_battle_and_result() {
    let battle = battle();
    assert_eq!(
        LastRound::of_battle(&battle, &result(RoundOutcome::Win, Some(0)), TeamId(1)),
        LastRound {
            won_by_another_team: true,
            opposing_army: CategoryCounts {
                frontline: 2,
                ranged: 3,
                support: 2,
                swarm: 18,
            },
        }
    );
    let after_a_timeout =
        LastRound::of_battle(&battle, &result(RoundOutcome::Timeout, None), TeamId(1));
    assert!(!after_a_timeout.won_by_another_team);
}

#[test]
fn r8_33_before_the_first_battle_nothing_is_known() {
    assert_eq!(
        LastRound::default(),
        LastRound {
            won_by_another_team: false,
            opposing_army: CategoryCounts {
                frontline: 0,
                ranged: 0,
                support: 0,
                swarm: 0,
            },
        }
    );
}
