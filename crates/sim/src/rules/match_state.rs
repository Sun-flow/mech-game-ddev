//! The match state (SPECS.md rule R8.17).

use super::cards::{HeldCard, Offer};
use super::plan::PlannedBeacon;
use crate::data::{
    self, Card, LayoutId, SeatRow, Tech, UnitKind, WallLayoutId, pack, rule_constants,
};
use crate::num::{PackId, Slot, TeamId, UnitId, Vec2};

/// R6.19: the counter of the first unit a player buys in a match.
pub(super) const FIRST_UNIT_COUNTER: u32 = 1;

/// R8.17: what the rules of sections 8.9 and 8.11 read and change. `session`
/// keeps it. All of it follows from the match's inputs (the lobby settings,
/// the ban lists and the plans), which is why a match file can reproduce it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct MatchState {
    /// The layout.
    pub layout: LayoutId,
    /// The wall layout in use, or [`WallLayoutId::NONE`].
    pub wall_layout: WallLayoutId,
    /// The banned kinds, in ascending order, each once (R8.29).
    pub banned: Vec<UnitKind>,
    /// The round number: 0 before the first build phase, then 1, 2, ...
    pub round: u32,
    /// The players, in slot order: one per seat of the layout.
    pub players: Vec<PlayerState>,
    /// Each placed pack's statistics totals, in ascending pack ID order
    /// (R8.16, UN15).
    pub pack_totals: Vec<PackTotals>,
    /// The match's own numbers of the host's settings (section 4.4, R4.3).
    pub rules: MatchRules,
    /// R20.4: the offer of the round's build phase, worked out when it
    /// starts ([`deal_offer`](super::deal_offer)); `None` in a round with
    /// no offer: round 1, and every round with the setting off (R20.1,
    /// R20.2).
    pub offer: Option<Offer>,
}

/// R4.3: the numbers of a match that the host sets in the lobby (section
/// 4.4) and the rules read instead of section 12.4. The values a lobby
/// starts at are section 12.4's, [`MatchRules::standard`].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MatchRules {
    /// Starting life points (R8.20): 1 to 10,000; 3,000 to start.
    pub starting_life_points: i32,
    /// Gold granted at the start of round n is this times n (R8.20): 150,
    /// 200 or 300; 200 to start.
    pub gold_per_round: u32,
    /// Packs a player may buy per round (R8.22): 2 to 5; 3 to start.
    pub packs_per_round: u32,
    /// Bans per player (R8.29): 1 to 3; 2 to start.
    pub bans_per_player: u32,
    /// The longest battle in ticks (R8.15): 5,400, 7,200 or 10,800; 5,400
    /// to start.
    pub longest_battle_ticks: u32,
    /// Gold each player starts the match with (R8.20, R17.13): 0, 100 or
    /// 200; 100 to start.
    pub starting_gold: u32,
    /// Points that win a free-for-all (R16.3): 2,000, 3,000 or 5,000;
    /// 3,000 to start.
    pub points_to_win: u32,
    /// Whether reinforcement cards are on (R20.1); on to start.
    pub cards: bool,
}

impl MatchRules {
    /// The values a lobby starts at: those of section 12.4.
    pub fn standard() -> MatchRules {
        let constants = rule_constants();
        MatchRules {
            starting_life_points: constants.starting_life_points,
            gold_per_round: constants.gold_per_round,
            packs_per_round: constants.packs_per_round,
            bans_per_player: constants.bans_per_player,
            longest_battle_ticks: constants.longest_battle_ticks,
            starting_gold: constants.starting_gold,
            points_to_win: constants.free_for_all_winning_points,
            cards: true,
        }
    }
}

impl Default for MatchRules {
    fn default() -> MatchRules {
        MatchRules::standard()
    }
}

/// One player's part of the match state (R8.17).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PlayerState {
    /// The player's slot.
    pub slot: Slot,
    /// The player's team.
    pub team: TeamId,
    /// Life points; a whole number that may go below 0.
    pub lp: i32,
    /// Gold; never negative (domain rule 12).
    pub gold: u32,
    /// Whether the player is out (R8.30).
    pub out: bool,
    /// The placed packs, in purchase order.
    pub packs: Vec<PlacedPack>,
    /// The techs owned, in purchase order; filtered by kind, this is the
    /// order R8.1 applies them in.
    pub techs: Vec<OwnedTech>,
    /// The next free unit counter: 1 at the start of the match; after a pack,
    /// that pack's counter + its size (R8.22).
    pub next_unit_counter: u32,
    /// The cards held, in the order taken (R20.7).
    pub cards: Vec<HeldCard>,
    /// R20.17: the tier 1 packs bought since Bulk Order was taken, those of
    /// the plan that takes it included; 0 without the card.
    pub bulk_count: u32,
    /// The beacon of the round's plan (R20.25), kept for the battle of its
    /// round; "the next build phase starts without one".
    pub beacon: Option<PlannedBeacon>,
    /// The gold spent since the match began (R18.12).
    pub spent: GoldSpent,
    /// The gold skips and cards have given since the match began (R20.6,
    /// R20.11): what the statistics show as "From reinforcements". It is in
    /// `gold` too, where nothing tells it apart.
    pub gold_from_cards: u32,
}

/// R18.12: the gold a player's plans spent since the match began, as four
/// sums over the plans applied: what the statistics show as Spending. They
/// are kept as they grow because a pack sold (R20.24) leaves `packs`, so
/// what was spent cannot be worked out from what is held.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct GoldSpent {
    /// On packs: the price of every pack bought.
    pub units: u32,
    /// On techs: the price of every tech bought, each level counting.
    pub techs: u32,
    /// On pack levels.
    pub levels: u32,
    /// On cards.
    pub cards: u32,
}

impl PlayerState {
    /// Gives the player `gold` from a skip or from cards (R20.6, R20.11).
    pub(super) fn give_card_gold(&mut self, gold: u32) {
        self.gold = self.gold.saturating_add(gold);
        self.gold_from_cards = self.gold_from_cards.saturating_add(gold);
    }
}

impl GoldSpent {
    /// Adds what one plan spent.
    pub(super) fn add(&mut self, plan: GoldSpent) {
        let GoldSpent {
            units,
            techs,
            levels,
            cards,
        } = plan;
        self.units = self.units.saturating_add(units);
        self.techs = self.techs.saturating_add(techs);
        self.levels = self.levels.saturating_add(levels);
        self.cards = self.cards.saturating_add(cards);
    }

    /// The four sums together, or `None` when they do not fit.
    pub(super) fn total(&self) -> Option<u32> {
        self.units
            .checked_add(self.techs)?
            .checked_add(self.levels)?
            .checked_add(self.cards)
    }
}

/// A pack a player has placed (R8.17). It takes part in every later battle;
/// once its round's battle has started only a card moves it (R20.23) and
/// only a sell takes it away (R8.27, R20.24).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PlacedPack {
    /// The kind of its units.
    pub kind: UnitKind,
    /// The centre of the pack.
    pub centre: Vec2,
    /// Whether it is rotated: rows and columns swapped (R8.23).
    pub rotated: bool,
    /// The ID of its first unit, which is also the pack's ID (R6.20).
    pub first_unit_id: UnitId,
    /// The round it was bought in.
    pub round: u32,
    /// Its level: 1 when it is bought, or more with a card (R17.6).
    pub level: u32,
    /// Its experience: 0 when it is bought (R17.6).
    pub xp: u32,
    /// R20.9: the gold paid for it: "the price of the pack in the plan that
    /// bought it ... plus the gold paid for each level bought for it". A
    /// refund and a sell return it.
    pub paid: u32,
}

impl PlayerState {
    /// The place in `packs` of the pack whose first unit has the ID
    /// `first_unit_id`, which is the pack's ID (R6.20).
    pub fn pack_index(&self, first_unit_id: UnitId) -> Option<usize> {
        self.packs
            .iter()
            .position(|placed| placed.first_unit_id == first_unit_id)
    }

    /// The player's placed pack whose first unit has the ID
    /// `first_unit_id`. A plan's levels name a pack so (R17.10).
    pub fn placed_pack(&self, first_unit_id: UnitId) -> Option<&PlacedPack> {
        self.pack_index(first_unit_id)
            .and_then(|index| self.packs.get(index))
    }

    /// R20.7: whether the player holds `card`, whatever its kind.
    pub fn holds(&self, card: Card) -> bool {
        self.cards.iter().any(|held| held.card == card)
    }

    /// R20.7: whether the player holds `card` with `kind`: a template drawn
    /// with it, or a card it was chosen for.
    pub fn holds_for(&self, card: Card, kind: UnitKind) -> bool {
        self.cards
            .iter()
            .any(|held| held.card == card && held.kind == Some(kind))
    }

    /// R8.1, R8.22 step 4: how many techs and tech levels the player owns
    /// for `kind`.
    pub fn techs_owned_for(&self, kind: UnitKind) -> usize {
        self.techs.iter().filter(|owned| owned.kind == kind).count()
    }

    /// R8.1: the level at which the player owns `tech` for `kind`: how
    /// often it stands among the techs; 0 when it is not owned.
    pub fn tech_level_of(&self, kind: UnitKind, tech: Tech) -> usize {
        let wanted = OwnedTech { kind, tech };
        self.techs.iter().filter(|&&owned| owned == wanted).count()
    }
}

impl PlacedPack {
    /// R17.6: a pack as it is when it is bought: at level 1, without
    /// experience, with its kind's cost of section 12.2 as what was paid
    /// for it (R20.9). Applying a plan, which then writes the price it
    /// checked, and the fixed scenarios place packs with it.
    pub fn new(
        kind: UnitKind,
        centre: Vec2,
        rotated: bool,
        first_unit_id: UnitId,
        round: u32,
    ) -> PlacedPack {
        PlacedPack {
            kind,
            centre,
            rotated,
            first_unit_id,
            round,
            level: 1,
            xp: 0,
            paid: pack(kind).cost,
        }
    }
}

/// A tech a player owns for one kind (domain rule 7).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OwnedTech {
    /// The kind it was bought for.
    pub kind: UnitKind,
    /// The tech.
    pub tech: Tech,
}

/// The statistics of one pack (UN15): its units' totals, spawned units
/// counting towards the pack of the Chaff that spawned them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PackTotals {
    /// The pack.
    pub pack: PackId,
    /// The totals of the last round that counted.
    pub last_round: StatTotals,
    /// The totals of the whole match.
    pub whole_match: StatTotals,
}

/// Summed unit statistics (R8.16).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct StatTotals {
    /// Damage dealt, as a raw `Fx` sum.
    pub damage_dealt: i64,
    /// Damage soaked, as a raw `Fx` sum.
    pub damage_soaked: i64,
    /// Kills.
    pub kills: u32,
}

/// R8.20: the match state at `Start` with the numbers a lobby starts at
/// ([`MatchRules::standard`]); see [`new_match_with`].
pub fn new_match(layout: LayoutId, wall_layout: WallLayoutId) -> MatchState {
    new_match_with(layout, wall_layout, MatchRules::standard())
}

/// R8.20: the match state at `Start`: one player per seat of `layout`, each
/// with the match's starting life points and starting gold, no packs, no
/// techs and unit counter 1; nothing banned; round 0.
pub fn new_match_with(
    layout: LayoutId,
    wall_layout: WallLayoutId,
    rules: MatchRules,
) -> MatchState {
    MatchState {
        layout,
        wall_layout,
        banned: Vec::new(),
        round: 0,
        players: data::layout(layout)
            .seats
            .iter()
            .map(|seat| starting_player(seat, &rules))
            .collect(),
        pack_totals: Vec::new(),
        rules,
        offer: None,
    }
}

/// R8.20: the player of `seat` as a match starts them.
fn starting_player(seat: &SeatRow, rules: &MatchRules) -> PlayerState {
    PlayerState {
        slot: seat.slot,
        team: seat.team,
        lp: rules.starting_life_points,
        gold: rules.starting_gold,
        out: false,
        packs: Vec::new(),
        techs: Vec::new(),
        next_unit_counter: FIRST_UNIT_COUNTER,
        cards: Vec::new(),
        bulk_count: 0,
        beacon: None,
        spent: GoldSpent::default(),
        gold_from_cards: 0,
    }
}

impl MatchState {
    /// The player in `slot`.
    pub fn player(&self, slot: Slot) -> Option<&PlayerState> {
        self.players.iter().find(|player| player.slot == slot)
    }

    /// The player in `slot`, for changing.
    pub fn player_mut(&mut self, slot: Slot) -> Option<&mut PlayerState> {
        self.players.iter_mut().find(|player| player.slot == slot)
    }

    /// The totals of `pack`, for changing. A pack without totals gets them
    /// first, at zero, at its place in the ascending order of pack IDs.
    pub(super) fn pack_totals_mut(&mut self, pack: PackId) -> Option<&mut PackTotals> {
        let found = self
            .pack_totals
            .binary_search_by_key(&pack, |totals| totals.pack);
        let index = found.unwrap_or_else(|place| {
            self.pack_totals.insert(place, PackTotals::at_zero(pack));
            place
        });
        self.pack_totals.get_mut(index)
    }
}

impl PackTotals {
    /// The totals of a pack that has not fought yet.
    fn at_zero(pack: PackId) -> PackTotals {
        PackTotals {
            pack,
            last_round: StatTotals::default(),
            whole_match: StatTotals::default(),
        }
    }
}

/// Builders shared by the tests of this folder.
#[cfg(test)]
pub(super) mod test_support {
    use super::{GoldSpent, PlacedPack, PlayerState};
    use crate::data::{Tech, UnitKind};
    use crate::num::{Fx, PackId, Slot, TeamId, UnitId, Vec2};
    use crate::rules::{PlannedPack, PlannedTech, RoundPlan};
    use crate::state::{BattleState, Unit};
    use crate::testing::{bare_battle, unit_on_team};

    /// A player as a match starts them (R8.20), with the starting gold of
    /// section 12.4.
    pub(crate) fn fresh_player(slot: u8, team: u8) -> PlayerState {
        PlayerState {
            slot: Slot(slot),
            team: TeamId(team),
            lp: 3_000,
            gold: 100,
            out: false,
            packs: Vec::new(),
            techs: Vec::new(),
            next_unit_counter: 1,
            cards: Vec::new(),
            bulk_count: 0,
            beacon: None,
            spent: GoldSpent::default(),
            gold_from_cards: 0,
        }
    }

    /// A pack of a plan, not rotated, whose first unit has `counter` in the
    /// ID range of `slot`.
    pub(crate) fn planned_pack(
        kind: UnitKind,
        slot: u8,
        counter: u32,
        centre: Vec2,
    ) -> PlannedPack {
        PlannedPack {
            kind: kind as u8,
            centre,
            rotated: false,
            first_unit_id: UnitId::from_parts(Slot(slot), counter),
        }
    }

    pub(crate) fn planned_tech(kind: UnitKind, tech: Tech) -> PlannedTech {
        PlannedTech {
            kind: kind as u8,
            tech: tech as u8,
        }
    }

    pub(crate) fn plan(packs: &[PlannedPack], techs: &[PlannedTech]) -> RoundPlan {
        RoundPlan {
            packs: packs.to_vec(),
            techs: techs.to_vec(),
            ..RoundPlan::default()
        }
    }

    /// A pack as the match state keeps it, not rotated.
    pub(crate) fn placed_pack(
        kind: UnitKind,
        slot: u8,
        counter: u32,
        centre: Vec2,
        round: u32,
    ) -> PlacedPack {
        PlacedPack {
            kind,
            centre,
            rotated: false,
            first_unit_id: UnitId::from_parts(Slot(slot), counter),
            round,
            level: 1,
            xp: 0,
            paid: crate::data::pack(kind).cost,
        }
    }

    /// A unit of the player in slot `owner`, whose ID has `counter`. The
    /// match rules read only its ID, owner, team, kind, pack, `alive` and
    /// statistics.
    pub(crate) fn unit(owner: u8, team: u8, counter: u32, kind: UnitKind, alive: bool) -> Unit {
        let id = UnitId::from_parts(Slot(owner), counter);
        Unit {
            pack_id: PackId(0),
            alive,
            hp: if alive { Fx::ONE } else { Fx::ZERO },
            ..unit_on_team(id.0, team, kind, Vec2::ZERO)
        }
    }

    /// `count` units of one kind for the player in slot `owner` (team =
    /// slot), with the counters `first_counter`, `first_counter + 1`, ...
    pub(crate) fn units(
        owner: u8,
        kind: UnitKind,
        first_counter: u32,
        count: u32,
        alive: bool,
    ) -> Vec<Unit> {
        (first_counter..first_counter + count)
            .map(|counter| unit(owner, owner, counter, kind, alive))
            .collect()
    }

    /// A battle that is over, at `tick`, with one player per entry of `teams`
    /// (slot = position in the list). It is built field by field, because
    /// the survivors of a worked example are given, not simulated.
    pub(crate) fn battle(tick: u32, teams: &[u8], mut units: Vec<Unit>) -> BattleState {
        units.sort_by_key(|unit| unit.id);
        BattleState {
            tick,
            ..bare_battle(teams, Vec::new(), units)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::test_support::fresh_player;
    use super::{MatchState, new_match};
    use crate::data::{LayoutId, WallLayoutId};
    use crate::num::{Slot, TeamId};

    #[test]
    fn r8_20_a_duel_starts_with_two_players_at_3000_lp_and_100_gold() {
        let state = new_match(LayoutId::Duel, WallLayoutId(3));
        assert_eq!(
            state,
            MatchState {
                layout: LayoutId::Duel,
                wall_layout: WallLayoutId(3),
                banned: Vec::new(),
                round: 0,
                players: vec![fresh_player(0, 0), fresh_player(1, 1)],
                pack_totals: Vec::new(),
                rules: crate::rules::MatchRules::standard(),
                offer: None,
            }
        );
    }

    #[test]
    fn r8_17_a_match_without_walls_keeps_wall_layout_none() {
        let state = new_match(LayoutId::Duel, WallLayoutId::NONE);
        assert_eq!(state.wall_layout, WallLayoutId::NONE);
        assert_eq!(state.layout, LayoutId::Duel);
    }

    #[test]
    fn r6_17_and_r6_18_test_8_seats_eight_players_whose_team_is_their_slot() {
        let state = new_match(LayoutId::Test8, WallLayoutId::NONE);
        let expected: Vec<_> = (0u8..8).map(|slot| fresh_player(slot, slot)).collect();
        assert_eq!(state.players, expected);
        assert_eq!(state.layout, LayoutId::Test8);
        assert_eq!(state.round, 0);
    }

    #[test]
    fn r6_17_a_player_is_found_by_slot() {
        let state = new_match(LayoutId::Test8, WallLayoutId::NONE);
        for slot in 0u8..8 {
            let player = state.player(Slot(slot)).expect("every seat has a player");
            assert_eq!(player.slot, Slot(slot));
            assert_eq!(player.team, TeamId(slot));
        }
    }

    #[test]
    fn r6_17_a_slot_without_a_seat_has_no_player() {
        let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
        assert!(state.player(Slot(2)).is_none());
        assert!(state.player(Slot(255)).is_none());
        assert!(state.player_mut(Slot(2)).is_none());
        assert!(state.player_mut(Slot(255)).is_none());
    }

    #[test]
    fn r6_17_the_lookup_reads_the_slot_not_the_place_in_the_list() {
        // TC9: state is looked up by ID, never by position in a list.
        let mut state = new_match(LayoutId::Test8, WallLayoutId::NONE);
        state.players.remove(0);
        state.players.remove(2);
        assert!(state.player(Slot(0)).is_none());
        assert!(state.player(Slot(3)).is_none());
        assert_eq!(state.player(Slot(1)).map(|p| p.slot), Some(Slot(1)));
        assert_eq!(state.player(Slot(7)).map(|p| p.slot), Some(Slot(7)));
        assert_eq!(state.player_mut(Slot(4)).map(|p| p.slot), Some(Slot(4)));
    }

    #[test]
    fn player_mut_changes_the_player_in_that_slot_only() {
        let mut state = new_match(LayoutId::Duel, WallLayoutId::NONE);
        state.player_mut(Slot(1)).expect("slot 1 has a player").gold = 250;
        assert_eq!(state.players[0], fresh_player(0, 0));
        assert_eq!(state.players[1].gold, 250);
        assert_eq!(state.player(Slot(1)).map(|p| p.gold), Some(250));
    }
}
