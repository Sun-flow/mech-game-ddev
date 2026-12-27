//! Situations: the state of a match at the start of a round's build phase,
//! written down instead of played to (SPECS.md section 13.11, A265).
//!
//! A [`Situation`] holds everything one round hands to the next. What the
//! match itself fixes (the layout, the walls in use, the host's settings) is
//! not in it: [`Situation::start`] takes those and gives the match state.
//!
//! [`Situation::new`] fills every field with its default, so a test sets
//! only what it is about:
//!
//! ```
//! use sim::rules::situation::Situation;
//! use sim::{Fx, LayoutId, MatchRules, Slot, UnitKind, Vec2, WallLayoutId};
//!
//! let rules = MatchRules::standard();
//! let mut situation = Situation::new(LayoutId::Duel, &rules, 3);
//! let centre = Vec2 { x: Fx::from_int(600), y: Fx::from_int(200) };
//! if let Some(player) = situation.player_mut(Slot(0)) {
//!     player.gold = 1_000_000;
//!     player.place(UnitKind::Shield, 2, centre);
//! }
//! let state = situation.start(LayoutId::Duel, WallLayoutId::NONE, rules);
//! assert!(state.is_ok_and(|state| state.round == 3));
//! ```
//!
//! A situation is not a plan and is not checked as one: gold, prices, tiers,
//! deploy zones and bans do not apply to it. It is refused only when no
//! battle could hold it ([`SituationFault`]).

use std::fmt;

use super::cards::veterancy::tech_applies_with;
use super::match_state::FIRST_UNIT_COUNTER;
use super::plan::{overlaps_wall, rect_inside};
use super::{
    GoldSpent, HeldCard, MatchRules, MatchState, Offer, OwnedTech, PlacedPack, PlayerState,
    drop_paid, new_match_with,
};
use crate::data::{
    Card, LayoutId, OFFER_SIZE, Tech, UnitKind, WallLayoutId, card_row, layout, pack,
};
use crate::num::{Rect, Slot, UnitId, Vec2};

/// R16.4: the most rounds of recent opponents a round robin looks back at.
const MOST_ROUNDS_FOUGHT: usize = 3;

/// The state of a match at the start of a round's build phase, the round's
/// gold granted.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Situation {
    /// The banned kinds, in any order.
    pub banned: Vec<UnitKind>,
    /// The round whose build phase starts, from 1.
    pub round: u32,
    /// The round's offer.
    pub offer: StartingOffer,
    /// The round seed of the round before, which a drawn offer reads
    /// (R20.4).
    pub seed_before: u64,
    /// In a round robin, the pairs of real players of the latest rounds
    /// fought, at most three, oldest first (R16.4).
    pub fought: Vec<Vec<(Slot, Slot)>>,
    /// In a round robin, who was unpaired in the round before (R16.4).
    pub unpaired: Option<Slot>,
    /// The players: one per seat of the layout, in slot order.
    pub players: Vec<SituationPlayer>,
}

/// The offer of a situation's round (R20.4).
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub enum StartingOffer {
    /// Worked out as in any match, from the match ID and
    /// [`Situation::seed_before`].
    #[default]
    Drawn,
    /// No offer.
    None,
    /// This offer.
    Given(Offer),
}

/// One player of a situation. Their team is their seat's.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SituationPlayer {
    /// The player's slot.
    pub slot: Slot,
    /// Life points.
    pub lp: i32,
    /// What the player has to spend in this build phase, the round's grant
    /// included.
    pub gold: u32,
    /// The player's points in a free-for-all (R16.3); 0 in every other mode.
    pub points: u32,
    /// The round the player went out in, or `None` for a player still in
    /// the match.
    pub out: Option<u32>,
    /// The packs placed, in purchase order.
    pub packs: Vec<PlacedPack>,
    /// The techs owned, in purchase order.
    pub techs: Vec<OwnedTech>,
    /// The cards held, in the order taken. What a card does at the moment
    /// it is taken is not done again: a situation holds what came of it.
    pub cards: Vec<HeldCard>,
    /// The next free unit counter (R6.19).
    pub next_unit_counter: u32,
    /// The packs counted for Bulk Order (R20.17).
    pub bulk_count: u32,
    /// The gold spent since the match began (R18.12), which is only shown.
    pub spent: GoldSpent,
    /// The gold skips and cards have given (R20.11), which is only shown.
    pub gold_from_cards: u32,
}

/// Why a situation is refused. Each names the field at fault, and the
/// player where one has it.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SituationFault {
    /// `round` is 0.
    Round,
    /// `offer` holds more than four cards, a card without the kind it needs
    /// or with one it is not open to, or a Wild Drop without a kind for a
    /// player still in the match.
    Offer,
    /// `fought` or `unpaired` names a player who does not exist, a player
    /// twice in a round, more than three rounds, or anything outside a round
    /// robin.
    Pairs,
    /// `players` are not those of the layout's seats, in slot order, or
    /// fewer than two teams of them are still in the match.
    Players,
    /// A player has points outside a free-for-all.
    Points(Slot),
    /// A pack has level 0, leaves the arena or stands in a wall.
    Pack(Slot),
    /// A pack's first unit belongs to another player, or its unit counters
    /// are 0, used up, given twice or not below `next_unit_counter`.
    UnitCounter(Slot),
    /// A tech its kind cannot have.
    Tech(Slot),
    /// A card held without the kind or tech it needs, with one it is not
    /// open to, or with one it does not take.
    Card(Slot),
}

impl fmt::Display for SituationFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (field, player) = match self {
            SituationFault::Round => ("round", None),
            SituationFault::Offer => ("offer", None),
            SituationFault::Pairs => ("fought or unpaired", None),
            SituationFault::Players => ("players", None),
            SituationFault::Points(slot) => ("points", Some(slot)),
            SituationFault::Pack(slot) => ("packs", Some(slot)),
            SituationFault::UnitCounter(slot) => ("unit counters", Some(slot)),
            SituationFault::Tech(slot) => ("techs", Some(slot)),
            SituationFault::Card(slot) => ("cards", Some(slot)),
        };
        write!(f, "the situation's {field}")?;
        match player {
            Some(slot) => write!(f, " of player {}", slot.0),
            None => Ok(()),
        }
    }
}

impl std::error::Error for SituationFault {}

impl Situation {
    /// The situation of a match on `layout` with the settings `rules` that
    /// has come to `round` with nothing bought, banned or lost: every player
    /// has the gold R8.20 has given by then, and the offer is drawn.
    pub fn new(layout_id: LayoutId, rules: &MatchRules, round: u32) -> Situation {
        // R8.20: "round n grants n times": 1 + 2 + ... + `round` times.
        let rounds = u64::from(round);
        let grants = rounds.saturating_mul(rounds.saturating_add(1)) / 2;
        let granted = grants.saturating_mul(u64::from(rules.gold_per_round));
        let granted = u32::try_from(granted).unwrap_or(u32::MAX);
        Situation {
            banned: Vec::new(),
            round,
            offer: StartingOffer::Drawn,
            seed_before: 0,
            fought: Vec::new(),
            unpaired: None,
            players: layout(layout_id)
                .seats
                .iter()
                .map(|seat| SituationPlayer {
                    slot: seat.slot,
                    lp: rules.starting_life_points,
                    gold: rules.starting_gold.saturating_add(granted),
                    points: 0,
                    out: None,
                    packs: Vec::new(),
                    techs: Vec::new(),
                    cards: Vec::new(),
                    next_unit_counter: FIRST_UNIT_COUNTER,
                    bulk_count: 0,
                    spent: GoldSpent::default(),
                    gold_from_cards: 0,
                })
                .collect(),
        }
    }

    /// The situation a match is in when `state` is its state at the start of
    /// a build phase. A player who is out is said to have gone out in the
    /// round before. What the match state does not hold (`seed_before`,
    /// `fought`, `unpaired`, points and when a player went out) is the
    /// caller's to fill in.
    ///
    /// The packs' statistics are left behind: they are only shown.
    pub fn of(state: &MatchState) -> Situation {
        // Every field is named, so that one added later is thought of here.
        let MatchState {
            layout: _,
            wall_layout: _,
            banned,
            round,
            players,
            pack_totals: _,
            rules: _,
            offer,
        } = state;
        Situation {
            banned: banned.clone(),
            round: *round,
            offer: offer
                .clone()
                .map_or(StartingOffer::None, StartingOffer::Given),
            seed_before: 0,
            fought: Vec::new(),
            unpaired: None,
            players: players
                .iter()
                .map(|player| SituationPlayer::of(player, *round))
                .collect(),
        }
    }

    /// The player in `slot`, for changing.
    pub fn player_mut(&mut self, slot: Slot) -> Option<&mut SituationPlayer> {
        self.players.iter_mut().find(|player| player.slot == slot)
    }

    /// The state of a match on `layout_id` with the walls `walls` and the
    /// settings `rules` that starts from this situation, in the build phase
    /// of its round; or why it is refused.
    ///
    /// With [`StartingOffer::Drawn`] the state has no offer yet: the caller
    /// deals it ([`deal_offer`](super::deal_offer)) from
    /// [`Situation::seed_before`], as in any round.
    pub fn start(
        &self,
        layout_id: LayoutId,
        walls: WallLayoutId,
        rules: MatchRules,
    ) -> Result<MatchState, SituationFault> {
        self.check(layout_id, walls)?;
        let mut state = new_match_with(layout_id, walls, rules);
        state.banned.clone_from(&self.banned);
        state.banned.sort_unstable_by_key(|&kind| kind as u8);
        state.banned.dedup();
        state.round = self.round;
        state.offer = match &self.offer {
            StartingOffer::Drawn | StartingOffer::None => None,
            StartingOffer::Given(offer) => Some(offer.clone()),
        };
        for (player, given) in state.players.iter_mut().zip(&self.players) {
            *player = PlayerState {
                slot: player.slot,
                team: player.team,
                lp: given.lp,
                gold: given.gold,
                out: given.out.is_some(),
                packs: given.packs.clone(),
                techs: given.techs.clone(),
                next_unit_counter: given.next_unit_counter,
                cards: given.cards.clone(),
                bulk_count: given.bulk_count,
                beacon: None,
                spent: given.spent,
                gold_from_cards: given.gold_from_cards,
            };
        }
        Ok(state)
    }

    /// Whether a battle could hold the situation.
    fn check(&self, layout_id: LayoutId, walls: WallLayoutId) -> Result<(), SituationFault> {
        let row = layout(layout_id);
        require(self.round > 0, SituationFault::Round)?;
        let seats = row.seats.iter().map(|seat| seat.slot);
        require(
            self.players.iter().map(|player| player.slot).eq(seats),
            SituationFault::Players,
        )?;
        let mut teams = row
            .seats
            .iter()
            .zip(&self.players)
            .filter(|(_, player)| player.out.is_none())
            .map(|(seat, _)| seat.team);
        let first = teams.next();
        require(
            first.is_some_and(|first| teams.any(|team| team != first)),
            SituationFault::Players,
        )?;
        require(self.pairs_exist(layout_id), SituationFault::Pairs)?;
        require(self.offer_is_whole(), SituationFault::Offer)?;
        let arena = Rect {
            min: Vec2::ZERO,
            max: Vec2 {
                x: row.arena_width,
                y: row.arena_height,
            },
        };
        self.players.iter().try_for_each(|player| {
            let slot = player.slot;
            require(
                player.points == 0 || layout_id == LayoutId::Ffa4,
                SituationFault::Points(slot),
            )?;
            require(
                player.packs.iter().all(|placed| {
                    let covered = placed.pack_box();
                    placed.level > 0
                        && rect_inside(&covered, &arena)
                        && !overlaps_wall(walls, &covered)
                }),
                SituationFault::Pack(slot),
            )?;
            require(
                player.counters_are_free(),
                SituationFault::UnitCounter(slot),
            )?;
            require(player.techs_apply(), SituationFault::Tech(slot))?;
            require(
                player.cards.iter().all(holds_what_it_needs),
                SituationFault::Card(slot),
            )
        })
    }

    /// R16.4: recent opponents only in a round robin, of at most three
    /// rounds, each player at most once in a round.
    fn pairs_exist(&self, layout_id: LayoutId) -> bool {
        let exists = |slot: Slot| self.players.iter().any(|player| player.slot == slot);
        let any = !self.fought.is_empty() || self.unpaired.is_some();
        (layout_id == LayoutId::Rr8 || !any)
            && self.fought.len() <= MOST_ROUNDS_FOUGHT
            && self.unpaired.is_none_or(exists)
            && self.fought.iter().all(|pairs| {
                let mut paired: Vec<Slot> = pairs.iter().flat_map(|&(a, b)| [a, b]).collect();
                let named = paired.len();
                paired.sort_unstable();
                paired.dedup();
                paired.len() == named && paired.into_iter().all(exists)
            })
    }

    /// R20.4, R20.5, R20.15: whether a given offer is one a round could
    /// have: at most four cards, each with a kind exactly when it is a
    /// template, and a Wild Drop's kind for everyone still in the match.
    fn offer_is_whole(&self) -> bool {
        let StartingOffer::Given(offer) = &self.offer else {
            return true;
        };
        let wild = offer.cards.iter().any(|card| card.card == Card::WildDrop);
        offer.cards.len() <= OFFER_SIZE
            && offer.cards.iter().all(|offered| {
                match (card_row(offered.card).open_to, offered.kind) {
                    (Some(open_to), Some(kind)) => open_to.holds(kind),
                    (None, None) => true,
                    _ => false,
                }
            })
            && (!wild
                || self
                    .players
                    .iter()
                    .filter(|player| player.out.is_none())
                    .all(|player| offer.wild_kind(player.slot).is_some()))
    }
}

/// `fault` unless `holds`.
fn require(holds: bool, fault: SituationFault) -> Result<(), SituationFault> {
    if holds { Ok(()) } else { Err(fault) }
}

/// R20.7: whether a held card has a kind and a tech exactly when its card
/// does, and a kind a template is open to.
fn holds_what_it_needs(held: &HeldCard) -> bool {
    let row = card_row(held.card);
    let takes_kind = row.asks.kind || row.is_template() || held.card == Card::WildDrop;
    held.kind.is_some() == takes_kind
        && held.tech.is_some() == row.asks.tech
        && match (row.open_to, held.kind) {
            (Some(open_to), Some(kind)) => open_to.holds(kind),
            _ => true,
        }
}

impl SituationPlayer {
    /// The player `state` holds in the build phase of `round`.
    fn of(state: &PlayerState, round: u32) -> SituationPlayer {
        // Every field is named, so that one added later is thought of here.
        let PlayerState {
            slot,
            team: _,
            lp,
            gold,
            out,
            packs,
            techs,
            next_unit_counter,
            cards,
            bulk_count,
            // R20.25: a build phase starts without one.
            beacon: _,
            spent,
            gold_from_cards,
        } = state;
        SituationPlayer {
            slot: *slot,
            lp: *lp,
            gold: *gold,
            points: 0,
            out: out.then_some(round.saturating_sub(1)),
            packs: packs.clone(),
            techs: techs.clone(),
            cards: cards.clone(),
            next_unit_counter: *next_unit_counter,
            bulk_count: *bulk_count,
            spent: *spent,
            gold_from_cards: *gold_from_cards,
        }
    }

    /// Places a pack of `kind` at `level` with its centre at `centre` and
    /// the next free unit counters: not rotated, without experience, as
    /// bought in round 1 for its cost of section 12.2 once per level.
    /// Returns its ID.
    pub fn place(&mut self, kind: UnitKind, level: u32, centre: Vec2) -> UnitId {
        let first = UnitId::from_parts(self.slot, self.next_unit_counter);
        self.next_unit_counter = self.next_unit_counter.saturating_add(pack(kind).size);
        self.packs.push(PlacedPack {
            level,
            paid: drop_paid(kind, level),
            ..PlacedPack::new(kind, centre, false, first, 1)
        });
        first
    }

    /// Adds `tech` for `kind` to the techs owned; once more for the next
    /// level.
    pub fn own(&mut self, kind: UnitKind, tech: Tech) {
        self.techs.push(OwnedTech { kind, tech });
    }

    /// Adds `card` to the cards held, as taken in round 1, with the kind and
    /// the tech it needs.
    pub fn hold(&mut self, card: Card, kind: Option<UnitKind>, tech: Option<Tech>) {
        self.cards.push(HeldCard {
            card,
            kind,
            tech,
            round: 1,
            used: false,
        });
    }

    /// R6.19: whether every pack's unit counters are the player's own, exist,
    /// are given once and lie below the next free one.
    fn counters_are_free(&self) -> bool {
        let mut taken: Vec<(u32, u32)> = self
            .packs
            .iter()
            .map(|placed| {
                let first = placed.first_unit_id.counter();
                (first, first.saturating_add(pack(placed.kind).size))
            })
            .collect();
        taken.sort_unstable();
        let mut free_from = FIRST_UNIT_COUNTER;
        let apart = taken.iter().all(|&(first, after)| {
            let free = first >= free_from;
            free_from = after;
            free
        });
        apart
            && self
                .packs
                .iter()
                .all(|placed| placed.first_unit_id.owner() == self.slot)
            && self.next_unit_counter >= free_from
            && self.next_unit_counter <= UnitId::MAX_PACK_COUNTER.saturating_add(1)
    }

    /// R8.1, R8.22 step 4: whether every tech owned is one its kind can
    /// have, Cross-Training counted (R20.18).
    fn techs_apply(&self) -> bool {
        self.techs
            .iter()
            .all(|owned| tech_applies_with(&self.cards, owned.kind, owned.tech))
    }
}

#[cfg(test)]
mod tests;
