//! SPECS.md section 13.7, the Sandbox: what Run builds, and the buttons.

use session::view::{PhaseView, Place, PlayMode};
use sim::data::{layout, pack, techs_for};
use sim::rules::{PlannedPack, check_placement};
use sim::state::create_battle;
use sim::{Fx, LayoutId, Rng, Slot, Tech, TechLevels, UnitId, UnitKind, Vec2, WallLayoutId};
use ui::debug::{SandboxSetup, SandboxSide, SandboxSpeed};

use super::{MOST_TICKS_PER_FRAME, Sandbox, build_battle};

fn empty_side() -> SandboxSide {
    SandboxSide {
        packs: [0; UnitKind::COUNT],
        techs: [TechLevels::NONE; UnitKind::COUNT],
    }
}

fn setup(sides: [SandboxSide; 2], seed: u64) -> SandboxSetup {
    SandboxSetup {
        sides,
        seed,
        wall_layout: WallLayoutId::NONE,
    }
}

fn whole(value: i64) -> Fx {
    Fx::from_int(i32::try_from(value).expect("small"))
}

fn whole_of(value: Fx) -> i64 {
    i64::from(value.raw()) / i64::from(Fx::ONE.raw())
}

/// R8.34 by hand for the first pack in an empty zone: the first random try
/// is valid, at x = (x0 + x1) / 2 + (next % 101) - 50 and y = y0 + hh +
/// (next % (y1 - y0 - 2 hh + 1)), x drawn before y, from the generator
/// seeded with the seed.
#[test]
fn section_13_7_the_first_pack_is_where_the_first_try_of_r8_34_puts_it() {
    let seed = 42;
    let mut sides = [empty_side(), empty_side()];
    sides[0].packs[UnitKind::Striker as usize] = 1;
    let (state, _) = build_battle(&setup(sides, seed));

    let zone = layout(LayoutId::Duel).seats[0].deploy_zone;
    let (x0, x1, y0, y1) = (
        whole_of(zone.min.x),
        whole_of(zone.max.x),
        whole_of(zone.min.y),
        whole_of(zone.max.y),
    );
    let height = i64::from(pack(UnitKind::Striker).height.raw());
    let one = i64::from(Fx::ONE.raw());
    let hh = (height + 2 * one - 1) / (2 * one);
    let mut rng = Rng::from_seed(seed);
    let x = (x0 + x1) / 2 + i64::try_from(rng.next_u64() % 101).expect("small") - 50;
    let choices = u64::try_from(y1 - y0 - 2 * hh + 1).expect("the zone is high enough");
    let y = y0 + hh + i64::try_from(rng.next_u64() % choices).expect("small");

    let player = state.player(Slot(0)).expect("side 0");
    assert_eq!(player.packs.len(), 1);
    let placed = player.packs[0];
    assert_eq!(placed.kind, UnitKind::Striker);
    assert!(!placed.rotated, "R8.34: the pack is not rotated");
    assert_eq!(
        placed.centre,
        Vec2 {
            x: whole(x),
            y: whole(y)
        }
    );
    assert_eq!(placed.first_unit_id, UnitId::from_parts(Slot(0), 1));
}

/// "using one generator seeded with the seed: side 0 first, then side 1":
/// side 1's places depend on what side 0 drew, side 0's never on side 1.
#[test]
fn section_13_7_one_generator_serves_side_0_then_side_1() {
    let mut with_side_0 = [empty_side(), empty_side()];
    with_side_0[0].packs[UnitKind::Chaff as usize] = 3;
    with_side_0[1].packs[UnitKind::Chaff as usize] = 3;
    let mut side_1_alone = with_side_0;
    side_1_alone[0] = empty_side();
    let mut side_0_alone = with_side_0;
    side_0_alone[1] = empty_side();

    let (both, _) = build_battle(&setup(with_side_0, 9));
    let (only_1, _) = build_battle(&setup(side_1_alone, 9));
    let (only_0, _) = build_battle(&setup(side_0_alone, 9));
    let packs = |state: &sim::MatchState, slot: u8| state.players[usize::from(slot)].packs.clone();
    assert_eq!(packs(&both, 0), packs(&only_0, 0));
    assert_ne!(packs(&both, 1), packs(&only_1, 1));
    // The same setup gives the same battle; another seed another.
    assert_eq!(
        build_battle(&setup(with_side_0, 9)),
        build_battle(&setup(with_side_0, 9))
    );
    assert_ne!(
        packs(&build_battle(&setup(with_side_0, 10)).0, 0),
        packs(&both, 0)
    );
}

/// Kinds in the order of section 12.1, each pack valid against those
/// placed before it (R8.24), with the next free unit counter (R8.22).
#[test]
fn section_13_7_packs_go_in_kind_order_each_in_a_valid_place() {
    let mut full = empty_side();
    full.packs = [10; UnitKind::COUNT];
    let mut sides = [full, empty_side()];
    // A count above 10 is read as 10.
    sides[1].packs[UnitKind::Sniper as usize] = 200;
    let (state, battle) = build_battle(&setup(sides, 3));

    let side_0 = &state.players[0];
    assert!(!side_0.packs.is_empty());
    let kinds: Vec<u8> = side_0
        .packs
        .iter()
        .map(|placed| placed.kind as u8)
        .collect();
    let mut sorted = kinds.clone();
    sorted.sort_unstable();
    assert_eq!(kinds, sorted, "kinds in the order of section 12.1");
    for kind in UnitKind::ALL {
        let count = side_0
            .packs
            .iter()
            .filter(|placed| placed.kind == kind)
            .count();
        assert!(count <= 10);
    }

    let mut earlier: Vec<PlannedPack> = Vec::new();
    let mut counter = 1;
    for placed in &side_0.packs {
        assert_eq!(
            check_placement(
                &state_without_packs(&state),
                Slot(0),
                &earlier,
                placed.kind,
                placed.centre,
                false
            ),
            Ok(()),
            "{placed:?}"
        );
        assert_eq!(placed.first_unit_id, UnitId::from_parts(Slot(0), counter));
        counter += pack(placed.kind).size;
        earlier.push(PlannedPack {
            kind: placed.kind as u8,
            centre: placed.centre,
            rotated: false,
            first_unit_id: placed.first_unit_id,
        });
    }
    assert_eq!(side_0.next_unit_counter, counter);
    assert_eq!(state.players[1].packs.len(), 10);
    // Every unit of every placed pack is in the battle.
    let units: u32 = state
        .players
        .iter()
        .flat_map(|player| &player.packs)
        .map(|placed| pack(placed.kind).size)
        .sum();
    assert_eq!(battle.units.len(), usize::try_from(units).expect("small"));
}

/// "a pack for which the rule finds no place is left out": side 0's zone is
/// tiled with Snipers' boxes from an earlier round but for one hole the
/// size of a Sniper's box. A Chaff pack does not fit and is left out; the
/// Sniper pack after it (section 12.1 order) is still tried, and goes into
/// the hole; a second Sniper finds no place either.
#[test]
fn section_13_7_a_pack_with_no_place_is_left_out_and_the_rest_are_tried() {
    let zone = layout(LayoutId::Duel).seats[0].deploy_zone;
    let side = whole_of(pack(UnitKind::Sniper).width);
    assert_eq!(side, whole_of(pack(UnitKind::Sniper).height));
    let hole = Vec2 {
        x: whole(whole_of(zone.min.x) + 5 * side + side / 2),
        y: whole(whole_of(zone.min.y) + 3 * side + side / 2),
    };
    let mut state = sim::rules::new_match(LayoutId::Duel, WallLayoutId::NONE);
    let player = state.player_mut(Slot(0)).expect("side 0");
    let mut counter = 1;
    let mut y = whole_of(zone.min.y) + side / 2;
    while y + side / 2 <= whole_of(zone.max.y) {
        let mut x = whole_of(zone.min.x) + side / 2;
        while x + side / 2 <= whole_of(zone.max.x) {
            let centre = Vec2 {
                x: whole(x),
                y: whole(y),
            };
            if centre != hole {
                player.packs.push(sim::PlacedPack {
                    kind: UnitKind::Sniper,
                    centre,
                    rotated: false,
                    first_unit_id: UnitId::from_parts(Slot(0), counter),
                    round: 1,
                    level: 1,
                    xp: 0,
                    paid: sim::data::pack(UnitKind::Sniper).cost,
                });
                counter += pack(UnitKind::Sniper).size;
            }
            x += side;
        }
        y += side;
    }
    player.next_unit_counter = counter;

    let mut asked = empty_side();
    asked.packs[UnitKind::Chaff as usize] = 1;
    asked.packs[UnitKind::Sniper as usize] = 2;
    let held = state.players[0].packs.len();
    super::place_side(&mut state, Slot(0), &asked, &mut ai::Draws::from_seed(1));
    let placed = &state.players[0].packs[held..];
    assert_eq!(placed.len(), 1, "{placed:?}");
    assert_eq!(placed[0].kind, UnitKind::Sniper);
    assert_eq!(placed[0].centre, hole);
    assert_eq!(
        placed[0].first_unit_id,
        UnitId::from_parts(Slot(0), counter)
    );
}

/// Every pack of both sides, in the order placed: (side, kind, x, y).
fn places(state: &sim::MatchState) -> Vec<(u8, u8, i64, i64)> {
    state
        .players
        .iter()
        .flat_map(|player| {
            player.packs.iter().map(move |placed| {
                assert!(!placed.rotated);
                (
                    player.slot.0,
                    placed.kind as u8,
                    whole_of(placed.centre.x),
                    whole_of(placed.centre.y),
                )
            })
        })
        .collect()
}

/// One number for a list of places, for the pins below: each field folded
/// in, in order (FNV-1a over the fields as 64-bit words).
const PLACES_SUM_START: u64 = 0xcbf2_9ce4_8422_2325;

fn places_sum(sum: u64, places: &[(u8, u8, i64, i64)]) -> u64 {
    places.iter().fold(sum, |sum, &(side, kind, x, y)| {
        [u64::from(side), u64::from(kind), x as u64, y as u64]
            .into_iter()
            .fold(sum, |sum, word| {
                (sum ^ word).wrapping_mul(0x0000_0100_0000_01b3)
            })
    })
}

/// The setups of the wide pin: for each seed, both sides with counts that
/// change with the seed and the kind, crowded enough that random tries
/// fail and the scan runs, on each wall layout the duel allows and none.
fn pin_setups() -> Vec<SandboxSetup> {
    let mut walls = vec![WallLayoutId::NONE];
    walls.extend(layout(LayoutId::Duel).walls_allowed);
    let mut setups = Vec::new();
    for seed in 0..40_u64 {
        for &wall_layout in &walls {
            let mut sides = [empty_side(), empty_side()];
            for (side, counts) in sides.iter_mut().enumerate() {
                for kind in UnitKind::ALL {
                    let mixed = seed * 7 + (kind as u64) * 3 + (side as u64) * 5;
                    counts.packs[kind as usize] = u8::try_from(mixed % 11).expect("small");
                }
                // No Echo packs: their box changed when the pack became one
                // unit (A193), and the pin is of the placement, not of a
                // pack's size.
                counts.packs[UnitKind::Echo as usize] = 0;
                // Nor Summoner packs: the count and the sum were recorded
                // with the fifteen kinds before it, and stay those setups'.
                counts.packs[UnitKind::Summoner as usize] = 0;
            }
            setups.push(SandboxSetup {
                sides,
                seed: seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ u64::from(wall_layout.0),
                wall_layout,
            });
        }
    }
    setups
}

/// Q395: the sandbox places through the AI's search (`ai::find_position`).
/// These places come from R8.34 written a second time from the rule's text,
/// outside this code, on the duel layout of section 12.5; on the arena of
/// version 0.6.1 that writing gives the places recorded from the copy of
/// R8.34 the sandbox had of its own before that copy was removed. The same
/// packs go to the same places.
#[test]
fn section_13_7_the_places_are_those_the_sandbox_own_copy_of_r8_34_gave() {
    let mut sides = [empty_side(), empty_side()];
    sides[0].packs[UnitKind::Striker as usize] = 3;
    sides[0].packs[UnitKind::Artillery as usize] = 2;
    sides[0].packs[UnitKind::Chaff as usize] = 4;
    sides[0].packs[UnitKind::Shield as usize] = 1;
    sides[1].packs[UnitKind::Sentinel as usize] = 2;
    sides[1].packs[UnitKind::Sniper as usize] = 3;
    sides[1].packs[UnitKind::Interceptor as usize] = 2;
    let (state, _) = build_battle(&setup(sides, 2026));
    assert_eq!(
        places(&state),
        vec![
            (0, 0, 537, 1006),
            (0, 0, 523, 1032),
            (0, 0, 541, 1088),
            (0, 5, 540, 2845),
            (0, 5, 516, 2287),
            (0, 6, 497, 422),
            (0, 6, 503, 110),
            (0, 6, 504, 2997),
            (0, 6, 487, 3402),
            (0, 11, 483, 2237),
            (1, 1, 1511, 419),
            (1, 1, 1477, 1963),
            (1, 7, 1534, 3384),
            (1, 7, 1509, 2422),
            (1, 7, 1461, 196),
            (1, 12, 1510, 651),
            (1, 12, 1480, 2870),
        ]
    );
}

/// Q395, the wide pin: 40 seeds on every wall layout of the duel, both
/// sides with up to 10 packs of every kind but the Echo and the Summoner.
/// The count and the sum of all places, 33,594 and the one below, come from
/// R8.34 written a second time from the rule's text, outside this code, on
/// the arena, the zones and the walls of section 12.5, so they do not come
/// from the code under test. On the arena of version 0.6.1 that writing
/// gives the count and the sum recorded then, 33,594 and
/// `0xb500_2b55_af2b_32d5`, which the code as it was at `f766d573` gave.
#[test]
fn section_13_7_many_setups_place_as_the_sandbox_own_copy_of_r8_34_did() {
    let mut sum = PLACES_SUM_START;
    let mut placed_packs = 0;
    for setup in pin_setups() {
        let placed = places(&build_battle(&setup).0);
        placed_packs += placed.len();
        sum = places_sum(sum, &placed);
    }
    assert_eq!(placed_packs, 33_594);
    assert_eq!(sum, 0xa1a3_3889_694b_3361);
}

/// Side 0's zone of the duel with every other box of a Sniper's size held
/// by a Sniper pack of an earlier round, as a chessboard: what is free is
/// boxes of that size, so most random tries fail and the scan of R8.34
/// places most packs, and many packs find no place at all.
fn chessboard_state() -> sim::MatchState {
    let zone = layout(LayoutId::Duel).seats[0].deploy_zone;
    let side = whole_of(pack(UnitKind::Sniper).width);
    let mut state = sim::rules::new_match(LayoutId::Duel, WallLayoutId::NONE);
    let player = state.player_mut(Slot(0)).expect("side 0");
    let mut counter = 1;
    let mut row = 0;
    let mut y = whole_of(zone.min.y) + side / 2;
    while y + side / 2 <= whole_of(zone.max.y) {
        let mut column = 0;
        let mut x = whole_of(zone.min.x) + side / 2;
        while x + side / 2 <= whole_of(zone.max.x) {
            if (row + column) % 2 == 0 {
                player.packs.push(sim::PlacedPack {
                    kind: UnitKind::Sniper,
                    centre: Vec2 {
                        x: whole(x),
                        y: whole(y),
                    },
                    rotated: false,
                    first_unit_id: UnitId::from_parts(Slot(0), counter),
                    round: 1,
                    level: 1,
                    xp: 0,
                    paid: sim::data::pack(UnitKind::Sniper).cost,
                });
                counter += pack(UnitKind::Sniper).size;
            }
            x += side;
            column += 1;
        }
        y += side;
        row += 1;
    }
    player.next_unit_counter = counter;
    state
}

/// Q395, the scan: on the chessboard, 10 Sniper packs and one of every
/// other kind for each of 4 seeds. By R8.34 written a second time from the
/// rule's text, outside this code, 37 of the 40 packs placed are placed by
/// the scan and 3 by a random try; the 60 others find no place after all
/// their tries. The count and the sum of the places come from that writing,
/// which on the arena of version 0.6.1 gives those recorded from the
/// sandbox's own copy of R8.34 before it was removed.
#[test]
fn section_13_7_a_crowded_zone_is_filled_as_the_sandbox_own_copy_of_r8_34_did() {
    let mut asked = empty_side();
    asked.packs = [1; UnitKind::COUNT];
    asked.packs[UnitKind::Sniper as usize] = 10;
    let mut sum = PLACES_SUM_START;
    let mut placed_packs = 0;
    for seed in 0..4 {
        let mut state = chessboard_state();
        let held = state.players[0].packs.len();
        super::place_side(&mut state, Slot(0), &asked, &mut ai::Draws::from_seed(seed));
        state.players[0].packs.drain(..held);
        let placed = places(&state);
        placed_packs += placed.len();
        sum = places_sum(sum, &placed);
    }
    // 25 packs asked for each seed; the 10 Snipers find a place.
    assert_eq!(placed_packs, 40);
    assert_eq!(sum, 0xbacc_a89f_5660_f1fd);
}

/// The match state with no packs: what each pack was placed against, with
/// the packs before it given as `earlier`.
fn state_without_packs(state: &sim::MatchState) -> sim::MatchState {
    let mut bare = state.clone();
    for player in &mut bare.players {
        player.packs.clear();
    }
    bare
}

/// "Every checked tech is applied in the order of section 12.3, without
/// gold or the limits of R8.22"; a level for a tech that is no tech of the
/// kind is ignored.
#[test]
fn section_13_7_every_checked_tech_is_applied_in_the_order_of_12_3() {
    let mut side = empty_side();
    side.packs[UnitKind::Striker as usize] = 1;
    for kind in UnitKind::ALL {
        side.techs[kind as usize] = TechLevels([1; Tech::COUNT]);
    }
    let (state, battle) = build_battle(&setup([side, empty_side()], 5));
    let expected: Vec<_> = UnitKind::ALL
        .iter()
        .flat_map(|&kind| techs_for(kind).iter().map(move |&tech| (kind, tech)))
        .collect();
    let owned: Vec<_> = state.players[0]
        .techs
        .iter()
        .map(|owned| (owned.kind, owned.tech))
        .collect();
    assert_eq!(owned, expected);
    // R17.13: what a match starts with, untouched.
    assert_eq!(state.players[0].gold, 100, "no gold is spent or needed");
    for &tech in techs_for(UnitKind::Striker) {
        assert!(battle.players[0].techs[UnitKind::Striker as usize].has(tech));
    }
    assert!(state.players[1].techs.is_empty());
}

/// "Then it creates the battle with the seed as round seed", on the duel
/// layout with the wall layout chosen; a wall layout that does not exist is
/// none.
#[test]
fn section_13_7_the_battle_is_created_with_the_seed_as_round_seed() {
    let mut sides = [empty_side(), empty_side()];
    sides[0].packs[UnitKind::Bruiser as usize] = 2;
    sides[1].packs[UnitKind::Scout as usize] = 2;
    let mut walled = setup(sides, 77);
    walled.wall_layout = WallLayoutId(3);
    let (state, battle) = build_battle(&walled);
    assert_eq!(state.layout, LayoutId::Duel);
    assert_eq!(state.wall_layout, WallLayoutId(3));
    assert_eq!(battle, create_battle(&state, 77));
    assert_eq!(battle.tick, 0);

    walled.wall_layout = WallLayoutId(200);
    assert_eq!(build_battle(&walled).0.wall_layout, WallLayoutId::NONE);
}

fn running_sandbox() -> Sandbox {
    let mut sides = [empty_side(), empty_side()];
    sides[0].packs[UnitKind::Striker as usize] = 2;
    sides[1].packs[UnitKind::Sentinel as usize] = 2;
    let mut sandbox = Sandbox::new(None);
    sandbox.run(&setup(sides, 1));
    sandbox
}

fn tick_of(sandbox: &Sandbox) -> u32 {
    let view = sandbox.view().expect("a battle");
    let Place::Match(in_match) = &view.place else {
        panic!("a match place");
    };
    let PhaseView::Battle(battle) = &in_match.phase else {
        panic!("the Battle screen");
    };
    battle.battle.tick
}

/// Run, Pause, Step, Reset and the speeds of 1x to 16x, with up to 32
/// ticks a frame.
#[test]
fn section_13_7_the_buttons_and_the_speeds() {
    let mut sandbox = Sandbox::new(None);
    assert!(sandbox.view().is_none(), "no battle before Run");
    assert_eq!(sandbox.advance(1_000).ticks, 0);

    let mut sandbox = running_sandbox();
    assert_eq!(sandbox.advance(100).ticks, 3, "1x");
    sandbox.set_speed(SandboxSpeed::X16);
    assert_eq!(sandbox.advance(1_000).ticks, MOST_TICKS_PER_FRAME);
    sandbox.set_speed(SandboxSpeed::X8);
    assert_eq!(sandbox.advance(100).ticks, 24);
    assert_eq!(tick_of(&sandbox), 59);

    sandbox.toggle_pause();
    assert_eq!(sandbox.advance(1_000).ticks, 0, "paused");
    sandbox.step();
    assert_eq!(tick_of(&sandbox), 60, "Step runs one tick");
    sandbox.toggle_pause();
    assert!(sandbox.advance(100).ticks > 0, "Pause again goes on");

    // Step while running pauses.
    sandbox.step();
    assert_eq!(sandbox.advance(1_000).ticks, 0);

    // Run again starts a new battle, running, with a match ID of its own.
    let first_id = match &sandbox.view().expect("a battle").place {
        Place::Match(in_match) => in_match.match_id,
        _ => panic!("a match"),
    };
    sandbox.run(&setup([empty_side(), empty_side()], 1));
    assert_eq!(tick_of(&sandbox), 0);
    match &sandbox.view().expect("a battle").place {
        Place::Match(in_match) => assert_ne!(in_match.match_id, first_id),
        _ => panic!("a match"),
    }

    sandbox.reset();
    assert!(sandbox.view().is_none(), "Reset drops the battle");
}

/// The sandbox's view: on the Battle screen's view, slot 0's, with no sync
/// line and no chat.
#[test]
fn section_13_7_the_battle_is_shown_on_the_battle_screens_view() {
    let sandbox = running_sandbox();
    let view = sandbox.view().expect("a battle");
    assert_eq!(view.online, session::view::OnlineView::default());
    let Place::Match(in_match) = &view.place else {
        panic!("a match place");
    };
    assert_eq!(in_match.mode, PlayMode::Sandbox);
    assert_eq!(in_match.local_slot, Slot(0));
    let names: Vec<&str> = in_match.players.iter().map(|player| player.name).collect();
    assert_eq!(names, ["Player 1", "Player 2"]);
    assert!(matches!(in_match.phase, PhaseView::Battle(_)));
    assert_eq!(in_match.last_digest.map(|digest| digest.tick), Some(0));
}

/// Section 13.7: the fault injection applies to every battle on this
/// client, the sandbox's included.
#[test]
fn section_13_7_the_sandbox_battle_goes_through_the_fault_injection() {
    let mut sides = [empty_side(), empty_side()];
    sides[0].packs[UnitKind::Striker as usize] = 1;
    let built = setup(sides, 1);
    let mut clean = Sandbox::new(None);
    clean.run(&built);
    let mut faulty = Sandbox::new(Some(0));
    faulty.run(&built);
    let digest = |sandbox: &Sandbox| match &sandbox.view().expect("a battle").place {
        Place::Match(in_match) => in_match.last_digest,
        _ => None,
    };
    assert_ne!(digest(&clean), digest(&faulty));
}
