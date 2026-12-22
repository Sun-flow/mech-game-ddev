//! Economy cards (SPECS.md rule R20.11 and section 20.6): what the cards of
//! this category need, accept and do when taken, and the gold they give at
//! the start of a round and after a battle. The prices they change (R20.16)
//! are in `prices.rs`, and Bulk Order's free copies (R20.17) in `drops.rs`.

use super::prices::share_of;
use super::{CardChoice, HeldCard, OfferedCard};
use crate::data::card_economy::{
    CONSOLATION_GOLD, INTEREST_MOST, INTEREST_SHARE, INVESTMENT_GOLD, INVESTMENT_ROUNDS,
    SALVAGE_MOST, SALVAGE_SHARE, SUPPLY_LINE_GOLD, WAR_CHEST_GOLD,
};
use crate::data::{Card, LayoutId};
use crate::num::Slot;
use crate::rules::{MatchState, PlayerState, RoundOutcome, RoundResult};
use crate::state::BattleState;

/// R20.11: the gold `player`'s cards give at the start of round `round`,
/// "for each held card in the order taken", which every card of the player
/// was taken before. `kept` is what Interest reads: "the gold the player
/// held when the round before ended, after-battle gold included and before
/// this round's grants".
pub(in crate::rules) fn round_start_gold(player: &PlayerState, round: u32, kept: u32) -> u32 {
    player
        .cards
        .iter()
        .map(|held| match held.card {
            Card::SupplyLine => SUPPLY_LINE_GOLD,
            Card::WarChest => WAR_CHEST_GOLD,
            Card::Investment if held.round.saturating_add(INVESTMENT_ROUNDS) == round => {
                INVESTMENT_GOLD
            }
            Card::Interest => share_of(kept, INTEREST_SHARE).min(INTEREST_MOST),
            _ => 0,
        })
        .fold(0, u32::saturating_add)
}

/// R20.11, for a round that counts (R7.12): the gold the cards of the
/// players of `battle` give after it: Salvage Rights by the `salvage` of
/// their owner in it, and Consolation Fund when `result`, the battle's
/// round result (R8.16), is a win of another team, never "a draw, a timeout
/// and a free-for-all".
///
/// Call it once for each board of the round, after the results of every
/// board are applied: "Life points are changed first, for every board of the
/// round, and then this gold is given; a player who is out receives none of
/// it". `copy` is the player who fights on this board as a copy (R16.5) and
/// whose gold comes "from their own board".
pub fn grant_card_gold(
    state: &mut MatchState,
    battle: &BattleState,
    result: &RoundResult,
    copy: Option<Slot>,
) {
    let consoles = state.layout != LayoutId::Ffa4 && result.outcome == RoundOutcome::Win;
    for fought in &battle.players {
        if copy == Some(fought.slot) {
            continue;
        }
        let Some(player) = state.player_mut(fought.slot).filter(|player| !player.out) else {
            continue;
        };
        let lost = consoles && result.winner_team != Some(player.team);
        let mut gold = 0u32;
        if player.holds(Card::SalvageRights) {
            let share = share_of(fought.salvage, SALVAGE_SHARE).min(SALVAGE_MOST);
            gold = gold.saturating_add(share);
        }
        if lost && player.holds(Card::ConsolationFund) {
            gold = gold.saturating_add(CONSOLATION_GOLD);
        }
        player.gold = player.gold.saturating_add(gold);
    }
}

/// R20.3: whether `player` could take `offered`, a card of this
/// category, gold aside. No card of the category needs anything.
pub(super) fn can_take(_state: &MatchState, _player: &PlayerState, _offered: &OfferedCard) -> bool {
    true
}

/// R20.10 step 0a: whether `choice`, already found to hold what the
/// card's row asks for, is one `offered` accepts from `player`. No card of
/// the category asks for anything.
pub(super) fn accepts(
    _state: &MatchState,
    _player: &PlayerState,
    _offered: &OfferedCard,
    _choice: &CardChoice,
) -> bool {
    true
}

/// R20.10 step 0a: what `held`, a card of this category that `player`
/// has just taken, does at once. No card of the category acts when taken:
/// the prices and the free copies of the same plan read that it is held.
pub(super) fn when_taken(
    _state: &MatchState,
    _player: &mut PlayerState,
    _held: &HeldCard,
    _choice: &CardChoice,
) {
}
