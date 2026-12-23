//! The offer of a round: the pool, the draw and a template's kind (SPECS.md
//! rules R20.2 to R20.5, with Wild Drop's kind of R20.15).
//!
//! Everything here follows from the match state and from seeds every
//! client works out alike, so "every client works the offer out itself:
//! nothing of it is sent". The seeds are hashes (R20.4, R20.15), which
//! `protocol` makes: this crate has no hash.

use super::{Offer, OfferedCard, can_take};
use crate::data::{
    Card, CardRow, FIRST_OFFER_ROUND, LayoutId, OFFER_SIZE, UnitKind, card_row, cards, pack,
};
use crate::num::{Rng, Slot};
use crate::rules::{MatchState, PlayerState, is_banned};

/// R20.1, R20.2: whether the round the match is in has an offer: the
/// setting is on and the round is 2 or later. "There is no offer in round
/// 1."
pub fn has_offer(state: &MatchState) -> bool {
    state.rules.cards && state.round >= FIRST_OFFER_ROUND
}

/// R20.4: works the offer of the round out and keeps it in the match state,
/// "once, when the build phase starts": call it straight after
/// [`begin_round`](crate::rules::begin_round). In a round with no offer
/// the state holds none.
///
/// `seed` is the offer's seed (R20.4) and `wild_seed` gives the seed of
/// Wild Drop's kind for a player (R20.15: the same hash "with the player's
/// slot as one more byte at the end"); it is asked only when the offer
/// holds Wild Drop.
pub fn deal_offer(state: &mut MatchState, seed: u64, wild_seed: impl Fn(Slot) -> u64) {
    state.offer = has_offer(state).then(|| draw_offer(state, seed, wild_seed));
}

/// R20.4: the offer drawn from the pool of the round the match is in, with
/// a generator seeded with `seed`: "Four times, one card is picked at
/// random ... from the pool in the order of section 12.17, and leaves the
/// pool; a pool of fewer than four cards is offered whole", drawn until it
/// is empty. A template's kind is "drawn with it: straight after the card
/// is picked" (R20.5).
///
/// It does not ask whether the round has an offer ([`has_offer`]).
pub fn draw_offer(state: &MatchState, seed: u64, wild_seed: impl Fn(Slot) -> u64) -> Offer {
    draw_from(state, pool(state), seed, wild_seed)
}

/// [`draw_offer`] from `pool`, cards in the order of section 12.17, in
/// place of the pool of the round: the draw itself, whatever the pool
/// holds.
pub(super) fn draw_from(
    state: &MatchState,
    mut pool: Vec<Card>,
    seed: u64,
    wild_seed: impl Fn(Slot) -> u64,
) -> Offer {
    let mut rng = Rng::from_seed(seed);
    let mut drawn = Vec::new();
    while drawn.len() < OFFER_SIZE && !pool.is_empty() {
        let card = pool.remove(pick(&mut rng, pool.len()));
        let kind = if card_row(card).is_template() {
            let open = open_kinds(state, card);
            open.get(pick(&mut rng, open.len())).copied()
        } else {
            None
        };
        drawn.push(OfferedCard { card, kind });
    }
    let wild_kinds = if drawn.iter().any(|offered| offered.card == Card::WildDrop) {
        wild_kinds(state, wild_seed)
    } else {
        Vec::new()
    };
    Offer {
        cards: drawn,
        wild_kinds,
    }
}

/// R8.31's "pick one of n at random": the next value % n; 0, without a
/// draw, when n is 0.
fn pick(rng: &mut Rng, n: usize) -> usize {
    let Ok(n) = u64::try_from(n) else {
        return 0;
    };
    if n == 0 {
        return 0;
    }
    usize::try_from(rng.next_u64() % n).unwrap_or(0)
}

/// R20.3: the pool of the round the match is in, in the order of section
/// 12.17: "every card whose first round is n or less", but for the cards
/// the rule leaves out.
pub fn pool(state: &MatchState) -> Vec<Card> {
    cards()
        .iter()
        .filter(|row| in_pool(state, row))
        .map(|row| row.card)
        .collect()
}

/// R20.3 for one card.
fn in_pool(state: &MatchState, row: &CardRow) -> bool {
    if row.first_round > state.round {
        return false;
    }
    // "a card that names one kind ... is left out when that kind is
    // banned".
    if row.names.is_some_and(|kind| is_banned(state, kind)) {
        return false;
    }
    // "a card that needs a kind of one tier ... is left out when every
    // kind of that tier is banned".
    if row.needs_tier.is_some_and(|tier| {
        UnitKind::ALL
            .into_iter()
            .filter(|&kind| pack(kind).tier == tier)
            .all(|kind| is_banned(state, kind))
    }) {
        return false;
    }
    // "Consolation Fund is left out in a free-for-all, where it gives
    // nothing".
    if row.card == Card::ConsolationFund && state.layout == LayoutId::Ffa4 {
        return false;
    }
    if row.is_template() {
        // "a template card ... is left out when no kind is open to it".
        return !open_kinds(state, row.card).is_empty();
    }
    // "a card is left out when some player who is not out could not take
    // it, gold aside".
    let offered = OfferedCard {
        card: row.card,
        kind: None,
    };
    everyone_could_take(state, &offered)
}

/// R20.3: whether every player who is not out could take `offered`, gold
/// aside.
fn everyone_could_take(state: &MatchState, offered: &OfferedCard) -> bool {
    in_the_match(state).all(|player| can_take(state, player, offered))
}

/// The players who are not out.
fn in_the_match(state: &MatchState) -> impl Iterator<Item = &PlayerState> {
    state.players.iter().filter(|player| !player.out)
}

/// R20.5: the kinds open to the template `card`, in the order of section
/// 12.1: "A kind is open to a template when it is not banned, the template
/// applies to it (its row of section 12.17), at least one player who is not
/// out has placed a pack of it, and every player who is not out could take
/// the card with it". Empty for a card that is no template.
pub fn open_kinds(state: &MatchState, card: Card) -> Vec<UnitKind> {
    let Some(open_to) = card_row(card).open_to else {
        return Vec::new();
    };
    UnitKind::ALL
        .into_iter()
        .filter(|&kind| {
            !is_banned(state, kind)
                && open_to.holds(kind)
                && in_the_match(state)
                    .any(|player| player.packs.iter().any(|placed| placed.kind == kind))
                && everyone_could_take(
                    state,
                    &OfferedCard {
                        card,
                        kind: Some(kind),
                    },
                )
        })
        .collect()
}

/// R20.15: Wild Drop's kind "for each player apart: one of the tier 2
/// kinds that are not banned, in the order of section 12.1, picked at
/// random" with the player's own generator. For every player who is not
/// out, in slot order.
fn wild_kinds(state: &MatchState, wild_seed: impl Fn(Slot) -> u64) -> Vec<(Slot, UnitKind)> {
    let tier_2: Vec<UnitKind> = UnitKind::ALL
        .into_iter()
        .filter(|&kind| pack(kind).tier == 2 && !is_banned(state, kind))
        .collect();
    let mut kinds: Vec<(Slot, UnitKind)> = in_the_match(state)
        .filter_map(|player| {
            let mut rng = Rng::from_seed(wild_seed(player.slot));
            let kind = tier_2.get(pick(&mut rng, tier_2.len())).copied()?;
            Some((player.slot, kind))
        })
        .collect();
    kinds.sort_by_key(|(slot, _)| *slot);
    kinds
}
