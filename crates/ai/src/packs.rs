//! Buying packs (SPECS.md rule R8.33).

use protocol::message::AiBuilder;
use sim::data::{category, pack, rule_constants};
use sim::rules::{MatchState, PlannedPack, PlayerState, is_banned};
use sim::{UnitId, UnitKind};

use crate::army::LastRound;
use crate::counter::{PerCategory, category_index, chosen_category, counter_pick, target_shares};
use crate::draws::Draws;
use crate::placement::find_position;

/// R8.33: the packs the AI buys with `gold_after_techs` (B), chosen by
/// `builder` and placed by R8.34, in purchase order. While it has bought
/// fewer than 3: the builder chooses among the packs that are not banned
/// and cost no more than the remaining gold; buying stops when there is
/// none, or when the chosen pack has no position. Each pack takes the next
/// free unit counter (R8.22 step 2, R8.25).
pub(crate) fn buy_packs(
    state: &MatchState,
    player: &PlayerState,
    builder: AiBuilder,
    last_round: &LastRound,
    gold_after_techs: u32,
    draws: &mut Draws,
) -> Vec<PlannedPack> {
    let most_packs = usize::try_from(rule_constants().packs_per_round).unwrap_or(usize::MAX);
    let shares = target_shares(last_round);
    let mut remaining_gold = gold_after_techs;
    let mut spent_by_category: PerCategory = [0; 4];
    let mut next_counter = player.next_unit_counter;
    let mut bought: Vec<PlannedPack> = Vec::new();
    while bought.len() < most_packs {
        let affordable = affordable_kinds(state, remaining_gold);
        let chosen = match builder {
            AiBuilder::Random => draws.pick(&affordable),
            AiBuilder::CounterPicking => {
                let category = chosen_category(&shares, gold_after_techs, &spent_by_category);
                counter_pick(&affordable, category, draws)
            }
        };
        let Some(kind) = chosen else {
            break;
        };
        let Some(centre) = find_position(state, player.slot, &bought, kind, draws) else {
            break;
        };
        let row = pack(kind);
        bought.push(PlannedPack {
            kind: kind as u8,
            centre,
            rotated: false,
            first_unit_id: UnitId::from_parts(player.slot, next_counter),
        });
        next_counter = next_counter.saturating_add(row.size);
        remaining_gold = remaining_gold.saturating_sub(row.cost);
        spent_by_category[category_index(category(kind))] += i64::from(row.cost);
    }
    bought
}

/// R8.33: the packs that are not banned and cost no more than
/// `remaining_gold`, by kind in the order of section 12.1.
fn affordable_kinds(state: &MatchState, remaining_gold: u32) -> Vec<UnitKind> {
    UnitKind::ALL
        .into_iter()
        .filter(|&kind| !is_banned(state, kind) && pack(kind).cost <= remaining_gold)
        .collect()
}
