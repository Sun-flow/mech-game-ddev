//! Tech and veterancy cards (SPECS.md section 20.6, rule R20.18): what the
//! cards of this category need, accept and do when taken. Drill, Battlefield
//! Promotion and War College act on packs placed in earlier rounds; Prototype
//! and Mastery add techs, and Cross-Training opens one. Field Research and
//! Standardized Manufacturing change what a tech costs (`prices.rs`).

use super::drops::is_free_tech;
use super::prices::share_of;
use super::{CardChoice, HeldCard, OfferedCard};
use crate::data::card_economy::{
    CROSS_TRAINING_TECHS, DRILL_SHARE, PROMOTION_HIGHEST_TIER, WAR_COLLEGE_XP,
};
use crate::data::{Card, Tech, UnitKind, pack};
use crate::num::UnitId;
use crate::rules::{MatchState, OwnedTech, PlacedPack, PlayerState, is_banned, level_threshold};

/// R20.3: whether `player` could take `offered`, a card of this
/// category, gold aside, by the last reading of R20.18: "Drill with a pack
/// of an earlier round; Battlefield Promotion with one of tier 1 or 2; ...
/// Prototype and Cross-Training with a kind and a tech the card accepts;
/// Mastery with a tech that has levels, owned below level 3".
pub(super) fn can_take(state: &MatchState, player: &PlayerState, offered: &OfferedCard) -> bool {
    match offered.card {
        Card::Drill => !player.packs.is_empty(),
        Card::BattlefieldPromotion => player.packs.iter().any(can_be_promoted),
        Card::Prototype | Card::CrossTraining | Card::Mastery => {
            UnitKind::ALL.into_iter().any(|kind| {
                Tech::ALL
                    .into_iter()
                    .any(|tech| accepts_tech(state, player, offered.card, kind, tech))
            })
        }
        _ => true,
    }
}

/// R20.10 step 0a: whether `choice`, already found to hold what the
/// card's row asks for, is one `offered` accepts from `player` (R20.18).
pub(super) fn accepts(
    state: &MatchState,
    player: &PlayerState,
    offered: &OfferedCard,
    choice: &CardChoice,
) -> bool {
    match (choice.pack, choice.kind, choice.tech) {
        (Some(chosen), ..) => {
            offered.card != Card::BattlefieldPromotion
                || player.placed_pack(chosen).is_some_and(can_be_promoted)
        }
        (None, Some(kind), Some(tech)) => accepts_tech(state, player, offered.card, kind, tech),
        _ => true,
    }
}

/// Section 12.17, Battlefield Promotion: "One tier 1 or tier 2 pack gains a
/// level".
fn can_be_promoted(placed: &PlacedPack) -> bool {
    pack(placed.kind).tier <= PROMOTION_HIGHEST_TIER
}

/// R20.18: whether `card`, one of the three that ask for a kind and a tech,
/// accepts `tech` for `kind` from `player`. "Prototype and Cross-Training
/// take no banned kind".
fn accepts_tech(
    state: &MatchState,
    player: &PlayerState,
    card: Card,
    kind: UnitKind,
    tech: Tech,
) -> bool {
    match card {
        // "one tech that section 12.3 lists for the chosen kind and the
        // player does not own ... whose price for the player (R20.16, an
        // unused Field Research not counted and not used up) is 400 or
        // less".
        Card::Prototype => !is_banned(state, kind) && is_free_tech(player, kind, tech),
        Card::CrossTraining => !is_banned(state, kind) && can_be_cross_trained(kind, tech),
        // "one tech the player owns for the chosen kind, one that has
        // levels and is below level 3".
        Card::Mastery => {
            let level = player.tech_level_of(kind, tech);
            level > 0 && level < usize::from(tech.levels())
        }
        _ => true,
    }
}

/// R20.18: whether Cross-Training opens `tech` to `kind`: "section 12.3 does
/// not list the kind for it", and it is "one of Range (ranged kinds only),
/// Armour, Hardened Frame, Overdrive and High-Caliber"; the last "cannot be
/// chosen for the Seeder" (P66.4). The sandbox asks it too, where a card is
/// added to a side without an offer (R23.5).
pub fn can_be_cross_trained(kind: UnitKind, tech: Tech) -> bool {
    CROSS_TRAINING_TECHS.contains(&tech)
        && !tech.applies_to(kind)
        && match tech {
            Tech::RangeBoost => !kind.is_melee(),
            Tech::HighCaliber => kind != UnitKind::Seeder,
            _ => true,
        }
}

/// R8.22 step 4: whether `tech` applies to `kind` for `player`: section 12.3
/// lists the kind for it, or the player "holds Cross-Training with [it] for
/// that kind" (R20.18).
pub fn tech_applies_for(player: &PlayerState, kind: UnitKind, tech: Tech) -> bool {
    tech_applies_with(&player.cards, kind, tech)
}

/// [`tech_applies_for`] a player who holds `cards`.
pub(in crate::rules) fn tech_applies_with(cards: &[HeldCard], kind: UnitKind, tech: Tech) -> bool {
    tech.applies_to(kind)
        || cards.iter().any(|held| {
            held.card == Card::CrossTraining && held.kind == Some(kind) && held.tech == Some(tech)
        })
}

/// R20.10 step 0a: what `held`, a card of this category that `player`
/// has just taken, does at once; the steps of R8.22 that follow read the
/// player it leaves. The player's placed packs are all of earlier rounds:
/// this round's are in the plan, not in the match state yet.
pub(super) fn when_taken(
    _state: &MatchState,
    player: &mut PlayerState,
    held: &HeldCard,
    choice: &CardChoice,
) {
    match held.card {
        // "Drill adds half of the chosen pack's next threshold (R17.10),
        // rounded down, to its `xp`".
        Card::Drill => change_chosen(player, choice.pack, |placed| {
            let threshold = level_threshold(placed.kind, placed.level);
            let gained = share_of(u32::try_from(threshold).unwrap_or(u32::MAX), DRILL_SHARE);
            placed.xp = placed.xp.saturating_add(gained);
        }),
        // "adds 1 to a pack's `level` without taking experience from it".
        Card::BattlefieldPromotion => change_chosen(player, choice.pack, |placed| {
            placed.level = placed.level.saturating_add(1);
        }),
        // "War College adds 360 to every pack the player owns".
        Card::WarCollege => {
            for placed in &mut player.packs {
                placed.xp = placed.xp.saturating_add(WAR_COLLEGE_XP);
            }
        }
        // "adds one tech ... at its first level ... without payment; it
        // counts as owned".
        Card::Prototype => {
            if let (Some(kind), Some(tech)) = (held.kind, held.tech) {
                player.techs.push(OwnedTech { kind, tech });
            }
        }
        // "to level 3: the levels it adds are applied at the end of the
        // kind's purchase order and count as owned for later costs".
        Card::Mastery => {
            if let (Some(kind), Some(tech)) = (held.kind, held.tech) {
                let owned = player.tech_level_of(kind, tech);
                for _ in owned..usize::from(tech.levels()) {
                    player.techs.push(OwnedTech { kind, tech });
                }
            }
        }
        _ => {}
    }
}

/// Makes `change` to the pack of `player` a card chose.
fn change_chosen(
    player: &mut PlayerState,
    chosen: Option<UnitId>,
    change: impl FnOnce(&mut PlacedPack),
) {
    let index = chosen.and_then(|chosen| player.pack_index(chosen));
    if let Some(placed) = index.and_then(|index| player.packs.get_mut(index)) {
        change(placed);
    }
}
