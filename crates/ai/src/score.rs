//! A kind's score and the order Medium and Hard choose by (SPECS.md rules
//! R19.17 and R19.18).

use std::cmp::Reverse;

use protocol::message::AiLevel;
use sim::UnitKind;
use sim::data::{CardCategory, card_row, category, counter, pack};
use sim::rules::{PlannedDrop, PlannedPack, PlayerState};

use crate::category::share;
use crate::opponent::{Opponent, OpponentPack};

/// R19.17 step 2: what a kind gains when its category is below its share.
const NEED: i64 = 6;

/// R19.17 step 3: what a kind loses for each pack of it bought earlier this
/// round.
const REPEAT: i64 = 4;

/// R19.17 step 4: what a kind gains for each card the AI holds that
/// strengthens it.
const CARD: i64 = 4;

/// R19.17: what a kind is scored against: the level that scores, the
/// opponent it reads, and the AI's packs: those of earlier rounds, those
/// bought this round and the drops of this round (R20.34). The cards of
/// step 4 are those `player` holds: the player as the round's card leaves
/// them when packs are bought (R20.34), and before the card when the kind a
/// card asks for is chosen (R20.32).
#[derive(Clone, Copy)]
pub(crate) struct Scoring<'a> {
    pub(crate) level: AiLevel,
    pub(crate) opponent: &'a Opponent,
    pub(crate) player: &'a PlayerState,
    pub(crate) bought: &'a [PlannedPack],
    pub(crate) drops: &'a [PlannedDrop],
}

impl Scoring<'_> {
    /// R19.17: the score of `kind`: counter, need, repeat and cards.
    pub(crate) fn score(&self, kind: UnitKind) -> i64 {
        self.counter(kind) + self.need(kind) - REPEAT * self.bought_of(kind)
            + CARD * self.cards_for(kind)
    }

    /// R19.18: `kinds`, given in the order of section 12.1, by score,
    /// highest first, the dearer kind first on a tie and then the order of
    /// section 12.1.
    pub(crate) fn ordered(&self, kinds: &[UnitKind]) -> Vec<UnitKind> {
        let mut ordered = kinds.to_vec();
        // A stable sort keeps the order of section 12.1 among equals.
        ordered.sort_by_key(|&kind| (Reverse(self.score(kind)), Reverse(pack(kind).cost)));
        ordered
    }

    /// R19.17 step 1: the sum over the opponent's packs of (the table's
    /// number for `kind` against the pack's kind x the pack's weight x 10),
    /// divided by the sum of the weights, truncated towards zero; 0 when
    /// there is no pack to read.
    fn counter(&self, kind: UnitKind) -> i64 {
        let (weighted, weights) =
            self.opponent
                .packs
                .iter()
                .fold((0i64, 0i64), |(weighted, weights), seen| {
                    let weight = self.weight(seen);
                    let number = i64::from(counter(kind, seen.kind));
                    (weighted + number * weight * 10, weights + weight)
                });
        // Rust's `/` on whole numbers truncates towards zero.
        if weights == 0 { 0 } else { weighted / weights }
    }

    /// R19.17 step 1: a pack's weight: its cost for Medium; for Hard cost x
    /// level x (2 + the tech levels the opponent owns for its kind) / 2.
    fn weight(&self, seen: &OpponentPack) -> i64 {
        let cost = i64::from(pack(seen.kind).cost);
        if self.level == AiLevel::Hard {
            cost * i64::from(seen.level) * (2 + i64::from(seen.tech_levels)) / 2
        } else {
            cost
        }
    }

    /// R19.17 step 2: plus 6 if the kind's category is below its share: 100
    /// x the cost of the AI's packs of that category is less than the share
    /// x (the cost of all the AI's packs + this kind's cost).
    fn need(&self, kind: UnitKind) -> i64 {
        let wanted = category(kind);
        let (of_category, of_all) =
            self.own_kinds()
                .fold((0i64, 0i64), |(of_category, of_all), own| {
                    let cost = i64::from(pack(own).cost);
                    if category(own) == wanted {
                        (of_category + cost, of_all + cost)
                    } else {
                        (of_category, of_all + cost)
                    }
                });
        let below = 100 * of_category < share(wanted) * (of_all + i64::from(pack(kind).cost));
        if below { NEED } else { 0 }
    }

    /// The kinds of the AI's packs, placed and bought this round, its
    /// drops and free copies among them (R20.34).
    fn own_kinds(&self) -> impl Iterator<Item = UnitKind> + '_ {
        let placed = self.player.packs.iter().map(|placed| placed.kind);
        let bought = self.bought.iter().filter_map(PlannedPack::kind);
        let dropped = self.drops.iter().filter_map(|drop| drop.pack.kind());
        placed.chain(bought).chain(dropped)
    }

    /// R19.17 step 3: the packs of `kind` bought earlier this round; a drop
    /// "is no purchase" (R20.34).
    fn bought_of(&self, kind: UnitKind) -> i64 {
        let count = self
            .bought
            .iter()
            .filter(|planned| planned.kind() == Some(kind))
            .count();
        i64::try_from(count).unwrap_or(i64::MAX)
    }

    /// R19.17 step 4: the cards the AI holds that strengthen `kind`: a kind
    /// upgrade held with it, and its variant, the one whose row names it. A
    /// card of any other category does not count, whatever kind it is held
    /// with or names.
    fn cards_for(&self, kind: UnitKind) -> i64 {
        let count = self
            .player
            .cards
            .iter()
            .filter(|held| {
                let row = card_row(held.card);
                match row.category {
                    CardCategory::KindUpgrade => held.kind == Some(kind),
                    CardCategory::Variant => row.names == Some(kind),
                    _ => false,
                }
            })
            .count();
        i64::try_from(count).unwrap_or(i64::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::Scoring;
    use crate::opponent::{Opponent, OpponentPack};
    use crate::testing::{give, match_on, pack_at, point};
    use protocol::message::AiLevel;
    use sim::rules::{HeldCard, MatchState, PlannedDrop, PlannedPack};
    use sim::{Card, LayoutId, Slot, UnitId, UnitKind};

    const AI: Slot = Slot(1);

    fn seen(kind: UnitKind, level: u32, tech_levels: u32) -> OpponentPack {
        OpponentPack {
            kind,
            level,
            tech_levels,
            across: None,
            owner: Slot(0),
            lane: 0,
        }
    }

    /// An AI that owns packs of `kinds` from round 1.
    fn ai_with(kinds: &[UnitKind]) -> MatchState {
        let mut state = match_on(LayoutId::Duel);
        let packs: Vec<_> = kinds
            .iter()
            .map(|&kind| pack_at(kind, point(900, 900), false))
            .collect();
        give(&mut state, AI, &packs);
        state
    }

    fn bought(kinds: &[UnitKind]) -> Vec<PlannedPack> {
        kinds
            .iter()
            .map(|&kind| PlannedPack {
                kind: kind as u8,
                centre: point(900, 900),
                rotated: false,
                first_unit_id: UnitId::from_parts(AI, 1),
            })
            .collect()
    }

    fn score(
        level: AiLevel,
        opponent: &[OpponentPack],
        state: &MatchState,
        bought: &[PlannedPack],
        kind: UnitKind,
    ) -> i64 {
        let opponent = Opponent {
            packs: opponent.to_vec(),
        };
        Scoring {
            level,
            opponent: &opponent,
            player: state.player(AI).unwrap(),
            bought,
            drops: &[],
        }
        .score(kind)
    }

    /// The counter of `kind` alone: its score for an AI with no pack, whose
    /// need is 6 for every kind (0 < share x cost) and which has no repeat.
    fn counter_only(level: AiLevel, opponent: &[OpponentPack], kind: UnitKind) -> i64 {
        let state = match_on(LayoutId::Duel);
        // With no pack of its own every kind's need is 6: 0 < share x cost.
        score(level, opponent, &state, &[], kind) - 6
    }

    /// R19.17 step 1: "the sum over them of (the table's number for this
    /// kind against the pack's kind x the pack's weight x 10), divided by
    /// the sum of the weights, truncated towards zero; otherwise 0. For
    /// Medium a pack's weight is its cost."
    #[test]
    fn r19_17_medium_weighs_the_counter_table_by_cost() {
        // The opponent: Sentinels (200) and Chaff (100).
        let them = [seen(UnitKind::Sentinel, 1, 0), seen(UnitKind::Chaff, 1, 0)];
        let counter = |kind| counter_only(AiLevel::Medium, &them, kind);
        // Striker: +2 against Sentinel, -2 against Chaff:
        // (2 x 200 x 10 - 2 x 100 x 10) / 300 = 2,000 / 300 = 6.
        assert_eq!(counter(UnitKind::Striker), 6);
        // Sentinel: 0 against itself, +2 against Chaff: 2,000 / 300 = 6.
        assert_eq!(counter(UnitKind::Sentinel), 6);
        // Artillery: -2 against both: -6,000 / 300 = -20.
        assert_eq!(counter(UnitKind::Artillery), -20);
        // Scout: +2 against both: 20.
        assert_eq!(counter(UnitKind::Scout), 20);
        // Chaff: -2 against Sentinel, 0 against itself: -4,000 / 300 =
        // -13.3, truncated towards zero to -13, not rounded down to -14.
        assert_eq!(counter(UnitKind::Chaff), -13);
    }

    #[test]
    fn r19_17_with_no_pack_to_read_the_counter_is_0() {
        for kind in UnitKind::ALL {
            assert_eq!(counter_only(AiLevel::Medium, &[], kind), 0, "{kind:?}");
            assert_eq!(counter_only(AiLevel::Hard, &[], kind), 0, "{kind:?}");
        }
    }

    /// R19.17 step 1: "For Hard it is cost x level x (2 + the tech levels
    /// the opponent owns for its kind) / 2."
    #[test]
    fn r19_17_hard_weighs_by_cost_level_and_tech_levels() {
        // Sentinels at level 2 with one tech level: 200 x 2 x 3 / 2 = 600.
        // Chaff at level 1 with none: 100 x 1 x 2 / 2 = 100.
        let them = [seen(UnitKind::Sentinel, 2, 1), seen(UnitKind::Chaff, 1, 0)];
        // Striker: (2 x 600 x 10 - 2 x 100 x 10) / 700 = 10,000 / 700 = 14.
        assert_eq!(counter_only(AiLevel::Hard, &them, UnitKind::Striker), 14);
        // Chaff: -2 x 600 x 10 / 700 = -17.1: -17.
        assert_eq!(counter_only(AiLevel::Hard, &them, UnitKind::Chaff), -17);
        // Medium reads neither the level nor the techs (R19.6): 6 and -13.
        assert_eq!(counter_only(AiLevel::Medium, &them, UnitKind::Striker), 6);
        assert_eq!(counter_only(AiLevel::Medium, &them, UnitKind::Chaff), -13);
        // At level 1 with no tech, Hard's weight is the cost.
        let plain = [seen(UnitKind::Sentinel, 1, 0), seen(UnitKind::Chaff, 1, 0)];
        assert_eq!(counter_only(AiLevel::Hard, &plain, UnitKind::Striker), 6);
    }

    /// R19.17 step 2: "Plus 6 if the kind's category is below its share:
    /// 100 x the cost of the AI's packs of that category is less than the
    /// share x (the cost of all the AI's packs + this kind's cost),
    /// counting packs placed and bought this round."
    #[test]
    fn r19_17_a_kind_whose_category_is_below_its_share_gains_6() {
        let need = |state: &MatchState, bought: &[PlannedPack], kind| {
            score(AiLevel::Medium, &[], state, bought, kind)
        };
        // No pack: 0 < share x cost for every kind.
        let empty = match_on(LayoutId::Duel);
        for kind in UnitKind::ALL {
            assert_eq!(need(&empty, &[], kind), 6, "{kind:?}");
        }
        // Sentinels and Strikers, 400 in all. Rangers (ranged, 200): 100 x
        // 200 = 20,000 < 35 x 600 = 21,000: below.
        let two = ai_with(&[UnitKind::Sentinel, UnitKind::Striker]);
        assert_eq!(need(&two, &[], UnitKind::Ranger), 6);
        // A Sniper (ranged, 100): 20,000 < 35 x 500 = 17,500 is false.
        assert_eq!(need(&two, &[], UnitKind::Sniper), 0);
        // Chaff (swarm, none owned): 0 < 15 x 500.
        assert_eq!(need(&two, &[], UnitKind::Chaff), 6);
        // Strikers and Rangers (ranged 400) and Sentinels: 600 in all.
        // Echoes (ranged, 200): 40,000 < 35 x 800 = 28,000 is false.
        let three = ai_with(&[UnitKind::Striker, UnitKind::Ranger, UnitKind::Sentinel]);
        assert_eq!(need(&three, &[], UnitKind::Echo), 0);
        // Bruisers (frontline 200 owned): 20,000 < 35 x 800 = 28,000.
        assert_eq!(need(&three, &[], UnitKind::Bruiser), 6);
        // Packs bought this round count like placed ones: the same three
        // kinds, one of them bought now. (Sentinels are not the kind
        // scored, so nothing is taken for a repeat.)
        let placed = ai_with(&[UnitKind::Striker, UnitKind::Ranger]);
        let now = bought(&[UnitKind::Sentinel]);
        assert_eq!(need(&placed, &now, UnitKind::Echo), 0);
        assert_eq!(need(&placed, &now, UnitKind::Bruiser), 6);
        // Without the Sentinels: Echoes 40,000 < 35 x 600 = 21,000 is
        // false; Bruisers 0 < 21,000.
        assert_eq!(need(&placed, &[], UnitKind::Echo), 0);
        assert_eq!(need(&placed, &[], UnitKind::Bruiser), 6);
    }

    /// R19.17 step 3: "Less 4 for each pack of this kind bought earlier
    /// this round."
    #[test]
    fn r19_17_each_pack_of_the_kind_bought_this_round_costs_4() {
        // Strikers and Rangers placed: ranged is not below its share (see
        // above), so a Striker's need is 0.
        let placed = ai_with(&[UnitKind::Striker, UnitKind::Ranger]);
        let striker =
            |now: &[PlannedPack]| score(AiLevel::Medium, &[], &placed, now, UnitKind::Striker);
        assert_eq!(striker(&[]), 0);
        assert_eq!(striker(&bought(&[UnitKind::Striker])), -4);
        assert_eq!(
            striker(&bought(&[
                UnitKind::Striker,
                UnitKind::Ranger,
                UnitKind::Striker
            ])),
            -8
        );
        // A pack of the kind from an earlier round costs nothing.
        assert_eq!(striker(&bought(&[UnitKind::Ranger])), 0);
    }

    /// R20.34: a drop of this round counts for the need of R19.17 step 2
    /// and "is no purchase" for the repeat of step 3.
    #[test]
    fn r20_34_a_drop_counts_for_the_need_and_is_no_repeat() {
        let state = match_on(LayoutId::Duel);
        let nothing = Opponent::nothing();
        let dropped: Vec<PlannedDrop> = bought(&[UnitKind::Striker])
            .into_iter()
            .map(|pack| PlannedDrop { pack, level: 1 })
            .collect();
        let scoring = Scoring {
            level: AiLevel::Hard,
            opponent: &nothing,
            player: state.player(AI).unwrap(),
            bought: &[],
            drops: &dropped,
        };
        // Ranged holds 200 of 200: 20,000 < 35 x 400 is false. Bought, the
        // Strikers would take 4 more.
        assert_eq!(scoring.score(UnitKind::Striker), 0);
        assert_eq!(scoring.score(UnitKind::Sentinel), 6);
    }

    /// R19.17 step 4: "Plus 4 for each card the AI holds that strengthens
    /// the kind: a kind upgrade it holds with this kind, and this kind's
    /// variant."
    #[test]
    fn r19_17_each_card_held_that_strengthens_the_kind_adds_4() {
        // Strikers and Rangers placed: ranged holds 400 of 400, so the need
        // of a Striker, of a Ranger and of a Sniper is 0 (see above), and
        // with nothing to read and nothing bought the score is the cards'.
        let holding = |cards: &[(Card, Option<UnitKind>)], kind| {
            let mut state = ai_with(&[UnitKind::Striker, UnitKind::Ranger]);
            let player = state.player_mut(AI).unwrap();
            player.cards = cards
                .iter()
                .map(|&(card, kind)| HeldCard {
                    card,
                    kind,
                    tech: None,
                    round: 1,
                    used: false,
                })
                .collect();
            score(AiLevel::Medium, &[], &state, &[], kind)
        };
        let striker = Some(UnitKind::Striker);
        // No card.
        assert_eq!(holding(&[], UnitKind::Striker), 0);
        // One kind upgrade held with Strikers, then two.
        let one = [(Card::Reinforced, striker)];
        assert_eq!(holding(&one, UnitKind::Striker), 4);
        let two = [(Card::Reinforced, striker), (Card::Sharpened, striker)];
        assert_eq!(holding(&two, UnitKind::Striker), 8);
        // A kind upgrade held with another kind adds to that kind alone.
        let other = [(Card::Reinforced, Some(UnitKind::Ranger))];
        assert_eq!(holding(&other, UnitKind::Striker), 0);
        assert_eq!(holding(&other, UnitKind::Ranger), 4);
        // The Striker's variant, Cryo Rounds, which is held with no kind:
        // its row names the kind. It adds to a kind upgrade.
        let variant = [(Card::CryoRounds, None)];
        assert_eq!(holding(&variant, UnitKind::Striker), 4);
        assert_eq!(holding(&variant, UnitKind::Ranger), 0);
        let both = [(Card::CryoRounds, None), (Card::Reinforced, striker)];
        assert_eq!(holding(&both, UnitKind::Striker), 8);
        // The Ranger's variant is nothing to a Striker.
        assert_eq!(holding(&[(Card::FrostBolts, None)], UnitKind::Striker), 0);
        // An army-wide card strengthens no one kind.
        assert_eq!(holding(&[(Card::Munitions, None)], UnitKind::Striker), 0);
        // A drop is neither: not one held with the kind it was asked for,
        // and not one whose row names the kind it brings (Marksman Drop,
        // Snipers).
        assert_eq!(holding(&[(Card::LineDrop, striker)], UnitKind::Striker), 0);
        assert_eq!(holding(&[(Card::MarksmanDrop, None)], UnitKind::Sniper), 0);
        // Mass-Produced is a template, held with a kind, and no kind
        // upgrade.
        let massed = [(Card::MassProduced, striker)];
        assert_eq!(holding(&massed, UnitKind::Striker), 0);
    }

    #[test]
    fn r19_17_the_cards_are_added_to_counter_need_and_repeats() {
        // As in the test below: against Sentinels and Chaff, one Striker
        // bought this round: 6 + 0 - 4 = 2; with Reinforced for Strikers and
        // Cryo Rounds 2 + 8 = 10. Sentinels stay at 12.
        let them = [seen(UnitKind::Sentinel, 1, 0), seen(UnitKind::Chaff, 1, 0)];
        let mut state = match_on(LayoutId::Duel);
        let held = |card, kind| HeldCard {
            card,
            kind,
            tech: None,
            round: 1,
            used: false,
        };
        state.player_mut(AI).unwrap().cards = vec![
            held(Card::Reinforced, Some(UnitKind::Striker)),
            held(Card::CryoRounds, None),
        ];
        let now = bought(&[UnitKind::Striker]);
        assert_eq!(
            score(AiLevel::Medium, &them, &state, &now, UnitKind::Striker),
            10
        );
        assert_eq!(
            score(AiLevel::Medium, &them, &state, &now, UnitKind::Sentinel),
            12
        );
    }

    #[test]
    fn r19_17_the_score_is_counter_plus_need_less_repeats() {
        // Against Sentinels and Chaff (above): Striker's counter is 6. With
        // no pack placed and one Striker bought this round: ranged 100 x
        // 200 = 20,000 < 35 x 400 = 14,000 is false, so the need is 0; one
        // repeat: 6 + 0 - 4 = 2.
        let them = [seen(UnitKind::Sentinel, 1, 0), seen(UnitKind::Chaff, 1, 0)];
        let state = match_on(LayoutId::Duel);
        let now = bought(&[UnitKind::Striker]);
        assert_eq!(
            score(AiLevel::Medium, &them, &state, &now, UnitKind::Striker),
            2
        );
        // Sentinel: counter 6, need 6 (0 < 35 x 400), no repeat: 12.
        assert_eq!(
            score(AiLevel::Medium, &them, &state, &now, UnitKind::Sentinel),
            12
        );
    }

    /// R19.18: "order the list by score, highest first, the dearer kind
    /// first on a tie and then the order of section 12.1".
    #[test]
    fn r19_18_the_order_is_score_then_cost_then_section_12_1() {
        let state = match_on(LayoutId::Duel);
        let nothing = Opponent::nothing();
        let scoring = Scoring {
            level: AiLevel::Medium,
            opponent: &nothing,
            player: state.player(AI).unwrap(),
            bought: &[],
            drops: &[],
        };
        // Every score is 6: the packs of 300, then of 200, then of 100,
        // each group in the order of section 12.1.
        use UnitKind::*;
        assert_eq!(
            scoring.ordered(&UnitKind::ALL),
            vec![
                Artillery,
                Shield,
                Summoner,
                Striker,
                Sentinel,
                Ranger,
                Bruiser,
                Dragoon,
                Berserker,
                Interceptor,
                Echo,
                Seeder,
                Scout,
                Chaff,
                Sniper,
                Skirmisher,
            ]
        );
        // Against Sentinels and Chaff the score comes first: the kinds at
        // +2 against both (counter 20), by cost and then by order. The Echo
        // was one of them with the numbers of A212; with the range of A214
        // it is 0 against the Sentinel (section 12.16) and comes later.
        let them = Opponent {
            packs: vec![seen(Sentinel, 1, 0), seen(Chaff, 1, 0)],
        };
        let scoring = Scoring {
            opponent: &them,
            ..scoring
        };
        // Then the kinds at 6: +2 against the Sentinels' 200 and -2 against
        // the Chaff's 100 is 2,000 / 300, cut, as is 0 and +2: the Summoner
        // at 300 before the Striker and the Sentinel at 200.
        let ordered = scoring.ordered(&UnitKind::ALL);
        assert_eq!(
            &ordered[..7],
            &[
                Bruiser, Dragoon, Berserker, Scout, Summoner, Striker, Sentinel
            ]
        );
        // Only the kinds given are ordered.
        assert_eq!(
            scoring.ordered(&[Sniper, Chaff, Scout]),
            vec![Scout, Sniper, Chaff]
        );
    }
}
