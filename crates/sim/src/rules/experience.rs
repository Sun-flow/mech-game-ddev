//! Levels and experience outside a battle (SPECS.md rules R17.6, R17.9 and
//! R17.10, with the numbers of section 12.4).

use super::cards::prices::{level_price_of, share_of};
use super::plan::{LevelFault, PlanError, PlanFault};
use super::{MatchState, PlacedPack, PlayerState};
use crate::data::card_economy::DRILLED_CREWS_XP;
use crate::data::{Card, UnitKind, pack, rule_constants};
use crate::num::{PackId, Slot, UnitId};
use crate::state::BattleState;

/// Section 12.4: the experience the units of a pack of `kind` give in all at
/// level 1, by the pack's tier: 360, 720 or 1,080.
pub fn pack_experience(kind: UnitKind) -> u32 {
    rule_constants()
        .xp_given_per_tier
        .saturating_mul(pack(kind).tier)
}

/// R17.8: w, the experience the death of one unit of `kind` at `level` gives:
/// (what its pack gives in all at level 1) x `level` / the size of its pack,
/// rounded down.
pub fn kill_experience(kind: UnitKind, level: u8) -> u32 {
    if kind.is_spawned_kind() {
        // R21.13: a Thrall has no pack; its death gives 30 x its level.
        return rule_constants()
            .thrall_experience
            .saturating_mul(u32::from(level));
    }
    let in_all = u64::from(pack_experience(kind)) * u64::from(level);
    let each = in_all / u64::from(pack(kind).size.max(1));
    u32::try_from(each).unwrap_or(u32::MAX)
}

/// R17.10: the experience a pack of `kind` at `level` needs to level: (the
/// base threshold of its tier) x `level` x `level`.
pub fn level_threshold(kind: UnitKind, level: u32) -> u64 {
    let base = u64::from(rule_constants().xp_threshold_per_tier) * u64::from(pack(kind).tier);
    base.saturating_mul(u64::from(level))
        .saturating_mul(u64::from(level))
}

/// R17.10: whether `placed` can level: its `xp` is at least its threshold.
pub fn can_level(placed: &PlacedPack) -> bool {
    u64::from(placed.xp) >= level_threshold(placed.kind, placed.level)
}

/// R8.22, the step between 4 and 5, for one pack: the level and the
/// experience of the pack `named`, of `kind`, at `level` with `xp`, after
/// the entries of `levels` that name it, each taking its threshold from
/// the experience and adding 1 to the level. It is what a screen shows for
/// an own pack while the plan is a draft (Q139), and it checks nothing: an
/// entry the pack has not the experience for leaves it with none.
pub fn after_levels(
    kind: UnitKind,
    level: u32,
    xp: u32,
    named: UnitId,
    levels: &[UnitId],
) -> (u32, u64) {
    let bought = levels.iter().filter(|&&each| each == named);
    bought.fold((level, u64::from(xp)), |(level, xp), _| {
        (
            level.saturating_add(1),
            xp.saturating_sub(level_threshold(kind, level)),
        )
    })
}

/// A pack of an earlier round after the levels a plan buys for it.
pub(super) struct LevelledPack {
    /// Its place in the player's placed packs.
    pub(super) index: usize,
    /// Its level after the plan.
    pub(super) level: u32,
    /// Its experience after the plan.
    pub(super) xp: u32,
}

/// R8.22, the step between 4 and 5: every entry of `levels` names a pack
/// the player placed in an earlier round, and that pack can level, counting
/// the entries before it. Returns each levelled pack once, as the plan
/// leaves it: an entry takes the threshold from the pack's `xp` and adds 1
/// to its `level`.
pub(super) fn check_levels(
    player: &PlayerState,
    levels: &[UnitId],
) -> Result<Vec<LevelledPack>, PlanError> {
    let mut levelled: Vec<LevelledPack> = Vec::new();
    for (entry, &named) in levels.iter().enumerate() {
        let fault = |fault| PlanError::at_entry(PlanFault::Level(fault), entry);
        // The player's placed packs are all of earlier rounds: this round's
        // are in the plan, not in the match state yet.
        let index = player
            .pack_index(named)
            .ok_or_else(|| fault(LevelFault::NoSuchPack))?;
        let placed = player
            .packs
            .get(index)
            .ok_or_else(|| fault(LevelFault::NoSuchPack))?;
        let place = match levelled.iter().position(|pack| pack.index == index) {
            Some(place) => place,
            None => {
                levelled.push(LevelledPack {
                    index,
                    level: placed.level,
                    xp: placed.xp,
                });
                levelled.len() - 1
            }
        };
        let Some(so_far) = levelled.get_mut(place) else {
            return Err(fault(LevelFault::NoSuchPack));
        };
        let threshold = level_threshold(placed.kind, so_far.level);
        let left = u64::from(so_far.xp)
            .checked_sub(threshold)
            .ok_or_else(|| fault(LevelFault::NotEnoughXp))?;
        // What is left is no more than the `u32` it was taken from.
        so_far.xp = u32::try_from(left).unwrap_or(u32::MAX);
        so_far.level = so_far.level.saturating_add(1);
    }
    Ok(levelled)
}

/// R17.10: the summed cost of the plan's levels: each costs its price for
/// the player, its pack's cost (section 12.2, R20.16), each time. `None`
/// when the sum does not fit; an entry that names no pack, which
/// [`check_levels`] has refused, costs nothing.
pub(super) fn levels_cost(player: &PlayerState, levels: &[UnitId]) -> Option<u32> {
    levels.iter().try_fold(0u32, |cost, &named| {
        cost.checked_add(level_price_of(player, named))
    })
}

/// R17.9, for a round that counts: each unit's `xp_earned` is added to its
/// pack's `xp`; a spawned unit's goes to the pack it counts towards. "For a
/// player who holds Drilled Crews, what each pack receives in all is first
/// multiplied by 5/4 and rounded down (R20.18)." A unit whose pack is not in
/// the match state adds nothing.
pub fn record_experience(state: &mut MatchState, battle: &BattleState) {
    for ((owner, pack), in_all) in experience_received(battle) {
        let Some(player) = state.player_mut(owner) else {
            continue;
        };
        let gained = if player.holds(Card::DrilledCrews) {
            share_of(in_all, DRILLED_CREWS_XP)
        } else {
            in_all
        };
        let index = player.pack_index(UnitId(pack.0));
        if let Some(placed) = index.and_then(|index| player.packs.get_mut(index)) {
            placed.xp = placed.xp.saturating_add(gained);
        }
    }
}

/// What the units of each pack earned in `battle` in all, in ascending order
/// of the pack's owner and ID; a pack whose units earned nothing is not in
/// it.
fn experience_received(battle: &BattleState) -> Vec<((Slot, PackId), u32)> {
    let mut received: Vec<((Slot, PackId), u32)> = Vec::new();
    for unit in battle.units.iter().filter(|unit| unit.xp_earned > 0) {
        let pack = (unit.owner, unit.pack_id);
        match received.binary_search_by_key(&pack, |&(pack, _)| pack) {
            Ok(place) => {
                if let Some((_, in_all)) = received.get_mut(place) {
                    *in_all = in_all.saturating_add(unit.xp_earned);
                }
            }
            Err(place) => received.insert(place, (pack, unit.xp_earned)),
        }
    }
    received
}

#[cfg(test)]
mod tests {
    use super::{can_level, kill_experience, level_threshold, pack_experience};
    use crate::data::{LayoutId, Tech, UnitKind, WallLayoutId, pack, packs};
    use crate::num::{Fx, PackId, Slot, UnitId};
    use crate::rules::match_state::test_support::{
        battle, placed_pack, plan, planned_pack, planned_tech, unit,
    };
    use crate::rules::{
        LevelFault, MatchState, PlacedPack, PlanError, PlanFault, RoundPlan, TechFault, apply_plan,
        army_value, new_match, record_statistics, round_result, validate_plan,
    };
    use crate::state::{Unit, create_battle};
    use crate::testing::point;

    /// Player 0's Strikers pack of round 1: units 1 to 3.
    const STRIKERS: u32 = 1;
    /// Player 0's Chaff pack of round 1: units 4 to 21.
    const CHAFF: u32 = 4;

    fn rejected(fault: LevelFault, index: u32) -> Result<u32, PlanError> {
        Err(PlanError {
            fault: PlanFault::Level(fault),
            index: Some(index),
        })
    }

    fn levels(named: &[u32]) -> RoundPlan {
        RoundPlan {
            levels: named.iter().map(|&id| UnitId(id)).collect(),
            ..RoundPlan::default()
        }
    }

    /// A duel in round 2: player 0 placed Strikers and Chaff in round 1,
    /// the Strikers holding `xp`, and holds `gold`.
    fn round_two(xp: u32, gold: u32) -> MatchState {
        let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
        state.round = 2;
        let player = &mut state.players[0];
        player.gold = gold;
        player.packs = vec![
            PlacedPack {
                xp,
                ..placed_pack(UnitKind::Striker, 0, STRIKERS, point(400, 480), 1)
            },
            placed_pack(UnitKind::Chaff, 0, CHAFF, point(200, 100), 1),
        ];
        player.next_unit_counter = 22;
        state
    }

    #[test]
    fn section_12_4_a_pack_gives_360_and_needs_720_for_each_tier() {
        for row in packs() {
            assert_eq!(pack_experience(row.kind), 360 * row.tier, "{:?}", row.kind);
            assert_eq!(
                level_threshold(row.kind, 1),
                720 * u64::from(row.tier),
                "{:?}",
                row.kind
            );
            // 360 divides by every pack size, so nothing is lost.
            assert_eq!(
                kill_experience(row.kind, 1) * row.size,
                pack_experience(row.kind)
            );
        }
        assert_eq!(pack_experience(UnitKind::Chaff), 360);
        assert_eq!(pack_experience(UnitKind::Striker), 720);
        assert_eq!(pack_experience(UnitKind::Artillery), 1_080);
        assert_eq!(level_threshold(UnitKind::Sniper, 1), 720);
        assert_eq!(level_threshold(UnitKind::Striker, 1), 1_440);
        assert_eq!(level_threshold(UnitKind::Shield, 1), 2_160);
    }

    #[test]
    fn r17_10_the_threshold_is_the_base_times_the_level_squared() {
        assert_eq!(level_threshold(UnitKind::Striker, 2), 5_760);
        assert_eq!(level_threshold(UnitKind::Striker, 3), 12_960);
        assert_eq!(level_threshold(UnitKind::Chaff, 10), 72_000);
        // There is no highest level: the threshold never wraps, and past
        // what 64 bits hold it is more than any pack's experience.
        assert_eq!(level_threshold(UnitKind::Chaff, 100_000), 7_200_000_000_000);
        assert_eq!(level_threshold(UnitKind::Shield, u32::MAX), u64::MAX);
    }

    #[test]
    fn r17_6_a_pack_is_bought_at_level_1_with_no_experience() {
        let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
        state.round = 1;
        state.players[0].gold = 200;
        let bought = plan(
            &[planned_pack(UnitKind::Striker, 0, 1, point(400, 480))],
            &[],
        );
        assert_eq!(apply_plan(&mut state, Slot(0), &bought), Ok(0));
        let placed = state.players[0].packs[0];
        assert_eq!((placed.level, placed.xp), (1, 0));
        assert!(!can_level(&placed));
    }

    /// R8.22 and Q139: a pack after the levels a plan names for it: each
    /// takes its threshold, 1,440 and then 5,760 for Strikers, and entries
    /// naming other packs do not count.
    #[test]
    fn r8_22_after_levels_each_entry_takes_its_threshold_and_adds_a_level() {
        use super::after_levels;
        let (own, other) = (UnitId(7), UnitId(9));
        let after = |xp, levels: &[UnitId]| after_levels(UnitKind::Striker, 1, xp, own, levels);
        assert_eq!(after(1_500, &[]), (1, 1_500));
        assert_eq!(after(1_500, &[other]), (1, 1_500));
        assert_eq!(after(1_500, &[own]), (2, 60));
        assert_eq!(after(7_300, &[own, other, own]), (3, 100));
        // It checks nothing: a level the pack cannot pay leaves it none.
        assert_eq!(after(100, &[own]), (2, 0));
    }

    #[test]
    fn r17_10_a_pack_can_level_while_its_xp_is_at_least_its_threshold() {
        let strikers = |xp, level| PlacedPack {
            xp,
            level,
            ..placed_pack(UnitKind::Striker, 0, 1, point(400, 480), 1)
        };
        assert!(!can_level(&strikers(1_439, 1)));
        assert!(can_level(&strikers(1_440, 1)));
        assert!(!can_level(&strikers(5_759, 2)));
        assert!(can_level(&strikers(5_760, 2)));
    }

    #[test]
    fn ac90_a_level_without_the_xp_is_rejected_with_the_entrys_index() {
        let state = round_two(1_439, 1_000);
        assert_eq!(
            validate_plan(&state, Slot(0), &levels(&[STRIKERS])),
            rejected(LevelFault::NotEnoughXp, 0)
        );
        // The Chaff pack has none at all.
        assert_eq!(
            validate_plan(&state, Slot(0), &levels(&[CHAFF])),
            rejected(LevelFault::NotEnoughXp, 0)
        );
        let mut unchanged = state.clone();
        assert_eq!(
            apply_plan(&mut unchanged, Slot(0), &levels(&[STRIKERS])),
            rejected(LevelFault::NotEnoughXp, 0)
        );
        assert_eq!(unchanged, state);
    }

    #[test]
    fn ac90_a_level_for_a_pack_of_this_round_is_rejected() {
        let state = round_two(1_440, 1_000);
        // A Sniper bought in this plan, with experience or not, is not a
        // pack of an earlier round.
        let this_round = RoundPlan {
            packs: vec![planned_pack(UnitKind::Sniper, 0, 22, point(300, 300))],
            techs: Vec::new(),
            levels: vec![UnitId(22)],
            ..RoundPlan::default()
        };
        assert_eq!(
            validate_plan(&state, Slot(0), &this_round),
            rejected(LevelFault::NoSuchPack, 0)
        );
        // An ID inside a pack is not the pack's name; nor is another
        // player's pack, nor an ID of no pack.
        let mut state = state;
        state.players[1].packs = vec![PlacedPack {
            xp: 9_999,
            ..placed_pack(UnitKind::Sniper, 1, 1, point(700, 480), 1)
        }];
        for named in [2, 0x0100_0001, 0, u32::MAX] {
            assert_eq!(
                validate_plan(&state, Slot(0), &levels(&[STRIKERS, named])),
                rejected(LevelFault::NoSuchPack, 1),
                "{named:#x}"
            );
        }
    }

    #[test]
    fn example_24_buying_the_level_takes_the_threshold_and_the_packs_cost() {
        // The pack held 1,200 and its Striker earned 360 in the battle.
        let mut state = round_two(1_200, 500);
        let mut fighters: Vec<Unit> = (1..=3)
            .map(|counter| Unit {
                pack_id: PackId(STRIKERS),
                ..unit(0, 0, counter, UnitKind::Striker, true)
            })
            .collect();
        fighters[1].xp_earned = 360;
        record_statistics(&mut state, &battle(900, &[0, 1], fighters));
        assert_eq!(state.players[0].packs[0].xp, 1_560);
        assert!(can_level(&state.players[0].packs[0]));

        // The level costs the pack's cost, 200 gold.
        assert_eq!(
            apply_plan(&mut state, Slot(0), &levels(&[STRIKERS])),
            Ok(300)
        );
        let strikers = state.players[0].packs[0];
        assert_eq!((strikers.level, strikers.xp), (2, 120));
        assert_eq!(state.players[0].gold, 300);
        // Its next threshold is 1,440 x 2 x 2, and each of its Strikers now
        // gives 720 x 2 / 3.
        assert_eq!(level_threshold(strikers.kind, strikers.level), 5_760);
        assert!(!can_level(&strikers));
        assert_eq!(kill_experience(UnitKind::Striker, 2), 480);
        // The level's 200 gold joined what was paid for the pack (R20.9).
        assert_eq!(strikers.paid, 400);
        // Nothing else of the pack or the player changed.
        assert_eq!(
            PlacedPack {
                level: 1,
                xp: 0,
                paid: 200,
                ..strikers
            },
            placed_pack(UnitKind::Striker, 0, STRIKERS, point(400, 480), 1)
        );
        assert_eq!(state.players[0].packs.len(), 2);
        assert_eq!(state.players[0].next_unit_counter, 22);
    }

    #[test]
    fn r17_10_a_pack_named_twice_must_be_able_to_level_twice() {
        // Level 1 to 2 takes 1,440 and level 2 to 3 takes 5,760: 7,200.
        let state = round_two(7_199, 1_000);
        assert_eq!(
            validate_plan(&state, Slot(0), &levels(&[STRIKERS, STRIKERS])),
            rejected(LevelFault::NotEnoughXp, 1)
        );
        let mut state = round_two(7_250, 1_000);
        // Each level costs the pack's cost again: 200 + 200.
        assert_eq!(
            apply_plan(&mut state, Slot(0), &levels(&[STRIKERS, STRIKERS])),
            Ok(600)
        );
        let strikers = state.players[0].packs[0];
        assert_eq!((strikers.level, strikers.xp), (3, 50));
    }

    #[test]
    fn r17_10_two_packs_level_in_one_plan_each_at_its_own_cost() {
        let mut state = round_two(1_440, 300);
        state.players[0].packs[1].xp = 720;
        // Strikers 200 and Chaff 100.
        assert_eq!(
            apply_plan(&mut state, Slot(0), &levels(&[CHAFF, STRIKERS])),
            Ok(0)
        );
        let packs = &state.players[0].packs;
        assert_eq!((packs[0].level, packs[0].xp), (2, 0));
        assert_eq!((packs[1].level, packs[1].xp), (2, 0));
    }

    #[test]
    fn r8_22_step_5_adds_the_levels_cost_to_the_packs_and_the_techs() {
        // A Sniper (100), Range for Strikers (200) and a Strikers level
        // (200): 500.
        let bought = RoundPlan {
            packs: vec![planned_pack(UnitKind::Sniper, 0, 22, point(300, 300))],
            techs: vec![planned_tech(UnitKind::Striker, Tech::RangeBoost)],
            levels: vec![UnitId(STRIKERS)],
            ..RoundPlan::default()
        };
        assert_eq!(
            validate_plan(&round_two(1_440, 499), Slot(0), &bought),
            Err(PlanError {
                fault: PlanFault::Gold,
                index: None
            })
        );
        assert_eq!(
            validate_plan(&round_two(1_440, 500), Slot(0), &bought),
            Ok(0)
        );
        // A level alone fails only without the gold.
        assert_eq!(
            validate_plan(&round_two(1_440, 199), Slot(0), &levels(&[STRIKERS])),
            Err(PlanError {
                fault: PlanFault::Gold,
                index: None
            })
        );
    }

    #[test]
    fn r8_22_the_levels_are_checked_after_the_techs_and_before_the_gold() {
        let state = round_two(0, 0);
        let bad_tech_and_level = RoundPlan {
            packs: Vec::new(),
            techs: vec![planned_tech(UnitKind::Striker, Tech::Scavenge)],
            levels: vec![UnitId(STRIKERS)],
            ..RoundPlan::default()
        };
        assert_eq!(
            validate_plan(&state, Slot(0), &bad_tech_and_level),
            Err(PlanError {
                fault: PlanFault::Tech(TechFault::NotForKind),
                index: Some(0)
            })
        );
        // Without the gold for the tech, the level's fault still comes
        // first.
        let dear_tech_and_bad_level = RoundPlan {
            packs: Vec::new(),
            techs: vec![planned_tech(UnitKind::Striker, Tech::RangeBoost)],
            levels: vec![UnitId(STRIKERS)],
            ..RoundPlan::default()
        };
        assert_eq!(
            validate_plan(&state, Slot(0), &dear_tech_and_bad_level),
            rejected(LevelFault::NotEnoughXp, 0)
        );
    }

    #[test]
    fn r17_10_a_level_does_not_count_towards_the_packs_per_round() {
        let mut state = round_two(7_200, 2_000);
        let full = RoundPlan {
            packs: vec![
                planned_pack(UnitKind::Sniper, 0, 22, point(300, 300)),
                planned_pack(UnitKind::Sniper, 0, 23, point(340, 300)),
                planned_pack(UnitKind::Sniper, 0, 24, point(380, 300)),
            ],
            techs: Vec::new(),
            levels: vec![UnitId(STRIKERS), UnitId(STRIKERS)],
            ..RoundPlan::default()
        };
        assert_eq!(apply_plan(&mut state, Slot(0), &full), Ok(1_300));
        assert_eq!(state.players[0].packs.len(), 5);
        assert_eq!(state.players[0].packs[0].level, 3);
    }

    #[test]
    fn r17_10_a_level_takes_effect_in_the_battle_of_its_round() {
        let mut state = round_two(1_440, 200);
        assert_eq!(apply_plan(&mut state, Slot(0), &levels(&[STRIKERS])), Ok(0));
        let battle = create_battle(&state, 7);
        for counter in 1..=3 {
            let striker = battle.unit(UnitId(counter)).unwrap();
            assert_eq!(striker.level, 2);
            assert_eq!(striker.hp, Fx::from_int(1_200));
            assert_eq!(battle.stats_of(striker).damage, Fx::from_int(420));
        }
        assert_eq!(battle.unit(UnitId(CHAFF)).unwrap().level, 1);
    }

    #[test]
    fn r17_9_each_units_experience_goes_into_its_pack() {
        const THEIR_SNIPER: u32 = 0x0100_0001;
        let mut state = round_two(100, 0);
        state.players[1].packs = vec![placed_pack(UnitKind::Sniper, 1, 1, point(700, 480), 1)];
        let earned = |owner: u8, counter: u32, pack: u32, kind, alive, xp_earned| Unit {
            pack_id: PackId(pack),
            xp_earned,
            ..unit(owner, owner, counter, kind, alive)
        };
        let fighters = vec![
            earned(0, 1, STRIKERS, UnitKind::Striker, true, 240),
            // A dead unit's experience counts too.
            earned(0, 2, STRIKERS, UnitKind::Striker, false, 90),
            earned(0, 3, STRIKERS, UnitKind::Striker, true, 0),
            earned(0, 4, CHAFF, UnitKind::Chaff, true, 20),
            // A spawned Chaff's goes to the pack it counts towards.
            earned(0, 0x0080_0000, CHAFF, UnitKind::Chaff, true, 60),
            earned(1, 1, THEIR_SNIPER, UnitKind::Sniper, false, 480),
            // A unit of no placed pack adds nothing.
            earned(1, 9, 0x0100_0009, UnitKind::Sniper, false, 77),
        ];
        record_statistics(&mut state, &battle(500, &[0, 1], fighters));
        let xp = |slot: usize| -> Vec<u32> {
            state.players[slot]
                .packs
                .iter()
                .map(|placed| placed.xp)
                .collect()
        };
        assert_eq!(xp(0), vec![430, 80]);
        assert_eq!(xp(1), vec![480]);
        // The levels do not move by themselves.
        assert!(
            state
                .players
                .iter()
                .all(|player| { player.packs.iter().all(|placed| placed.level == 1) })
        );
    }

    #[test]
    fn ac90_a_levelled_packs_survivors_take_the_same_life_points_as_at_level_1() {
        // R17.11: two Strikers and five Chaff alive are 2 x 66 + 5 x 5 =
        // 157 at any level (example 15).
        let survivors = |level: u8| {
            let mut fighters: Vec<Unit> = (1..=2)
                .map(|counter| unit(0, 0, counter, UnitKind::Striker, true))
                .collect();
            fighters.extend((4..=8).map(|counter| unit(0, 0, counter, UnitKind::Chaff, true)));
            fighters.push(unit(1, 1, 1, UnitKind::Sniper, false));
            for fighter in &mut fighters {
                fighter.level = level;
            }
            battle(900, &[0, 1], fighters)
        };
        let at_level_1 = round_result(&survivors(1));
        assert_eq!(at_level_1.lp_losses[1].loss, 157);
        assert_eq!(round_result(&survivors(2)), at_level_1);
        assert_eq!(round_result(&survivors(7)), at_level_1);
    }

    #[test]
    fn r17_11_the_army_value_counts_placed_packs_whatever_their_level() {
        let mut state = round_two(1_440, 200);
        assert_eq!(army_value(&state.players[0]), 300);
        assert_eq!(apply_plan(&mut state, Slot(0), &levels(&[STRIKERS])), Ok(0));
        assert_eq!(army_value(&state.players[0]), 300);
        assert_eq!(pack(UnitKind::Striker).cost, 200);
    }
}
