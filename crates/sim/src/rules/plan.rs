//! The round plan: validating, applying and placing (SPECS.md rules R8.21 to
//! R8.24, with the card fields of R20.8 and the card's step of R20.10).

use super::cards::kind_upgrades::bought_level;
use super::cards::{self, deployment, drops, prices, tech_applies_for};
use super::experience::{check_levels, levels_cost};
use super::{GoldSpent, MatchState, OwnedTech, PlacedPack, PlayerState, is_banned};
use crate::data::{Tech, UnitKind, WallLayoutId, layout, pack, wall_layout};
use crate::field::blocked_rect;
use crate::num::{Fx, PackId, Rect, Slot, UnitId, Vec2};

/// R8.21: what a player does in a build phase.
///
/// A plan arrives from the network as bytes and is not trusted: kinds and
/// techs are the plain numbers a message carries, and any value may be out of
/// range until [`validate_plan`] has accepted the plan (R7.11).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RoundPlan {
    /// The packs bought this round, in purchase order.
    pub packs: Vec<PlannedPack>,
    /// The techs bought this round, in purchase order.
    pub techs: Vec<PlannedTech>,
    /// The packs levelled this round, in purchase order, each named by its
    /// `first_unit_id`; a pack may appear more than once (R17.10).
    pub levels: Vec<UnitId>,
    /// R20.8: the card taken: 0 for a skip, 1 to 4 for the offer's
    /// position.
    pub card: u8,
    /// R20.8: the kind chosen for a card that asks for one, as its number;
    /// [`RoundPlan::NO_KIND`] otherwise.
    pub card_kind: u8,
    /// R20.8: the tech chosen for a card that asks for one, as its number
    /// of section 12.3; [`RoundPlan::NO_TECH`] otherwise.
    pub card_tech: u8,
    /// R20.8: the `first_unit_id` of the pack chosen for a card that asks
    /// for one; [`RoundPlan::NO_PACK`] otherwise.
    pub card_pack: UnitId,
    /// R20.8: the packs that arrive without a purchase this round
    /// (R20.14), each with its level.
    pub drops: Vec<PlannedDrop>,
    /// R20.8: the packs of earlier rounds moved this round (R20.23).
    pub moves: Vec<PlannedMove>,
    /// R20.8: the packs of earlier rounds sold this round (R20.24), each
    /// named by its `first_unit_id`.
    pub sells: Vec<UnitId>,
    /// R20.8: a list of at most one beacon (R20.25).
    pub beacon: Vec<PlannedBeacon>,
}

impl RoundPlan {
    /// R20.8: `card` of a plan that takes no card: a skip in a round with
    /// an offer.
    pub const NO_CARD: u8 = 0;
    /// R20.8: `card_kind` of a plan whose card asks for no kind.
    pub const NO_KIND: u8 = 255;
    /// R20.8: `card_tech` of a plan whose card asks for no tech.
    pub const NO_TECH: u8 = 255;
    /// R20.8: `card_pack` of a plan whose card asks for no pack.
    pub const NO_PACK: UnitId = UnitId(0);

    /// R8.22: "An empty plan is valid": nothing bought, and every field of
    /// R20.8 empty or at its "none" value. In a round with an offer it is a
    /// skip (R20.6).
    pub const EMPTY: RoundPlan = RoundPlan {
        packs: Vec::new(),
        techs: Vec::new(),
        levels: Vec::new(),
        card: RoundPlan::NO_CARD,
        card_kind: RoundPlan::NO_KIND,
        card_tech: RoundPlan::NO_TECH,
        card_pack: RoundPlan::NO_PACK,
        drops: Vec::new(),
        moves: Vec::new(),
        sells: Vec::new(),
        beacon: Vec::new(),
    };
}

/// R8.22: "An empty plan is valid": [`RoundPlan::EMPTY`].
impl Default for RoundPlan {
    fn default() -> RoundPlan {
        RoundPlan::EMPTY
    }
}

/// One move of a round plan (R20.8, R20.23): a pack of an earlier round at
/// a new centre and rotation.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PlannedMove {
    /// The pack moved, named by the ID of its first unit.
    pub first_unit_id: UnitId,
    /// Its new centre.
    pub centre: Vec2,
    /// Whether it is rotated after the move.
    pub rotated: bool,
}

/// The beacon of a round plan (R20.8, R20.25): three points.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PlannedBeacon {
    /// The circle's centre.
    pub centre: Vec2,
    /// The bend of the path.
    pub bend: Vec2,
    /// The end of the path.
    pub end: Vec2,
}

/// One pack of a round plan (R8.21).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PlannedPack {
    /// The kind's number, 0 to 14 when valid.
    pub kind: u8,
    /// The centre of the pack.
    pub centre: Vec2,
    /// Whether it is rotated.
    pub rotated: bool,
    /// The ID of its first unit, chosen by the owning client (R8.25, TC10).
    pub first_unit_id: UnitId,
}

impl PlannedPack {
    /// The pack's kind, or `None` when its number is not one of the 15: a
    /// plan from the network is not trusted (R7.11).
    pub fn kind(&self) -> Option<UnitKind> {
        UnitKind::from_number(self.kind)
    }

    /// R8.24: the pack's box, or `None` when its kind does not exist.
    pub fn pack_box(&self) -> Option<Rect> {
        Some(pack_box(self.kind()?, self.centre, self.rotated))
    }

    /// The pack as the match state keeps it once its plan is applied in
    /// `round` (R8.22): of `kind`, the kind its number was checked to be,
    /// at level 1.
    pub fn placed(&self, kind: UnitKind, round: u32) -> PlacedPack {
        PlacedPack::new(kind, self.centre, self.rotated, self.first_unit_id, round)
    }
}

/// One drop of a round plan (R20.8, R20.14): a pack that arrives without a
/// purchase, "followed by its `level`, so that every drop is told apart".
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PlannedDrop {
    /// The pack: its kind, where it stands and the ID of its first unit.
    pub pack: PlannedPack,
    /// The level it arrives at, 1 or more when valid.
    pub level: u8,
}

/// One tech purchase of a round plan (R8.21).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PlannedTech {
    /// The number of the kind it is bought for, 0 to 14 when valid.
    pub kind: u8,
    /// The tech's number from section 12.3, 1 to 47 when valid.
    pub tech: u8,
}

/// Why a plan was rejected: the first failure of R8.22, with the index of the
/// failing entry.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PlanError {
    /// What failed.
    pub fault: PlanFault,
    /// The index of the failing entry in `packs`, `drops`, `techs` or
    /// `levels` (or in the ban list), or `None` when the failure is not about one entry.
    pub index: Option<u32>,
}

/// The checks of R8.22 and R8.29, in the order R8.22 makes them. The event
/// log names them `card`, `sell`, `move`, `pack_count`, `kind`, `drop`,
/// `unit_id`, `placement`, `tech`, `level`, `beacon`, `gold` and `ban_list`
/// (section 13.2).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PlanFault {
    /// R8.22 step 0 (R20.10 step 0a): a card that is not in the offer or
    /// cannot be taken, a choice the card does not ask for or that is
    /// missing, or a card field that is not "none" in a round with no
    /// offer.
    Card,
    /// R20.10 step 0b: a sell that cannot be made (R20.24).
    Sell(SellFault),
    /// R20.10 step 0b: a move that cannot be made (R20.23).
    Move(MoveFault),
    /// R8.22 step 1: more packs than the player's packs per round.
    PackCount,
    /// R8.22 step 1: a kind that is not one of the 15, or is banned.
    Kind,
    /// R8.22 steps 2 and 3: an entry of `drops` the player's cards do not
    /// give (R20.14).
    Drop,
    /// R8.22 step 2: a first unit ID with the wrong slot or a counter outside
    /// its range.
    UnitId,
    /// R8.22 step 3: a placement that is not valid (R8.24).
    Placement(PlacementFault),
    /// R8.22 step 4: a tech that cannot be bought.
    Tech(TechFault),
    /// R8.22, the step between 4 and 5: a level that cannot be bought
    /// (R17.10).
    Level(LevelFault),
    /// R20.10 step 4b: a beacon that cannot be drawn (R20.25).
    Beacon(BeaconFault),
    /// R8.22 step 5: the packs, techs, levels and the card cost more than
    /// the player's gold.
    Gold,
    /// R8.29: a ban list with more than 2 entries, a repeated kind or an
    /// unknown kind.
    BanList,
}

/// Why a placement is not valid (R8.24). The build screen says which
/// (section 10.5).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PlacementFault {
    /// The pack's box does not lie wholly inside the owner's deploy zone.
    OutsideDeployZone,
    /// The pack's box overlaps the box of another pack of the same owner.
    OverlapsPack,
    /// The pack's box overlaps a wall's blocked rectangle (R8.2).
    OverlapsWall,
}

/// Why a sell cannot be made (R20.24; R8.22 step 0).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SellFault {
    /// The entries before it used up the player's sells of the round.
    NoneLeft,
    /// The entry names no pack the player placed in an earlier round, or
    /// one an entry before it sold.
    NoSuchPack,
}

/// Why a pack of an earlier round cannot be moved (R20.23; R8.22 step 0).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MoveFault {
    /// The entries before it used up the player's moves of the round.
    NoneLeft,
    /// The entry names no pack the player placed in an earlier round, or
    /// one the plan sells.
    NoSuchPack,
    /// An entry before it names the same pack.
    MovedTwice,
    /// The pack may not stand where it was moved to (R8.24).
    Placement(PlacementFault),
}

/// Why a beacon cannot be drawn (R20.25; R8.22, the step between 4 and 5).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum BeaconFault {
    /// The plan holds more than one.
    TooMany,
    /// The player neither took Mobile Beacon this round nor holds Command
    /// Beacon.
    NoCard,
    /// The circle's centre does not lie in the player's deploy zone.
    OutsideDeployZone,
    /// The bend or the end does not lie in the arena.
    OutsideArena,
    /// A leg of the path touches a wall's blocked rectangle (R8.2).
    MeetsWall,
}

/// Why a tech cannot be bought (R8.22 step 4).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TechFault {
    /// The tech number is unknown, or the tech does not apply to that kind.
    NotForKind,
    /// The player already owns every level of it for that kind: 3 for a
    /// tech with levels, 1 for the rest (R8.1).
    AlreadyOwned,
}

/// Why a level cannot be bought (R17.10; R8.22, the step between 4 and 5).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LevelFault {
    /// The entry names no pack the player placed in an earlier round.
    NoSuchPack,
    /// The pack's `xp` is below its threshold, counting the entries before
    /// it.
    NotEnoughXp,
}

/// R8.22: checks the plan of the player in `slot` against the match state,
/// in the order of the rule, and rejects it at the first failure. On success
/// it returns the player's gold after the round. An empty plan is valid. The
/// state is not changed.
pub fn validate_plan(state: &MatchState, slot: Slot, plan: &RoundPlan) -> Result<u32, PlanError> {
    check_plan(state, slot, plan).map(|accepted| accepted.gold_after)
}

/// R8.22: validates the plan as [`validate_plan`] does and, if it is valid,
/// applies it: the card is held, the packs are placed with the current round
/// number and what was paid for them, the techs are owned, the gold is spent
/// and the unit counter moves on.
pub fn apply_plan(state: &mut MatchState, slot: Slot, plan: &RoundPlan) -> Result<u32, PlanError> {
    let accepted = check_plan(state, slot, plan)?;
    let gold_after = accepted.gold_after;
    let player = state.player_mut(slot).ok_or(NO_PLAYER_IN_SLOT)?;
    *player = accepted.player;
    for pack in accepted.placed {
        // Looking the totals up is what creates them, at zero.
        state.pack_totals_mut(pack);
    }
    Ok(gold_after)
}

/// A plan for a slot that has no player: no unit ID can carry that player's
/// slot (R8.22 step 2), and no entry is at fault.
const NO_PLAYER_IN_SLOT: PlanError = PlanError::of_whole_plan(PlanFault::UnitId);

impl PlanError {
    /// A failure of the entry at `index` of the list being checked.
    pub(super) fn at_entry(fault: PlanFault, index: usize) -> PlanError {
        PlanError {
            fault,
            index: u32::try_from(index).ok(),
        }
    }

    /// A failure that is not about one entry.
    pub(super) const fn of_whole_plan(fault: PlanFault) -> PlanError {
        PlanError { fault, index: None }
    }
}

/// A plan that passed every check of R8.22: what applying it changes.
struct AcceptedPlan {
    /// The player as the plan leaves them: the card held, the packs placed,
    /// the techs owned, the levels bought, the gold spent and the unit
    /// counter moved on.
    player: PlayerState,
    /// The packs the plan places, which get their statistics totals.
    placed: Vec<PackId>,
    /// The player's gold after the round.
    gold_after: u32,
}

/// What step 0 of R8.22 (R20.10 steps 0a and 0b) gives the steps after
/// it, besides the player it leaves.
struct StepZero {
    /// The cost of the card taken, which step 5 adds to the plan's other
    /// costs; 0 for a skip and in a round with no offer.
    card_cost: u32,
    /// The sells the player has left this round after the plan's `sells`
    /// (R20.24), which the drops sold count against (R20.10).
    sells_left: u32,
}

/// R8.22 step 0 (R20.10 steps 0a and 0b): the card, then the sells, then
/// the moves, each made on `player`, a copy of the player's state: the
/// card taken is held and has done what it does when taken, a skip's gold
/// is added, and what a sell or a move changes is changed. The steps after
/// it read that copy.
fn check_step_0(
    state: &MatchState,
    player: &mut PlayerState,
    plan: &RoundPlan,
) -> Result<StepZero, PlanError> {
    let card_cost = cards::check_card(state, player, plan)?;
    let sells_left = deployment::check_sells(state, player, plan)?;
    deployment::check_moves(state, player, plan)?;
    Ok(StepZero {
        card_cost,
        sells_left,
    })
}

/// R20.10: the player in `slot` as step 0 of R8.22 leaves them for `plan`:
/// with the card the plan takes among the held cards and what it does when
/// taken done, a skip's gold added, and the plan's sells and moves made;
/// or why step 0 rejects the plan. The state is not changed.
///
/// The later steps of the check read this player and nothing of the
/// player in `state` ("its other steps read what they set"), so whoever
/// asks what a purchase of this plan would cost ([`pack_price`] and the
/// other prices of R20.16), how many packs, sells or moves the plan may
/// hold ([`packs_per_round`], [`sells_per_round`], [`moves_per_round`]) or
/// where a pack may stand
/// ([`check_placement_for`], [`pack_boxes_of`]) asks it of this player.
///
/// [`pack_price`]: crate::rules::pack_price
/// [`packs_per_round`]: crate::rules::packs_per_round
/// [`sells_per_round`]: crate::rules::sells_per_round
/// [`moves_per_round`]: crate::rules::moves_per_round
pub fn player_for_plan(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
) -> Result<PlayerState, PlanError> {
    let mut player = state.player(slot).ok_or(NO_PLAYER_IN_SLOT)?.clone();
    check_step_0(state, &mut player, plan)?;
    Ok(player)
}

/// R8.22: the player in `slot` as [`apply_plan`] would leave them, or why
/// the plan is rejected: the card held, the packs sold gone, the packs
/// moved, bought and dropped where the plan has them, the techs owned, the
/// levels bought and the gold spent. The state is not changed.
///
/// Whoever shows a plan in the making (section 20.10, "The board as the
/// draft leaves it") reads the player's packs, techs and cards here.
pub fn player_after_plan(
    state: &MatchState,
    slot: Slot,
    plan: &RoundPlan,
) -> Result<PlayerState, PlanError> {
    check_plan(state, slot, plan).map(|accepted| accepted.player)
}

/// R8.22: the checks in the rule's order: the card, the sells and the
/// moves (step 0), the five numbered ones, and the levels between 4 and 5.
///
/// Step 0 is checked first and "its other steps read what they set"
/// (R20.10): from step 0 on every check reads `player`, a copy of the
/// player's state that holds the card taken, the skip's gold and the packs
/// as the sells and the moves leave them, and nothing of the player in
/// `state`.
fn check_plan(state: &MatchState, slot: Slot, plan: &RoundPlan) -> Result<AcceptedPlan, PlanError> {
    let mut player = state.player(slot).ok_or(NO_PLAYER_IN_SLOT)?.clone();
    let StepZero {
        card_cost,
        sells_left,
    } = check_step_0(state, &mut player, plan)?;
    let most_packs = deployment::packs_per_round(state, &player);
    let kinds = check_pack_count_and_kinds(state, most_packs, &plan.packs)?;
    let dropped = drops::check_drops(state, &mut player, plan, sells_left)?;
    let next_unit_counter = check_unit_ids(&player, &plan.packs, &kinds, &dropped)?;
    check_placements(state, &player, &plan.packs, &kinds, &dropped)?;
    let techs = check_techs(&player, &plan.techs)?;
    let levelled = check_levels(&player, &plan.levels)?;
    let beacon = deployment::check_beacon(state, &player, plan)?;
    let no_gold = PlanError::of_whole_plan(PlanFault::Gold);
    let spent = gold_spent(&player, &kinds, &techs, &plan.levels, card_cost).ok_or(no_gold)?;
    let cost = spent.total().ok_or(no_gold)?;
    let gold_after = player.gold.checked_sub(cost).ok_or(no_gold)?;

    // R20.9: each level adds its price to what was paid for its pack.
    for &named in &plan.levels {
        let price = prices::level_price_of(&player, named);
        if let Some(index) = player.pack_index(named)
            && let Some(placed) = player.packs.get_mut(index)
        {
            placed.paid = placed.paid.saturating_add(price);
        }
    }
    for levelled in &levelled {
        if let Some(placed) = player.packs.get_mut(levelled.index) {
            placed.level = levelled.level;
            placed.xp = levelled.xp;
        }
    }
    // R20.9: a pack is placed with the price it was checked at, and by
    // R20.18 at level 2 when Elite is held for its kind.
    let bought: Vec<PlacedPack> = plan
        .packs
        .iter()
        .zip(&kinds)
        .map(|(planned, &kind)| PlacedPack {
            paid: prices::pack_price(&player, kind),
            level: bought_level(&player, kind),
            ..planned.placed(kind, state.round)
        })
        .collect();
    // R20.14: a drop is placed after the packs bought, as its check gave
    // it; "from the battle on it is a pack like any other".
    let placed = bought
        .iter()
        .chain(&dropped)
        .map(|pack| PackId(pack.first_unit_id.0))
        .collect();
    player.packs.extend(bought);
    player.packs.extend(dropped);
    player.techs.extend_from_slice(&techs);
    prices::use_up_field_research(&mut player, techs.len());
    drops::count_bulk_order(&mut player, &plan.packs);
    player.next_unit_counter = next_unit_counter;
    player.gold = gold_after;
    player.beacon = beacon;
    player.spent.add(spent);
    Ok(AcceptedPlan {
        player,
        placed,
        gold_after,
    })
}

/// R8.22 step 1: at most `most_packs` packs, the player's packs per round
/// (R8.20, R20.20), each of a kind that exists and is not banned. Returns
/// the kinds of the packs, in the plan's order.
fn check_pack_count_and_kinds(
    state: &MatchState,
    most_packs: u32,
    packs: &[PlannedPack],
) -> Result<Vec<UnitKind>, PlanError> {
    if u32::try_from(packs.len()).map_or(true, |count| count > most_packs) {
        return Err(PlanError::of_whole_plan(PlanFault::PackCount));
    }
    packs
        .iter()
        .enumerate()
        .map(|(index, planned)| {
            planned
                .kind()
                .filter(|&kind| !is_banned(state, kind))
                .ok_or_else(|| PlanError::at_entry(PlanFault::Kind, index))
        })
        .collect()
}

/// R8.22 step 2, for `packs` and `dropped` together (R20.10): "each
/// list's unit IDs ascend, every one is at or above the player's next
/// free ID at the start of the round, and no two entries of the two lists
/// overlap". `kinds` holds the kinds of `packs`, and `dropped` the plan's
/// drops as their check gave them. A pack at fault fails as `unit_id`, a
/// drop as `drop`, each with its index. Returns the player's next free
/// counter: "the highest used plus 1".
fn check_unit_ids(
    player: &PlayerState,
    packs: &[PlannedPack],
    kinds: &[UnitKind],
    dropped: &[PlacedPack],
) -> Result<u32, PlanError> {
    let mut after_packs = player.next_unit_counter;
    for (index, (planned, &kind)) in packs.iter().zip(kinds).enumerate() {
        after_packs = counter_after_pack(player.slot, after_packs, planned.first_unit_id, kind)
            .ok_or_else(|| PlanError::at_entry(PlanFault::UnitId, index))?;
    }
    let mut after_drops = player.next_unit_counter;
    for (index, drop) in dropped.iter().enumerate() {
        let fault = || PlanError::at_entry(PlanFault::Drop, index);
        let after = counter_after_pack(player.slot, after_drops, drop.first_unit_id, drop.kind)
            .ok_or_else(fault)?;
        let first = drop.first_unit_id.counter();
        let meets_a_pack = packs.iter().zip(kinds).any(|(planned, &kind)| {
            let theirs = planned.first_unit_id.counter();
            first < theirs.saturating_add(pack(kind).size) && theirs < after
        });
        if meets_a_pack {
            return Err(fault());
        }
        after_drops = after;
    }
    Ok(after_packs.max(after_drops))
}

/// R8.22 step 2 for one pack of `kind` whose first unit is `first_unit_id`:
/// the ID carries the player's slot, its counter is at least `next_free`,
/// and the pack's last unit stays within the counters of bought packs
/// (R6.19). Returns the next free counter after the pack, or `None` when
/// the ID is not valid.
fn counter_after_pack(
    slot: Slot,
    next_free: u32,
    first_unit_id: UnitId,
    kind: UnitKind,
) -> Option<u32> {
    let first = first_unit_id.counter();
    let last = first.checked_add(pack(kind).size.checked_sub(1)?)?;
    let valid =
        first_unit_id.owner() == slot && first >= next_free && last <= UnitId::MAX_PACK_COUNTER;
    if valid { last.checked_add(1) } else { None }
}

/// R8.22 step 3, for `packs` and `dropped` together (R20.10): every
/// pack's placement is valid against the packs `player` holds, which is
/// the player as step 0 left them, and the packs before it in the plan;
/// every drop's against those, every pack of the plan and the drops before
/// it. A pack at fault fails as `placement`, a drop as `drop`, each with
/// its index.
fn check_placements(
    state: &MatchState,
    player: &PlayerState,
    packs: &[PlannedPack],
    kinds: &[UnitKind],
    dropped: &[PlacedPack],
) -> Result<(), PlanError> {
    for (index, (planned, &kind)) in packs.iter().zip(kinds).enumerate() {
        let earlier = packs.get(..index).unwrap_or_default();
        check_placement_for(
            state,
            player,
            earlier,
            kind,
            planned.centre,
            planned.rotated,
        )
        .map_err(|fault| PlanError::at_entry(PlanFault::Placement(fault), index))?;
    }
    for (index, drop) in dropped.iter().enumerate() {
        let before = dropped.get(..index).unwrap_or_default();
        let others = pack_boxes_of(player, packs).chain(before.iter().map(PlacedPack::pack_box));
        placement_clear_of(state, player.slot, others, &drop.pack_box())
            .map_err(|_| PlanError::at_entry(PlanFault::Drop, index))?;
    }
    Ok(())
}

/// R8.22 step 4: every tech can be bought, given what the player owns and
/// the techs before it in the plan. Returns the techs, in the plan's order.
fn check_techs(player: &PlayerState, techs: &[PlannedTech]) -> Result<Vec<OwnedTech>, PlanError> {
    let mut bought = Vec::new();
    for (index, planned) in techs.iter().enumerate() {
        let tech = check_tech(player, &bought, planned)
            .map_err(|fault| PlanError::at_entry(PlanFault::Tech(fault), index))?;
        bought.push(tech);
    }
    Ok(bought)
}

/// R8.22 step 4 for one tech: it applies to its kind, and the player owns
/// fewer than its levels for that kind (`bought` holds the plan's earlier
/// techs): 3 for a tech with levels, 1 for the rest (R8.1). A
/// pack of that kind is not needed: a tech stays owned when the last pack of
/// its kind is sold, and a sale leaves no trace in the plan (R8.25, Q151).
fn check_tech(
    player: &PlayerState,
    bought: &[OwnedTech],
    planned: &PlannedTech,
) -> Result<OwnedTech, TechFault> {
    let wanted = tech_for_kind(player, planned).ok_or(TechFault::NotForKind)?;
    let owned = player
        .techs
        .iter()
        .chain(bought)
        .filter(|&&owned| owned == wanted)
        .count();
    if owned >= usize::from(wanted.tech.levels()) {
        return Err(TechFault::AlreadyOwned);
    }
    Ok(wanted)
}

/// The tech and kind a plan's entry names, when both numbers exist and the
/// tech applies to the kind for `player`: by section 12.3, or by a
/// Cross-Training they hold (R20.18).
fn tech_for_kind(player: &PlayerState, planned: &PlannedTech) -> Option<OwnedTech> {
    let kind = UnitKind::from_number(planned.kind)?;
    let tech = Tech::from_number(planned.tech)?;
    tech_applies_for(player, kind, tech).then_some(OwnedTech { kind, tech })
}

/// R8.22 step 5: what the plan costs the player: the price of its packs,
/// techs and levels (R20.16) and the cost of the card taken, or `None` when
/// one of the sums does not fit. Step 5 takes their total from the player's
/// gold, and the statistics add them up (R18.12).
fn gold_spent(
    player: &PlayerState,
    bought_kinds: &[UnitKind],
    bought_techs: &[OwnedTech],
    bought_levels: &[UnitId],
    card_cost: u32,
) -> Option<GoldSpent> {
    Some(GoldSpent {
        units: packs_cost(player, bought_kinds)?,
        techs: prices::techs_price(player, bought_techs)?,
        levels: levels_cost(player, bought_levels)?,
        cards: card_cost,
    })
}

/// The summed price for `player` of one pack of each of `kinds` (section
/// 12.2, R20.16), or `None` when the sum does not fit.
fn packs_cost(player: &PlayerState, kinds: &[UnitKind]) -> Option<u32> {
    kinds.iter().try_fold(0u32, |cost, &kind| {
        cost.checked_add(prices::pack_price(player, kind))
    })
}

/// R8.24: the box of a pack: the rectangle centred on `centre` with the width
/// and height of section 12.2, swapped when rotated.
pub fn pack_box(kind: UnitKind, centre: Vec2, rotated: bool) -> Rect {
    let (width, height) = pack(kind).extent(rotated);
    let half = Vec2 {
        x: width.div_int(2),
        y: height.div_int(2),
    };
    Rect {
        min: centre - half,
        max: centre + half,
    }
}

impl PlacedPack {
    /// R8.24: the pack's box.
    pub fn pack_box(&self) -> Rect {
        pack_box(self.kind, self.centre, self.rotated)
    }
}

/// R8.24: whether two rectangles overlap: their interiors intersect; touching
/// edges do not overlap.
pub fn rects_overlap(a: &Rect, b: &Rect) -> bool {
    spans_overlap(a.min.x, a.max.x, b.min.x, b.max.x)
        && spans_overlap(a.min.y, a.max.y, b.min.y, b.max.y)
}

/// Whether the spans `a_from` to `a_to` and `b_from` to `b_to` share more
/// than a point: a span without a length shares nothing.
fn spans_overlap(a_from: Fx, a_to: Fx, b_from: Fx, b_to: Fx) -> bool {
    a_from.max(b_from) < a_to.min(b_to)
}

/// Whether `inner` lies wholly inside `outer`; touching its edge is allowed.
pub(super) fn rect_inside(inner: &Rect, outer: &Rect) -> bool {
    inner.min.x >= outer.min.x
        && inner.min.y >= outer.min.y
        && inner.max.x <= outer.max.x
        && inner.max.y <= outer.max.y
}

/// R8.24: whether the player in `slot` may place a pack of `kind` at
/// `centre`: against the deploy zone, the walls' blocked rectangles, the
/// packs the player in `state` holds, which are those of earlier rounds,
/// and `earlier`, the packs already in this round's plan.
///
/// The plan's own check asks [`check_placement_for`], of the player as
/// step 0 of R8.22 leaves them ([`player_for_plan`]); the two differ when
/// a plan sells or moves a pack of an earlier round (R20.23, R20.24).
pub fn check_placement(
    state: &MatchState,
    slot: Slot,
    earlier: &[PlannedPack],
    kind: UnitKind,
    centre: Vec2,
    rotated: bool,
) -> Result<(), PlacementFault> {
    let others = own_pack_boxes(state, slot, earlier);
    placement_clear_of(state, slot, others, &pack_box(kind, centre, rotated))
}

/// [`check_placement`] for `player`, who need not be the player `state`
/// holds in that slot: the packs to stay clear of are `player`'s. R8.22
/// step 3 asks it of the player as step 0 leaves them (R20.10).
pub fn check_placement_for(
    state: &MatchState,
    player: &PlayerState,
    earlier: &[PlannedPack],
    kind: UnitKind,
    centre: Vec2,
    rotated: bool,
) -> Result<(), PlacementFault> {
    let others = pack_boxes_of(player, earlier);
    let placed = pack_box(kind, centre, rotated);
    placement_clear_of(state, player.slot, others, &placed)
}

/// [`check_placement`] against any boxes: whether the player in `slot` may
/// place a pack of `kind` at `centre` with `others`, the boxes of their
/// other packs. A pack that is moved is checked so (R20.23), because it must
/// not be in its own way.
pub fn check_placement_with(
    state: &MatchState,
    slot: Slot,
    others: impl Iterator<Item = Rect>,
    kind: UnitKind,
    centre: Vec2,
    rotated: bool,
) -> Result<(), PlacementFault> {
    placement_clear_of(state, slot, others, &pack_box(kind, centre, rotated))
}

/// R8.24 for the box `placed` of a pack of the player in `slot`, in the
/// rule's order: inside the deploy zone, clear of `others`, the boxes of
/// the player's other packs, and clear of the walls.
fn placement_clear_of(
    state: &MatchState,
    slot: Slot,
    mut others: impl Iterator<Item = Rect>,
    placed: &Rect,
) -> Result<(), PlacementFault> {
    if !inside_deploy_zone(state, slot, placed) {
        return Err(PlacementFault::OutsideDeployZone);
    }
    if others.any(|other| rects_overlap(placed, &other)) {
        return Err(PlacementFault::OverlapsPack);
    }
    if overlaps_wall(state.wall_layout, placed) {
        return Err(PlacementFault::OverlapsWall);
    }
    Ok(())
}

/// Whether `placed` lies wholly inside the deploy zone of the seat of
/// `slot`. A slot without a seat in the layout has no zone.
fn inside_deploy_zone(state: &MatchState, slot: Slot, placed: &Rect) -> bool {
    layout(state.layout)
        .seat(slot)
        .is_some_and(|seat| rect_inside(placed, &seat.deploy_zone))
}

/// R8.24: the boxes a new pack of the player in `slot` must stay clear of:
/// those of the packs the player in `state` holds, which are those of
/// earlier rounds, then those of `earlier`, the packs already in this
/// round's plan, in their order. An entry of `earlier` whose kind does not
/// exist has no box. [`check_placement`] reads it, and so can a caller
/// looking for a free spot.
pub fn own_pack_boxes<'a>(
    state: &'a MatchState,
    slot: Slot,
    earlier: &'a [PlannedPack],
) -> impl Iterator<Item = Rect> + 'a {
    let from_earlier_rounds = state
        .player(slot)
        .into_iter()
        .flat_map(|player| &player.packs)
        .map(PlacedPack::pack_box);
    let from_this_plan = earlier.iter().filter_map(PlannedPack::pack_box);
    from_earlier_rounds.chain(from_this_plan)
}

/// [`own_pack_boxes`] for `player`, who need not be a player of a match
/// state: the boxes of the packs `player` holds, then those of `earlier`.
/// [`check_placement_for`] reads it.
pub fn pack_boxes_of<'a>(
    player: &'a PlayerState,
    earlier: &'a [PlannedPack],
) -> impl Iterator<Item = Rect> + 'a {
    let held = player.packs.iter().map(PlacedPack::pack_box);
    let from_this_plan = earlier.iter().filter_map(PlannedPack::pack_box);
    held.chain(from_this_plan)
}

/// Whether `placed` overlaps the blocked rectangle (R8.2) of a wall of the
/// wall layout in use.
pub(super) fn overlaps_wall(wall_layout_in_use: WallLayoutId, placed: &Rect) -> bool {
    wall_layout(wall_layout_in_use).is_some_and(|row| {
        row.walls
            .iter()
            .any(|wall| rects_overlap(placed, &blocked_rect(wall)))
    })
}

#[cfg(test)]
mod seam_tests;

#[cfg(test)]
mod tests {
    use super::{
        PlacementFault, PlanError, PlanFault, PlannedPack, PlannedTech, RoundPlan, TechFault,
        apply_plan, check_placement, pack_box, rects_overlap, validate_plan,
    };
    use crate::data::{LayoutId, Tech, UnitKind, WallLayoutId};
    use crate::num::{Fx, PackId, Rect, Slot, UnitId, Vec2};
    use crate::rules::match_state::test_support::{placed_pack, plan, planned_pack, planned_tech};
    use crate::rules::{MatchState, OwnedTech, PackTotals, PlacedPack, StatTotals, new_match};
    use crate::testing::{RAW_1, point};

    /// The highest counter of a unit from a bought pack (R6.19).
    const TOP_COUNTER: u32 = 8_388_607;

    fn rect(x_from: i32, y_from: i32, x_to: i32, y_to: i32) -> Rect {
        Rect {
            min: point(x_from, y_from),
            max: point(x_to, y_to),
        }
    }

    /// `p` moved by raw amounts: the smallest steps an `Fx` can make.
    fn nudged(p: Vec2, dx_raw: i32, dy_raw: i32) -> Vec2 {
        Vec2 {
            x: p.x + Fx::from_raw(dx_raw),
            y: p.y + Fx::from_raw(dy_raw),
        }
    }

    fn rejected(fault: PlanFault, index: Option<u32>) -> Result<u32, PlanError> {
        Err(PlanError { fault, index })
    }

    /// A duel in round 1 in which both players hold `gold`.
    fn duel(wall_layout: WallLayoutId, gold: u32) -> MatchState {
        let mut state = new_match(LayoutId::Duel, wall_layout);
        state.round = 1;
        for player in &mut state.players {
            player.gold = gold;
        }
        state
    }

    fn open_duel(gold: u32) -> MatchState {
        duel(WallLayoutId::NONE, gold)
    }

    /// A Sniper pack of player 0: one unit, cost 100, box 20 x 20.
    fn sniper(counter: u32, centre: Vec2) -> PlannedPack {
        planned_pack(UnitKind::Sniper, 0, counter, centre)
    }

    /// A Strikers pack of player 0: three units, cost 200, box 70 x 20.
    fn strikers(counter: u32, centre: Vec2) -> PlannedPack {
        planned_pack(UnitKind::Striker, 0, counter, centre)
    }

    /// The state after player 0 placed Strikers (units 1 to 3) at (400, 480)
    /// in round 1; it is now round 2 and both players hold `gold`.
    fn duel_with_strikers(gold: u32) -> MatchState {
        let mut state = open_duel(gold);
        state.round = 2;
        state.players[0].packs = vec![placed_pack(UnitKind::Striker, 0, 1, point(400, 480), 1)];
        state.players[0].next_unit_counter = 4;
        state
    }

    fn owned(kind: UnitKind, tech: Tech) -> OwnedTech {
        OwnedTech { kind, tech }
    }

    fn place(
        state: &MatchState,
        slot: u8,
        kind: UnitKind,
        centre: Vec2,
    ) -> Result<(), PlacementFault> {
        check_placement(state, Slot(slot), &[], kind, centre, false)
    }

    // The pack's box (R8.24, section 12.2).

    #[test]
    fn r8_24_a_packs_box_is_centred_and_has_the_width_and_height_of_its_row() {
        // Strikers are 70 x 20; a Sniper is 20 x 20.
        assert_eq!(
            pack_box(UnitKind::Striker, point(400, 480), false),
            rect(365, 470, 435, 490)
        );
        assert_eq!(
            pack_box(UnitKind::Sniper, point(10, 10), false),
            rect(0, 0, 20, 20)
        );
        // Chaff are 72.5 x 35: half of that is 36.25 and 17.5.
        assert_eq!(
            pack_box(UnitKind::Chaff, point(100, 100), false),
            Rect {
                min: Vec2 {
                    x: Fx::from_decimal(6_375, 100),
                    y: Fx::from_decimal(825, 10),
                },
                max: Vec2 {
                    x: Fx::from_decimal(13_625, 100),
                    y: Fx::from_decimal(1_175, 10),
                },
            }
        );
    }

    #[test]
    fn r8_24_a_rotated_pack_swaps_width_and_height() {
        assert_eq!(
            pack_box(UnitKind::Striker, point(400, 480), true),
            rect(390, 445, 410, 515)
        );
        // Dragoons are 142.5 x 30; rotated, 30 x 142.5.
        let centre = Vec2 {
            x: Fx::from_int(15),
            y: Fx::from_decimal(7_125, 100),
        };
        assert_eq!(
            pack_box(UnitKind::Dragoon, centre, true),
            Rect {
                min: point(0, 0),
                max: Vec2 {
                    x: Fx::from_int(30),
                    y: Fx::from_decimal(1_425, 10),
                },
            }
        );
        // A square box is the same either way.
        assert_eq!(
            pack_box(UnitKind::Sniper, point(10, 10), true),
            rect(0, 0, 20, 20)
        );
    }

    // Overlap (R8.24).

    #[test]
    fn r8_24_rectangles_overlap_when_their_interiors_intersect() {
        let a = rect(0, 0, 10, 10);
        assert!(rects_overlap(&a, &rect(5, 5, 15, 15)));
        assert!(rects_overlap(&rect(5, 5, 15, 15), &a));
        assert!(rects_overlap(&a, &a));
        assert!(rects_overlap(&a, &rect(2, 2, 4, 4)));
        assert!(rects_overlap(&rect(2, 2, 4, 4), &a));
        // A cross: neither holds a corner of the other.
        assert!(rects_overlap(&rect(0, 4, 10, 6), &rect(4, 0, 6, 10)));
    }

    #[test]
    fn r8_24_touching_edges_do_not_overlap() {
        let a = rect(0, 0, 10, 10);
        for other in [
            rect(10, 0, 20, 10),
            rect(-10, 0, 0, 10),
            rect(0, 10, 10, 20),
            rect(0, -10, 10, 0),
            rect(10, 10, 20, 20),
            rect(-10, -10, 0, 0),
        ] {
            assert!(!rects_overlap(&a, &other), "{other:?}");
            assert!(!rects_overlap(&other, &a), "{other:?}");
        }
    }

    #[test]
    fn r8_24_rectangles_apart_do_not_overlap() {
        let a = rect(0, 0, 10, 10);
        // Beside each other in x but not in y, and the other way round.
        assert!(!rects_overlap(&a, &rect(0, 11, 10, 20)));
        assert!(!rects_overlap(&a, &rect(30, 0, 40, 10)));
        assert!(!rects_overlap(&a, &rect(30, 30, 40, 40)));
    }

    #[test]
    fn r8_24_the_smallest_shared_area_is_an_overlap() {
        let a = rect(0, 0, 10, 10);
        let mut other = rect(10, 0, 20, 10);
        other.min.x -= RAW_1;
        assert!(rects_overlap(&a, &other));
        assert!(rects_overlap(&other, &a));
        let mut below = rect(0, 10, 10, 20);
        below.min.y -= RAW_1;
        assert!(rects_overlap(&a, &below));
    }

    #[test]
    fn r8_24_a_rectangle_without_an_interior_overlaps_nothing() {
        let a = rect(0, 0, 10, 10);
        let line = rect(5, 2, 5, 8);
        let dot = rect(5, 5, 5, 5);
        assert!(!rects_overlap(&a, &line));
        assert!(!rects_overlap(&line, &a));
        assert!(!rects_overlap(&a, &dot));
        assert!(!rects_overlap(&dot, &a));
    }

    // Valid placement (R8.24).

    #[test]
    fn r8_24_a_box_on_the_edge_of_the_deploy_zone_is_inside() {
        // Player 0's zone is x 0 to 1,000, y 0 to 3,500; the box is 20 x 20.
        let state = open_duel(0);
        for centre in [
            point(10, 10),
            point(990, 10),
            point(10, 3_490),
            point(990, 3_490),
            point(400, 480),
        ] {
            assert_eq!(place(&state, 0, UnitKind::Sniper, centre), Ok(()));
        }
    }

    #[test]
    fn r8_24_a_box_past_any_edge_of_the_deploy_zone_is_refused() {
        let state = open_duel(0);
        for centre in [
            nudged(point(10, 10), -1, 0),
            nudged(point(10, 10), 0, -1),
            nudged(point(990, 3_490), 1, 0),
            nudged(point(990, 3_490), 0, 1),
            point(1_500, 480),
            point(-100, 480),
            point(400, 4_000),
        ] {
            assert_eq!(
                place(&state, 0, UnitKind::Sniper, centre),
                Err(PlacementFault::OutsideDeployZone),
                "{centre:?}"
            );
        }
    }

    #[test]
    fn r8_24_each_player_places_in_their_own_zone() {
        // Player 1's zone is x 1,000 to 2,000, y 0 to 3,500.
        let state = open_duel(0);
        assert_eq!(place(&state, 1, UnitKind::Sniper, point(1_010, 10)), Ok(()));
        assert_eq!(
            place(&state, 1, UnitKind::Sniper, point(1_990, 3_490)),
            Ok(())
        );
        assert_eq!(
            place(&state, 1, UnitKind::Sniper, nudged(point(1_010, 10), -1, 0)),
            Err(PlacementFault::OutsideDeployZone)
        );
        assert_eq!(
            place(&state, 1, UnitKind::Sniper, point(400, 480)),
            Err(PlacementFault::OutsideDeployZone)
        );
        assert_eq!(
            place(&state, 0, UnitKind::Sniper, point(1_010, 10)),
            Err(PlacementFault::OutsideDeployZone)
        );
    }

    #[test]
    fn r8_24_a_seat_of_test_8_has_its_own_zone() {
        // Slot 5: x 420 to 840, y 480 to 960.
        let state = new_match(LayoutId::Test8, WallLayoutId::NONE);
        assert_eq!(place(&state, 5, UnitKind::Sniper, point(430, 490)), Ok(()));
        assert_eq!(place(&state, 5, UnitKind::Sniper, point(830, 950)), Ok(()));
        for centre in [
            nudged(point(430, 490), -1, 0),
            nudged(point(430, 490), 0, -1),
            nudged(point(830, 950), 1, 0),
            nudged(point(830, 950), 0, 1),
        ] {
            assert_eq!(
                place(&state, 5, UnitKind::Sniper, centre),
                Err(PlacementFault::OutsideDeployZone),
                "{centre:?}"
            );
        }
    }

    #[test]
    fn r8_24_a_rotated_pack_is_checked_with_its_swapped_box() {
        // Dragoons are 142.5 wide and 30 high. Centred 15 from the left edge
        // they fit only when rotated.
        let state = open_duel(0);
        let centre = point(15, 480);
        assert_eq!(
            check_placement(&state, Slot(0), &[], UnitKind::Dragoon, centre, true),
            Ok(())
        );
        assert_eq!(
            check_placement(&state, Slot(0), &[], UnitKind::Dragoon, centre, false),
            Err(PlacementFault::OutsideDeployZone)
        );
    }

    #[test]
    fn r8_24_a_box_may_touch_a_pack_from_an_earlier_round_but_not_overlap_it() {
        // The placed Strikers' box is x 365 to 435, y 470 to 490. Another
        // Strikers box (70 x 20) at (330, 480) is x 295 to 365 and touches it
        // from the left; one at (400, 500) is y 490 to 510 and touches it
        // from below.
        let state = duel_with_strikers(0);
        assert_eq!(place(&state, 0, UnitKind::Striker, point(330, 480)), Ok(()));
        assert_eq!(place(&state, 0, UnitKind::Striker, point(400, 500)), Ok(()));
        assert_eq!(
            place(&state, 0, UnitKind::Striker, nudged(point(330, 480), 1, 0)),
            Err(PlacementFault::OverlapsPack)
        );
        assert_eq!(
            place(&state, 0, UnitKind::Striker, nudged(point(400, 500), 0, -1)),
            Err(PlacementFault::OverlapsPack)
        );
        assert_eq!(
            place(&state, 0, UnitKind::Sniper, point(400, 480)),
            Err(PlacementFault::OverlapsPack)
        );
    }

    #[test]
    fn r8_24_a_box_may_touch_an_earlier_pack_of_this_plan_but_not_overlap_it() {
        let state = open_duel(0);
        let earlier = [sniper(1, point(100, 100)), strikers(2, point(400, 480))];
        let check =
            |centre| check_placement(&state, Slot(0), &earlier, UnitKind::Sniper, centre, false);
        // The Sniper's box is x 90 to 110; the Strikers' is x 365 to 435.
        assert_eq!(check(point(120, 100)), Ok(()));
        assert_eq!(
            check(nudged(point(120, 100), -1, 0)),
            Err(PlacementFault::OverlapsPack)
        );
        assert_eq!(check(point(445, 480)), Ok(()));
        assert_eq!(
            check(nudged(point(445, 480), -1, 0)),
            Err(PlacementFault::OverlapsPack)
        );
    }

    #[test]
    fn r8_24_a_rotated_earlier_pack_blocks_with_its_swapped_box() {
        // Strikers rotated at (400, 480): x 390 to 410, y 445 to 515.
        let state = open_duel(0);
        let mut upright = strikers(1, point(400, 480));
        upright.rotated = true;
        let check =
            |centre| check_placement(&state, Slot(0), &[upright], UnitKind::Sniper, centre, false);
        assert_eq!(check(point(420, 480)), Ok(()));
        assert_eq!(check(point(400, 500)), Err(PlacementFault::OverlapsPack));

        let mut placed = duel_with_strikers(0);
        placed.players[0].packs[0].rotated = true;
        assert_eq!(place(&placed, 0, UnitKind::Sniper, point(420, 480)), Ok(()));
        assert_eq!(
            place(&placed, 0, UnitKind::Sniper, point(400, 500)),
            Err(PlacementFault::OverlapsPack)
        );
    }

    #[test]
    fn r8_24_only_packs_of_the_same_owner_count() {
        // A state made by hand: player 1 holds a pack where player 0 places.
        let mut state = open_duel(0);
        state.players[1].packs = vec![placed_pack(UnitKind::Sniper, 1, 1, point(400, 480), 1)];
        assert_eq!(place(&state, 0, UnitKind::Sniper, point(400, 480)), Ok(()));
    }

    #[test]
    fn r8_24_a_box_may_touch_a_walls_blocked_rectangle_but_not_overlap_it() {
        // Centre block (1,000, 1,750, 85, 165), grown by 15: x 900 to 1,100,
        // y 1,570 to 1,930. The cells with their centres inside are columns
        // 90 to 109 and rows 157 to 192, so the blocked rectangle runs from
        // (900, 1,570) to raw 1 short of (1,100, 1,930).
        let state = duel(WallLayoutId(1), 0);
        // Left of it: the box ends at x 900.
        assert_eq!(
            place(&state, 0, UnitKind::Sniper, point(890, 1_750)),
            Ok(())
        );
        assert_eq!(
            place(&state, 0, UnitKind::Sniper, nudged(point(890, 1_750), 1, 0)),
            Err(PlacementFault::OverlapsWall)
        );
        // Above it: the box ends at y 1,570.
        assert_eq!(
            place(&state, 0, UnitKind::Sniper, point(920, 1_560)),
            Ok(())
        );
        assert_eq!(
            place(&state, 0, UnitKind::Sniper, nudged(point(920, 1_560), 0, 1)),
            Err(PlacementFault::OverlapsWall)
        );
        // Right of it, for player 1: the rectangle's edge is raw 1 short of
        // 1,100, so a box that starts there only touches it.
        assert_eq!(
            place(&state, 1, UnitKind::Sniper, point(1_110, 1_750)),
            Ok(())
        );
        assert_eq!(
            place(
                &state,
                1,
                UnitKind::Sniper,
                nudged(point(1_110, 1_750), -1, 0)
            ),
            Ok(())
        );
        assert_eq!(
            place(
                &state,
                1,
                UnitKind::Sniper,
                nudged(point(1_110, 1_750), -2, 0)
            ),
            Err(PlacementFault::OverlapsWall)
        );
        // Below it: the same at y 1,930.
        assert_eq!(
            place(&state, 1, UnitKind::Sniper, point(1_020, 1_940)),
            Ok(())
        );
        assert_eq!(
            place(
                &state,
                1,
                UnitKind::Sniper,
                nudged(point(1_020, 1_940), 0, -2)
            ),
            Err(PlacementFault::OverlapsWall)
        );
        // On the wall itself, inside the zone.
        assert_eq!(
            place(&state, 1, UnitKind::Sniper, point(1_010, 1_750)),
            Err(PlacementFault::OverlapsWall)
        );
    }

    #[test]
    fn r8_24_every_wall_of_the_layout_is_checked() {
        // Two pillars: the blocked rectangles are x 920 to 1,080 with y 910
        // to 1,190 and y 2,310 to 2,590 (each far edge raw 1 short).
        let state = duel(WallLayoutId(2), 0);
        assert_eq!(
            place(&state, 0, UnitKind::Sniper, point(930, 1_050)),
            Err(PlacementFault::OverlapsWall)
        );
        assert_eq!(
            place(&state, 0, UnitKind::Sniper, point(930, 2_450)),
            Err(PlacementFault::OverlapsWall)
        );
        // A box that ends at x 920 touches the second pillar's rectangle; one
        // between the pillars, at y 1,750, is clear of both.
        assert_eq!(
            place(&state, 0, UnitKind::Sniper, point(910, 2_450)),
            Ok(())
        );
        assert_eq!(
            place(&state, 0, UnitKind::Sniper, point(930, 1_750)),
            Ok(())
        );
    }

    #[test]
    fn r8_24_walls_that_are_not_mirrored_block_each_side_differently() {
        // Offset pair: (940, 1,400, 40, 125), grown by 15, is x 885 to 995,
        // y 1,260 to 1,540 and blocks x 880 to 1,000, y 1,260 to 1,540;
        // (1,060, 2,100, 40, 125) is x 1,005 to 1,115, y 1,960 to 2,240 and
        // blocks x 1,000 to 1,120, y 1,960 to 2,240 (each far edge raw 1
        // short). The upper wall stands in player 0's half and the lower one
        // in player 1's, each reaching the centre line at x 1,000.
        let state = duel(WallLayoutId(4), 0);
        // Player 0, left of the upper wall: the box ends at x 880.
        assert_eq!(
            place(&state, 0, UnitKind::Sniper, point(870, 1_400)),
            Ok(())
        );
        assert_eq!(
            place(&state, 0, UnitKind::Sniper, nudged(point(870, 1_400), 1, 0)),
            Err(PlacementFault::OverlapsWall)
        );
        // Above the upper wall: the box ends at y 1,260.
        assert_eq!(
            place(&state, 0, UnitKind::Sniper, point(930, 1_250)),
            Ok(())
        );
        assert_eq!(
            place(&state, 0, UnitKind::Sniper, nudged(point(930, 1_250), 0, 1)),
            Err(PlacementFault::OverlapsWall)
        );
        // Player 0 beside the centre line: on the upper wall, and clear of
        // the lower one, which starts at x 1,000.
        assert_eq!(
            place(&state, 0, UnitKind::Sniper, point(990, 1_400)),
            Err(PlacementFault::OverlapsWall)
        );
        assert_eq!(
            place(&state, 0, UnitKind::Sniper, point(990, 2_100)),
            Ok(())
        );
        // Player 1: the upper wall ends raw 1 short of x 1,000, so a box from
        // the zone's edge only touches it; the lower wall is in their half.
        assert_eq!(
            place(&state, 1, UnitKind::Sniper, point(1_010, 1_400)),
            Ok(())
        );
        assert_eq!(
            place(&state, 1, UnitKind::Sniper, point(1_010, 2_100)),
            Err(PlacementFault::OverlapsWall)
        );
        // Between the two walls (y 1,540 to 1,960).
        assert_eq!(
            place(&state, 1, UnitKind::Sniper, point(1_010, 1_750)),
            Ok(())
        );
        // Right of the lower wall: the box starts at x 1,120.
        assert_eq!(
            place(&state, 1, UnitKind::Sniper, point(1_130, 2_100)),
            Ok(())
        );
        assert_eq!(
            place(
                &state,
                1,
                UnitKind::Sniper,
                nudged(point(1_130, 2_100), -2, 0)
            ),
            Err(PlacementFault::OverlapsWall)
        );
    }

    #[test]
    fn r8_24_a_box_with_a_fractional_half_width_may_touch_the_zone_edge() {
        // Chaff are 72.5 x 35: centred on (36.25, 17.5) the box touches the
        // left and the top edge of player 0's zone.
        let state = open_duel(0);
        let corner = Vec2 {
            x: Fx::from_raw(36 * 65_536 + 16_384),
            y: Fx::from_raw(17 * 65_536 + 32_768),
        };
        assert_eq!(place(&state, 0, UnitKind::Chaff, corner), Ok(()));
        assert_eq!(
            place(&state, 0, UnitKind::Chaff, nudged(corner, -1, 0)),
            Err(PlacementFault::OutsideDeployZone)
        );
        assert_eq!(
            place(&state, 0, UnitKind::Chaff, nudged(corner, 0, -1)),
            Err(PlacementFault::OutsideDeployZone)
        );
    }

    #[test]
    fn r8_24_without_a_wall_layout_no_wall_is_in_the_way() {
        // Where the centre block's blocked rectangle (x 900 to 1,100, y
        // 1,570 to 1,930) would be, on either side of the centre line.
        let state = open_duel(0);
        assert_eq!(
            place(&state, 0, UnitKind::Sniper, point(920, 1_750)),
            Ok(())
        );
        assert_eq!(
            place(&state, 1, UnitKind::Sniper, point(1_010, 1_750)),
            Ok(())
        );
    }

    #[test]
    fn r8_24_a_wall_layout_number_outside_the_table_has_no_walls() {
        // A state made by hand: section 12.5 has the wall layouts 1 to 5.
        let state = duel(WallLayoutId(6), 0);
        assert_eq!(place(&state, 0, UnitKind::Sniper, point(440, 840)), Ok(()));
    }

    #[test]
    fn r8_24_the_zone_is_named_before_a_pack_and_a_pack_before_a_wall() {
        let mut state = duel(WallLayoutId(1), 0);
        // The centre block's blocked rectangle is x 900 to 1,100, y 1,570 to
        // 1,930. Strikers at (855, 1,750): x 820 to 890, clear of the wall at
        // 900.
        state.players[0].packs = vec![placed_pack(UnitKind::Striker, 0, 1, point(855, 1_750), 1)];
        // x 985 to 1,005: over the zone's edge at 1,000 and over the wall.
        assert_eq!(
            place(&state, 0, UnitKind::Sniper, point(995, 1_750)),
            Err(PlacementFault::OutsideDeployZone)
        );
        // x 875 to 945: over the placed pack and over the wall.
        assert_eq!(
            place(&state, 0, UnitKind::Striker, point(910, 1_755)),
            Err(PlacementFault::OverlapsPack)
        );
        // x 890 to 960: it touches the pack, and is over the wall only.
        assert_eq!(
            place(&state, 0, UnitKind::Striker, point(925, 1_750)),
            Err(PlacementFault::OverlapsWall)
        );
    }

    #[test]
    fn r8_24_a_slot_without_a_seat_has_no_zone_to_place_in() {
        let state = open_duel(0);
        assert_eq!(
            place(&state, 2, UnitKind::Sniper, point(400, 480)),
            Err(PlacementFault::OutsideDeployZone)
        );
    }

    #[test]
    fn r8_24_an_earlier_entry_with_an_unknown_kind_has_no_box() {
        let state = open_duel(0);
        let mut unknown = sniper(1, point(400, 480));
        unknown.kind = 16;
        assert_eq!(
            check_placement(
                &state,
                Slot(0),
                &[unknown],
                UnitKind::Sniper,
                point(400, 480),
                false
            ),
            Ok(())
        );
    }

    // Validating a plan (R8.22).

    #[test]
    fn r8_22_an_empty_plan_is_valid_and_keeps_the_gold() {
        assert_eq!(
            validate_plan(&open_duel(200), Slot(0), &RoundPlan::default()),
            Ok(200)
        );
        assert_eq!(
            validate_plan(&open_duel(0), Slot(1), &RoundPlan::default()),
            Ok(0)
        );
    }

    #[test]
    fn r8_22_step_1_three_packs_are_allowed() {
        let packs = [
            sniper(1, point(100, 100)),
            sniper(2, point(100, 200)),
            sniper(3, point(100, 300)),
        ];
        assert_eq!(
            validate_plan(&open_duel(300), Slot(0), &plan(&packs, &[])),
            Ok(0)
        );
    }

    #[test]
    fn r8_22_step_1_a_fourth_pack_is_refused() {
        let packs = [
            sniper(1, point(100, 100)),
            sniper(2, point(100, 200)),
            sniper(3, point(100, 300)),
            sniper(4, point(100, 400)),
        ];
        assert_eq!(
            validate_plan(&open_duel(1_000), Slot(0), &plan(&packs, &[])),
            rejected(PlanFault::PackCount, None)
        );
    }

    #[test]
    fn r8_22_step_1_the_pack_count_comes_before_the_kinds() {
        let mut unknown = sniper(1, point(100, 100));
        unknown.kind = 99;
        assert_eq!(
            validate_plan(&open_duel(1_000), Slot(0), &plan(&[unknown; 4], &[])),
            rejected(PlanFault::PackCount, None)
        );
    }

    #[test]
    fn r8_22_step_1_a_kind_must_be_one_of_the_16_that_can_be_bought() {
        // Kind 15, the Summoner (cost 300), is the last one; 16 is the
        // Thrall, which no one buys (R21.12).
        let last_kind = planned_pack(UnitKind::Summoner, 0, 1, point(100, 100));
        assert_eq!(last_kind.kind, 15);
        assert_eq!(
            validate_plan(&open_duel(300), Slot(0), &plan(&[last_kind], &[])),
            Ok(0)
        );
        for number in [16, 17, 200, 255] {
            let mut unknown = sniper(2, point(100, 200));
            unknown.kind = number;
            assert_eq!(
                validate_plan(
                    &open_duel(1_000),
                    Slot(0),
                    &plan(&[sniper(1, point(100, 100)), unknown], &[])
                ),
                rejected(PlanFault::Kind, Some(1)),
                "kind {number}"
            );
        }
    }

    #[test]
    fn r8_22_step_1_a_banned_kind_cannot_be_bought() {
        let mut state = open_duel(1_000);
        state.banned = vec![UnitKind::Striker, UnitKind::Sniper];
        let chaff = planned_pack(UnitKind::Chaff, 0, 1, point(100, 100));
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[chaff], &[])),
            Ok(900)
        );
        assert_eq!(
            validate_plan(
                &state,
                Slot(0),
                &plan(&[chaff, sniper(19, point(100, 300))], &[])
            ),
            rejected(PlanFault::Kind, Some(1))
        );
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[strikers(1, point(400, 480))], &[])),
            rejected(PlanFault::Kind, Some(0))
        );
        // The ban holds for every player.
        let theirs = planned_pack(UnitKind::Sniper, 1, 1, point(1_260, 480));
        assert_eq!(
            validate_plan(&state, Slot(1), &plan(&[theirs], &[])),
            rejected(PlanFault::Kind, Some(0))
        );
    }

    #[test]
    fn r8_22_every_kind_is_checked_before_any_unit_id() {
        let wrong_owner = planned_pack(UnitKind::Sniper, 1, 1, point(100, 100));
        let mut unknown = sniper(2, point(100, 200));
        unknown.kind = 99;
        assert_eq!(
            validate_plan(
                &open_duel(1_000),
                Slot(0),
                &plan(&[wrong_owner, unknown], &[])
            ),
            rejected(PlanFault::Kind, Some(1))
        );
    }

    #[test]
    fn r8_22_step_2_a_unit_id_carries_the_players_slot() {
        let state = open_duel(1_000);
        let of_slot_1 = planned_pack(UnitKind::Sniper, 1, 1, point(100, 100));
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[of_slot_1], &[])),
            rejected(PlanFault::UnitId, Some(0))
        );
        let of_slot_0 = planned_pack(UnitKind::Sniper, 0, 1, point(1_500, 100));
        assert_eq!(
            validate_plan(&state, Slot(1), &plan(&[of_slot_0], &[])),
            rejected(PlanFault::UnitId, Some(0))
        );
        let own = planned_pack(UnitKind::Sniper, 1, 1, point(1_500, 100));
        assert_eq!(own.first_unit_id, UnitId(0x0100_0001));
        assert_eq!(validate_plan(&state, Slot(1), &plan(&[own], &[])), Ok(900));
    }

    #[test]
    fn r8_22_step_2_the_first_counter_of_a_match_is_at_least_1() {
        // Counter 0 of slot 0 is ID 0, "no unit".
        let state = open_duel(1_000);
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[sniper(0, point(100, 100))], &[])),
            rejected(PlanFault::UnitId, Some(0))
        );
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[sniper(1, point(100, 100))], &[])),
            Ok(900)
        );
    }

    #[test]
    fn r8_22_step_2_a_counter_may_not_reuse_one_of_an_earlier_round() {
        // The Strikers of round 1 took counters 1 to 3: the next free is 4.
        let state = duel_with_strikers(1_000);
        for counter in [1, 3] {
            assert_eq!(
                validate_plan(
                    &state,
                    Slot(0),
                    &plan(&[sniper(counter, point(100, 100))], &[])
                ),
                rejected(PlanFault::UnitId, Some(0))
            );
        }
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[sniper(4, point(100, 100))], &[])),
            Ok(900)
        );
    }

    #[test]
    fn r8_22_step_2_a_counter_may_not_reuse_one_of_an_earlier_pack_of_the_plan() {
        // After a pack, the next free counter is that pack's counter + its
        // size: Strikers at 1 take 1, 2 and 3.
        let state = open_duel(1_000);
        let first = strikers(1, point(400, 480));
        assert_eq!(
            validate_plan(
                &state,
                Slot(0),
                &plan(&[first, sniper(3, point(100, 100))], &[])
            ),
            rejected(PlanFault::UnitId, Some(1))
        );
        assert_eq!(
            validate_plan(
                &state,
                Slot(0),
                &plan(&[first, sniper(4, point(100, 100))], &[])
            ),
            Ok(700)
        );
    }

    #[test]
    fn r8_22_step_2_counters_may_leave_gaps() {
        // A sale or an undo leaves counters that are never used (R8.25).
        let state = open_duel(1_000);
        let packs = [strikers(10, point(400, 480)), sniper(500, point(100, 100))];
        assert_eq!(validate_plan(&state, Slot(0), &plan(&packs, &[])), Ok(700));
    }

    #[test]
    fn r8_22_step_2_the_last_unit_of_a_pack_has_at_most_counter_8388607() {
        let state = open_duel(1_000);
        // Strikers have 3 units: 8,388,605 to 8,388,607 fit.
        assert_eq!(
            validate_plan(
                &state,
                Slot(0),
                &plan(&[strikers(TOP_COUNTER - 2, point(400, 480))], &[])
            ),
            Ok(800)
        );
        assert_eq!(
            validate_plan(
                &state,
                Slot(0),
                &plan(&[strikers(TOP_COUNTER - 1, point(400, 480))], &[])
            ),
            rejected(PlanFault::UnitId, Some(0))
        );
        assert_eq!(
            validate_plan(
                &state,
                Slot(0),
                &plan(&[sniper(TOP_COUNTER, point(100, 100))], &[])
            ),
            Ok(900)
        );
        for counter in [TOP_COUNTER + 1, 0xFF_FFFF] {
            assert_eq!(
                validate_plan(
                    &state,
                    Slot(0),
                    &plan(&[sniper(counter, point(100, 100))], &[])
                ),
                rejected(PlanFault::UnitId, Some(0))
            );
        }
    }

    #[test]
    fn r8_22_step_2_no_counter_is_left_after_the_highest() {
        let state = open_duel(1_000);
        let packs = [
            sniper(TOP_COUNTER, point(100, 100)),
            sniper(TOP_COUNTER, point(100, 200)),
        ];
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&packs, &[])),
            rejected(PlanFault::UnitId, Some(1))
        );
    }

    #[test]
    fn r8_22_every_unit_id_is_checked_before_any_placement() {
        let outside = sniper(1, point(-50, -50));
        let wrong_owner = planned_pack(UnitKind::Sniper, 1, 2, point(100, 100));
        assert_eq!(
            validate_plan(
                &open_duel(1_000),
                Slot(0),
                &plan(&[outside, wrong_owner], &[])
            ),
            rejected(PlanFault::UnitId, Some(1))
        );
    }

    #[test]
    fn r8_22_step_3_a_pack_outside_the_deploy_zone_is_refused() {
        let packs = [sniper(1, point(100, 100)), sniper(2, point(5, 5))];
        assert_eq!(
            validate_plan(&open_duel(1_000), Slot(0), &plan(&packs, &[])),
            rejected(
                PlanFault::Placement(PlacementFault::OutsideDeployZone),
                Some(1)
            )
        );
    }

    #[test]
    fn r8_22_step_3_a_pack_over_an_earlier_pack_of_the_plan_is_refused() {
        let state = open_duel(1_000);
        let first = sniper(1, point(100, 100));
        assert_eq!(
            validate_plan(
                &state,
                Slot(0),
                &plan(&[first, sniper(2, point(110, 110))], &[])
            ),
            rejected(PlanFault::Placement(PlacementFault::OverlapsPack), Some(1))
        );
        // Touching is allowed.
        assert_eq!(
            validate_plan(
                &state,
                Slot(0),
                &plan(&[first, sniper(2, point(120, 100))], &[])
            ),
            Ok(800)
        );
        // The third pack is checked against the first as well.
        let packs = [
            first,
            sniper(2, point(300, 300)),
            sniper(3, point(100, 100)),
        ];
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&packs, &[])),
            rejected(PlanFault::Placement(PlacementFault::OverlapsPack), Some(2))
        );
    }

    #[test]
    fn r8_22_step_3_a_pack_over_a_pack_from_an_earlier_round_is_refused() {
        let state = duel_with_strikers(1_000);
        let packs = [sniper(4, point(100, 100)), sniper(5, point(430, 480))];
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&packs, &[])),
            rejected(PlanFault::Placement(PlacementFault::OverlapsPack), Some(1))
        );
    }

    #[test]
    fn r8_22_step_3_a_pack_on_or_too_close_to_a_wall_is_refused() {
        // Centre block: blocked from x 900 on, for y 1,570 to 1,930 (see the
        // placement tests).
        let state = duel(WallLayoutId(1), 1_000);
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[sniper(1, point(920, 1_750))], &[])),
            rejected(PlanFault::Placement(PlacementFault::OverlapsWall), Some(0))
        );
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[sniper(1, point(890, 1_750))], &[])),
            Ok(900)
        );
    }

    #[test]
    fn r8_22_step_3_a_rotated_pack_is_checked_with_its_swapped_box() {
        // Dragoons (4 units, cost 200) are 142.5 wide and 30 high. Centred 15
        // from the left edge they fit only when rotated.
        let state = open_duel(1_000);
        let mut dragoons = planned_pack(UnitKind::Dragoon, 0, 1, point(15, 480));
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[dragoons], &[])),
            rejected(
                PlanFault::Placement(PlacementFault::OutsideDeployZone),
                Some(0)
            )
        );
        dragoons.rotated = true;
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[dragoons], &[])),
            Ok(800)
        );
        // Rotated, their box is x 0 to 30: a later pack of the plan may touch
        // it at x 30 but not reach into it.
        assert_eq!(
            validate_plan(
                &state,
                Slot(0),
                &plan(&[dragoons, sniper(5, point(40, 480))], &[])
            ),
            Ok(700)
        );
        assert_eq!(
            validate_plan(
                &state,
                Slot(0),
                &plan(&[dragoons, sniper(5, point(20, 480))], &[])
            ),
            rejected(PlanFault::Placement(PlacementFault::OverlapsPack), Some(1))
        );
    }

    #[test]
    fn r8_22_placements_are_checked_before_techs() {
        let outside = sniper(1, point(5, 5));
        let unknown_tech = PlannedTech { kind: 7, tech: 0 };
        assert_eq!(
            validate_plan(
                &open_duel(1_000),
                Slot(0),
                &plan(&[outside], &[unknown_tech])
            ),
            rejected(
                PlanFault::Placement(PlacementFault::OutsideDeployZone),
                Some(0)
            )
        );
    }

    #[test]
    fn r8_22_step_4_a_tech_number_must_be_one_of_the_40() {
        let state = duel_with_strikers(1_000);
        for number in [0, 41, 255] {
            let unknown = PlannedTech {
                kind: UnitKind::Striker as u8,
                tech: number,
            };
            assert_eq!(
                validate_plan(&state, Slot(0), &plan(&[], &[unknown])),
                rejected(PlanFault::Tech(TechFault::NotForKind), Some(0)),
                "tech {number}"
            );
        }
        // Tech 32, Aftershock, is for Echoes.
        let echoes = planned_pack(UnitKind::Echo, 0, 4, point(100, 100));
        let last = planned_tech(UnitKind::Echo, Tech::Aftershock);
        assert_eq!(last.tech, 32);
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[echoes], &[last])),
            Ok(600)
        );
        // It applies to no other kind.
        let on_strikers = planned_tech(UnitKind::Striker, Tech::Aftershock);
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[], &[on_strikers])),
            rejected(PlanFault::Tech(TechFault::NotForKind), Some(0))
        );
        // Tech 40, Chaff Bay, is for Sentinels (A194) and for no
        // other kind.
        let sentinels = planned_pack(UnitKind::Sentinel, 0, 4, point(100, 100));
        let bay = planned_tech(UnitKind::Sentinel, Tech::ChaffBay);
        assert_eq!(bay.tech, 40);
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[sentinels], &[bay])),
            Ok(600)
        );
        let bay_on_strikers = planned_tech(UnitKind::Striker, Tech::ChaffBay);
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[], &[bay_on_strikers])),
            rejected(PlanFault::Tech(TechFault::NotForKind), Some(0))
        );
        // Tech 44, Elusive, is for Scouts and tech 47, Regeneration, the
        // last, for four kinds (A216); each has one level and is for no
        // other kind.
        for (tech, kinds) in [
            (Tech::Elusive, &[UnitKind::Scout][..]),
            (
                Tech::Regeneration,
                &[
                    UnitKind::Bruiser,
                    UnitKind::Sentinel,
                    UnitKind::Dragoon,
                    UnitKind::Seeder,
                ],
            ),
        ] {
            for kind in UnitKind::ALL {
                let fault = validate_plan(&state, Slot(0), &plan(&[], &[planned_tech(kind, tech)]))
                    .err()
                    .map(|error| error.fault);
                let not_for_kind = Some(PlanFault::Tech(TechFault::NotForKind));
                assert_eq!(
                    fault != not_for_kind,
                    kinds.contains(&kind),
                    "{tech:?} for {kind:?}"
                );
            }
        }
        // Tech 33, Toxin, is for Rangers and tech 34, Incendiary Rounds, for
        // Skirmishers (A152); neither is for the other, and
        // each has one level.
        let rangers = planned_pack(UnitKind::Ranger, 0, 4, point(100, 100));
        let skirmishers = planned_pack(UnitKind::Skirmisher, 0, 4, point(100, 100));
        let toxin = planned_tech(UnitKind::Ranger, Tech::Toxin);
        let incendiary = planned_tech(UnitKind::Skirmisher, Tech::IncendiaryRounds);
        assert_eq!((toxin.tech, incendiary.tech), (33, 34));
        let left = |pack, techs: &[PlannedTech]| {
            validate_plan(&duel_with_strikers(1_000), Slot(0), &plan(&[pack], techs))
        };
        assert_eq!(left(rangers, &[toxin]), Ok(1_000 - 200 - 200));
        assert_eq!(left(skirmishers, &[incendiary]), Ok(1_000 - 100 - 200));
        assert_eq!(
            left(rangers, &[toxin, toxin]),
            rejected(PlanFault::Tech(TechFault::AlreadyOwned), Some(1))
        );
        assert_eq!(
            left(skirmishers, &[incendiary, incendiary]),
            rejected(PlanFault::Tech(TechFault::AlreadyOwned), Some(1))
        );
        for wrong in [
            planned_tech(UnitKind::Skirmisher, Tech::Toxin),
            planned_tech(UnitKind::Ranger, Tech::IncendiaryRounds),
        ] {
            assert_eq!(
                validate_plan(&state, Slot(0), &plan(&[], &[wrong])),
                rejected(PlanFault::Tech(TechFault::NotForKind), Some(0))
            );
        }
    }

    #[test]
    fn r8_22_step_4_the_seeders_five_techs_are_35_to_39_and_for_seeders_only() {
        let own = [
            Tech::IncendiaryCanisters,
            Tech::CryoCanisters,
            Tech::TwinLaunch,
            Tech::WideCanisters,
            Tech::LingeringGround,
        ];
        let numbers: Vec<u8> = own.iter().map(|tech| *tech as u8).collect();
        assert_eq!(numbers, [35, 36, 37, 38, 39]);
        let seeders = planned_pack(UnitKind::Seeder, 0, 4, point(100, 100));
        let left = |techs: &[PlannedTech]| {
            validate_plan(
                &duel_with_strikers(10_000),
                Slot(0),
                &plan(&[seeders], techs),
            )
        };
        for tech in own {
            let buy = planned_tech(UnitKind::Seeder, tech);
            assert_eq!(left(&[buy]), Ok(10_000 - 200 - 200), "{tech:?}");
            // Wide Canisters and Lingering Ground have three levels, the
            // second a behaviour tech (R8.1); the other three have one.
            let has_levels = matches!(tech, Tech::WideCanisters | Tech::LingeringGround);
            let twice = if has_levels {
                Ok(10_000 - 200 - 200 - 400)
            } else {
                rejected(PlanFault::Tech(TechFault::AlreadyOwned), Some(1))
            };
            assert_eq!(left(&[buy, buy]), twice, "{tech:?}");
            if has_levels {
                assert_eq!(left(&[buy; 3]), Ok(10_000 - 200 - 200 - 400 - 600));
                assert_eq!(
                    left(&[buy; 4]),
                    rejected(PlanFault::Tech(TechFault::AlreadyOwned), Some(3))
                );
            }
            let on_strikers = planned_tech(UnitKind::Striker, tech);
            assert_eq!(
                left(&[on_strikers]),
                rejected(PlanFault::Tech(TechFault::NotForKind), Some(0)),
                "{tech:?}"
            );
        }
    }

    #[test]
    fn r8_22_step_4_a_tech_must_apply_to_the_kind() {
        // Overdrive is not a Striker tech (section 12.3); Rapid Fire is.
        let state = duel_with_strikers(1_000);
        let rapid_fire = planned_tech(UnitKind::Striker, Tech::RapidFire);
        let overdrive = planned_tech(UnitKind::Striker, Tech::Overdrive);
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[], &[rapid_fire])),
            Ok(800)
        );
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[], &[rapid_fire, overdrive])),
            rejected(PlanFault::Tech(TechFault::NotForKind), Some(1))
        );
    }

    #[test]
    fn r8_22_step_4_a_tech_for_an_unknown_kind_applies_to_nothing() {
        let state = duel_with_strikers(1_000);
        for number in [16, 255] {
            let tech = PlannedTech {
                kind: number,
                tech: Tech::ArmourBoost as u8,
            };
            assert_eq!(
                validate_plan(&state, Slot(0), &plan(&[], &[tech])),
                rejected(PlanFault::Tech(TechFault::NotForKind), Some(0)),
                "kind {number}"
            );
        }
    }

    #[test]
    fn r8_22_step_4_a_tech_with_one_level_owned_for_that_kind_cannot_be_bought_again() {
        // A behaviour tech, and each of the three stat techs without
        // levels (R8.1).
        for (kind, tech) in [
            (UnitKind::Striker, Tech::ArmourPierce),
            (UnitKind::Sniper, Tech::Stabilizer),
            (UnitKind::Sentinel, Tech::Barrier),
            (UnitKind::Shield, Tech::FortressMode),
        ] {
            let mut state = duel_with_strikers(1_000);
            state.players[0].techs = vec![owned(kind, tech)];
            assert_eq!(
                validate_plan(&state, Slot(0), &plan(&[], &[planned_tech(kind, tech)])),
                rejected(PlanFault::Tech(TechFault::AlreadyOwned), Some(0)),
                "{tech:?}"
            );
        }
    }

    #[test]
    fn r8_22_step_4_a_tech_with_one_level_cannot_be_bought_twice_in_one_plan() {
        let state = duel_with_strikers(5_000);
        let pierce = planned_tech(UnitKind::Striker, Tech::ArmourPierce);
        let armour = planned_tech(UnitKind::Striker, Tech::ArmourBoost);
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[], &[pierce, armour, pierce])),
            rejected(PlanFault::Tech(TechFault::AlreadyOwned), Some(2))
        );
    }

    #[test]
    fn r8_22_step_4_every_behaviour_tech_is_refused_a_second_time() {
        // AC91: "a behaviour tech is refused a second time".
        for kind in UnitKind::ALL {
            for &tech in crate::data::techs_for(kind) {
                if tech.levels() != 1 {
                    continue;
                }
                let state = duel_with_strikers(1_000_000);
                let twice = [planned_tech(kind, tech); 2];
                assert_eq!(
                    validate_plan(&state, Slot(0), &plan(&[], &twice)),
                    rejected(PlanFault::Tech(TechFault::AlreadyOwned), Some(1)),
                    "{tech:?} for {kind:?}"
                );
            }
        }
    }

    #[test]
    fn ac91_a_tech_with_levels_is_bought_three_times_at_200_400_and_600_and_no_more() {
        // Each of the eleven techs with levels, alone for one of its kinds.
        let mut seen = 0;
        for kind in UnitKind::ALL {
            for &tech in crate::data::techs_for(kind) {
                if tech.levels() != 3 {
                    continue;
                }
                seen += 1;
                let state = duel_with_strikers(10_000);
                let buy = planned_tech(kind, tech);
                let left =
                    |times: usize| validate_plan(&state, Slot(0), &plan(&[], &vec![buy; times]));
                assert_eq!(left(1), Ok(10_000 - 200), "{tech:?} for {kind:?}");
                assert_eq!(left(2), Ok(10_000 - 200 - 400), "{tech:?} for {kind:?}");
                assert_eq!(
                    left(3),
                    Ok(10_000 - 200 - 400 - 600),
                    "{tech:?} for {kind:?}"
                );
                assert_eq!(
                    left(4),
                    rejected(PlanFault::Tech(TechFault::AlreadyOwned), Some(3)),
                    "{tech:?} for {kind:?}"
                );
            }
        }
        // 58 pairs of a kind and a tech with levels (section 12.3): the
        // Summoner adds three to the 55 of the first fifteen kinds.
        assert_eq!(seen, 58);
    }

    #[test]
    fn r8_22_step_4_levels_owned_from_earlier_rounds_count_towards_the_three() {
        let range = planned_tech(UnitKind::Striker, Tech::RangeBoost);
        let own = |levels: usize| {
            let mut state = duel_with_strikers(10_000);
            state.players[0].techs = vec![owned(UnitKind::Striker, Tech::RangeBoost); levels];
            state
        };
        // Level 2 is the second Striker purchase: 400. Level 3: 600.
        assert_eq!(
            validate_plan(&own(1), Slot(0), &plan(&[], &[range])),
            Ok(9_600)
        );
        assert_eq!(
            validate_plan(&own(2), Slot(0), &plan(&[], &[range])),
            Ok(9_400)
        );
        // One owned and two bought now: 400 + 600; a third now is refused.
        assert_eq!(
            validate_plan(&own(1), Slot(0), &plan(&[], &[range, range])),
            Ok(9_000)
        );
        assert_eq!(
            validate_plan(&own(1), Slot(0), &plan(&[], &[range, range, range])),
            rejected(PlanFault::Tech(TechFault::AlreadyOwned), Some(2))
        );
        assert_eq!(
            validate_plan(&own(3), Slot(0), &plan(&[], &[range])),
            rejected(PlanFault::Tech(TechFault::AlreadyOwned), Some(0))
        );
        // The three levels for Strikers leave Range for Rangers untouched.
        let for_rangers = planned_tech(UnitKind::Ranger, Tech::RangeBoost);
        assert_eq!(
            validate_plan(&own(3), Slot(0), &plan(&[], &[for_rangers; 3])),
            Ok(10_000 - 200 - 400 - 600)
        );
    }

    #[test]
    fn worked_example_14_a_level_counts_as_a_tech_in_the_cost() {
        // Range three times for Strikers costs 200, 400 and 600, and Armour
        // after them 800; a fourth Range is refused, and so is a second
        // Armour Pierce.
        let state = duel_with_strikers(2_000);
        let range = planned_tech(UnitKind::Striker, Tech::RangeBoost);
        let armour = planned_tech(UnitKind::Striker, Tech::ArmourBoost);
        let pierce = planned_tech(UnitKind::Striker, Tech::ArmourPierce);
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[], &[range, range, range, armour])),
            Ok(0)
        );
        // The levels count wherever they stand: Armour between them is the
        // second purchase, and the last Range the fourth.
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[], &[range, armour, range, range])),
            Ok(0)
        );
        // One gold short of the fourth purchase.
        let mut poorer = state.clone();
        poorer.players[0].gold = 1_999;
        assert_eq!(
            validate_plan(&poorer, Slot(0), &plan(&[], &[range, range, range, armour])),
            rejected(PlanFault::Gold, None)
        );
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[], &[range, range, range, range])),
            rejected(PlanFault::Tech(TechFault::AlreadyOwned), Some(3))
        );
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[], &[pierce, pierce])),
            rejected(PlanFault::Tech(TechFault::AlreadyOwned), Some(1))
        );
    }

    #[test]
    fn r8_22_applied_levels_stand_in_the_match_state_once_for_each_purchase() {
        // R8.17: the techs owned in purchase order, a level being one more
        // entry.
        let mut state = duel_with_strikers(2_000);
        let range = planned_tech(UnitKind::Striker, Tech::RangeBoost);
        let frame = planned_tech(UnitKind::Striker, Tech::HardenedFrame);
        assert_eq!(
            apply_plan(&mut state, Slot(0), &plan(&[], &[range, frame, range])),
            Ok(800)
        );
        assert_eq!(
            state.players[0].techs,
            [
                owned(UnitKind::Striker, Tech::RangeBoost),
                owned(UnitKind::Striker, Tech::HardenedFrame),
                owned(UnitKind::Striker, Tech::RangeBoost),
            ]
        );
        // The next round's third level is the fourth purchase: 800.
        state.round = 3;
        assert_eq!(apply_plan(&mut state, Slot(0), &plan(&[], &[range])), Ok(0));
        assert_eq!(state.players[0].techs.len(), 4);
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[], &[range])),
            rejected(PlanFault::Tech(TechFault::AlreadyOwned), Some(0))
        );
    }

    #[test]
    fn r8_22_step_4_the_same_tech_may_be_owned_for_another_kind() {
        // Range Boost for Strikers is owned; Range Boost for Rangers is a
        // different purchase, and the first Ranger tech: 200.
        let mut state = duel_with_strikers(1_000);
        state.players[0].techs = vec![owned(UnitKind::Striker, Tech::RangeBoost)];
        let rangers = planned_pack(UnitKind::Ranger, 0, 4, point(400, 600));
        let range = planned_tech(UnitKind::Ranger, Tech::RangeBoost);
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[rangers], &[range])),
            Ok(600)
        );
    }

    #[test]
    fn r8_22_step_4_a_tech_needs_no_pack_of_its_kind() {
        // Q151: a tech stays owned when the last pack of its kind is sold,
        // and a sale leaves no trace in the plan (R8.21), so a plan may buy
        // a tech for a kind the player has no pack of, in an earlier round
        // or in this plan.
        let state = duel_with_strikers(1_000);
        let range = planned_tech(UnitKind::Ranger, Tech::RangeBoost);
        let armour = planned_tech(UnitKind::Striker, Tech::ArmourBoost);
        // Strikers were placed in an earlier round; Rangers never were.
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[], &[armour])),
            Ok(800)
        );
        // Each is the first tech of its kind: 200 + 200.
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[], &[armour, range])),
            Ok(600)
        );
        // A pack of the kind in this plan changes only the cost.
        let rangers = planned_pack(UnitKind::Ranger, 0, 4, point(400, 600));
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[rangers], &[armour, range])),
            Ok(400)
        );
    }

    #[test]
    fn r8_22_step_4_a_plan_of_techs_alone_is_applied_for_a_player_with_no_pack() {
        // The player in slot 1 has placed nothing and buys no pack.
        let mut state = duel_with_strikers(1_000);
        let armour = planned_tech(UnitKind::Striker, Tech::ArmourBoost);
        let pierce = planned_tech(UnitKind::Ranger, Tech::Pierce);
        assert_eq!(
            apply_plan(&mut state, Slot(1), &plan(&[], &[armour, pierce])),
            Ok(600)
        );
        assert!(state.players[1].packs.is_empty());
        assert_eq!(
            state.players[1].techs,
            vec![
                owned(UnitKind::Striker, Tech::ArmourBoost),
                owned(UnitKind::Ranger, Tech::Pierce)
            ]
        );
    }

    #[test]
    fn r8_22_step_4_the_two_tech_checks_are_made_in_the_rules_order() {
        // Not for the kind comes first, with or without a pack of the kind.
        let state = open_duel(1_000);
        let overdrive = planned_tech(UnitKind::Striker, Tech::Overdrive);
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[], &[overdrive])),
            rejected(PlanFault::Tech(TechFault::NotForKind), Some(0))
        );
        // A tech owned for a kind with no pack, as after a sale (Q151).
        let mut state = open_duel(1_000);
        state.players[0].techs = vec![owned(UnitKind::Ranger, Tech::Pierce)];
        let pierce = planned_tech(UnitKind::Ranger, Tech::Pierce);
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[], &[pierce])),
            rejected(PlanFault::Tech(TechFault::AlreadyOwned), Some(0))
        );
    }

    #[test]
    fn r8_22_techs_are_checked_before_the_gold() {
        // The Strikers alone cost more than the player has.
        let state = open_duel(100);
        let overdrive = planned_tech(UnitKind::Striker, Tech::Overdrive);
        assert_eq!(
            validate_plan(
                &state,
                Slot(0),
                &plan(&[strikers(1, point(400, 480))], &[overdrive])
            ),
            rejected(PlanFault::Tech(TechFault::NotForKind), Some(0))
        );
    }

    #[test]
    fn r8_22_step_5_the_plan_may_cost_all_the_gold_but_not_more() {
        let packs = [strikers(1, point(400, 480))];
        assert_eq!(
            validate_plan(&open_duel(200), Slot(0), &plan(&packs, &[])),
            Ok(0)
        );
        assert_eq!(
            validate_plan(&open_duel(199), Slot(0), &plan(&packs, &[])),
            rejected(PlanFault::Gold, None)
        );
        assert_eq!(
            validate_plan(&open_duel(0), Slot(0), &plan(&packs, &[])),
            rejected(PlanFault::Gold, None)
        );
    }

    #[test]
    fn r8_22_step_5_the_remainder_is_the_gold_after_the_round() {
        // Artillery 300 + Chaff 100 + Sniper 100 of 750.
        let packs = [
            planned_pack(UnitKind::Artillery, 0, 1, point(400, 480)),
            planned_pack(UnitKind::Chaff, 0, 3, point(400, 600)),
            sniper(21, point(100, 100)),
        ];
        assert_eq!(
            validate_plan(&open_duel(750), Slot(0), &plan(&packs, &[])),
            Ok(250)
        );
    }

    #[test]
    fn r8_22_step_5_techs_count_towards_the_cost() {
        // Strikers 200 and their first tech 200.
        let packs = [strikers(1, point(400, 480))];
        let techs = [planned_tech(UnitKind::Striker, Tech::RangeBoost)];
        assert_eq!(
            validate_plan(&open_duel(400), Slot(0), &plan(&packs, &techs)),
            Ok(0)
        );
        assert_eq!(
            validate_plan(&open_duel(399), Slot(0), &plan(&packs, &techs)),
            rejected(PlanFault::Gold, None)
        );
    }

    #[test]
    fn example_14_tech_prices_in_one_plan() {
        // Strikers 200 and Rangers 200; Striker techs 200, 400 and 600; the
        // first Ranger tech 200 whatever is owned for Strikers: 1,800.
        let packs = [
            strikers(1, point(400, 480)),
            planned_pack(UnitKind::Ranger, 0, 4, point(400, 600)),
        ];
        let techs = [
            planned_tech(UnitKind::Striker, Tech::RangeBoost),
            planned_tech(UnitKind::Striker, Tech::ArmourBoost),
            planned_tech(UnitKind::Ranger, Tech::RangeBoost),
            planned_tech(UnitKind::Striker, Tech::HardenedFrame),
        ];
        assert_eq!(
            validate_plan(&open_duel(2_000), Slot(0), &plan(&packs, &techs)),
            Ok(200)
        );
        assert_eq!(
            validate_plan(&open_duel(1_800), Slot(0), &plan(&packs, &techs)),
            Ok(0)
        );
        assert_eq!(
            validate_plan(&open_duel(1_799), Slot(0), &plan(&packs, &techs)),
            rejected(PlanFault::Gold, None)
        );
    }

    #[test]
    fn example_14_tech_prices_count_the_techs_of_earlier_rounds() {
        let mut state = duel_with_strikers(600);
        state.players[0]
            .packs
            .push(placed_pack(UnitKind::Ranger, 0, 4, point(400, 600), 1));
        state.players[0].next_unit_counter = 7;
        state.players[0].techs = vec![
            owned(UnitKind::Striker, Tech::RangeBoost),
            owned(UnitKind::Striker, Tech::ArmourBoost),
        ];
        // The third Striker tech costs 600.
        let third = planned_tech(UnitKind::Striker, Tech::HardenedFrame);
        assert_eq!(validate_plan(&state, Slot(0), &plan(&[], &[third])), Ok(0));
        state.players[0].gold = 599;
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[], &[third])),
            rejected(PlanFault::Gold, None)
        );
        // The first Ranger tech costs 200 whatever is owned for Strikers.
        let first = planned_tech(UnitKind::Ranger, Tech::Entrench);
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[], &[first])),
            Ok(399)
        );
    }

    #[test]
    fn r8_22_a_plan_for_a_slot_without_a_player_is_refused() {
        let state = open_duel(1_000);
        assert_eq!(
            validate_plan(&state, Slot(2), &RoundPlan::default()),
            rejected(PlanFault::UnitId, None)
        );
        let pack = planned_pack(UnitKind::Sniper, 2, 1, point(400, 480));
        assert_eq!(
            validate_plan(&state, Slot(2), &plan(&[pack], &[])),
            rejected(PlanFault::UnitId, None)
        );
    }

    #[test]
    fn r7_11_values_out_of_every_range_are_refused_without_a_panic() {
        let state = open_duel(u32::MAX);
        let far = |x: Fx, y: Fx| PlannedPack {
            kind: UnitKind::Chaff as u8,
            centre: Vec2 { x, y },
            rotated: true,
            first_unit_id: UnitId(1),
        };
        for pack in [
            far(Fx::MAX, Fx::MAX),
            far(Fx::MIN, Fx::MIN),
            far(Fx::MAX, Fx::MIN),
        ] {
            assert_eq!(
                validate_plan(&state, Slot(0), &plan(&[pack], &[])),
                rejected(
                    PlanFault::Placement(PlacementFault::OutsideDeployZone),
                    Some(0)
                )
            );
        }
        let mut no_such_id = far(Fx::ZERO, Fx::ZERO);
        no_such_id.first_unit_id = UnitId(u32::MAX);
        assert_eq!(
            validate_plan(&state, Slot(0), &plan(&[no_such_id], &[])),
            rejected(PlanFault::UnitId, Some(0))
        );
        let noise = RoundPlan {
            packs: vec![no_such_id; 1_000],
            techs: vec![
                PlannedTech {
                    kind: 255,
                    tech: 255
                };
                1_000
            ],
            ..RoundPlan::default()
        };
        assert_eq!(
            validate_plan(&state, Slot(0), &noise),
            rejected(PlanFault::PackCount, None)
        );
        let only_techs = RoundPlan {
            techs: noise.techs.clone(),
            ..RoundPlan::default()
        };
        assert_eq!(
            validate_plan(&state, Slot(0), &only_techs),
            rejected(PlanFault::Tech(TechFault::NotForKind), Some(0))
        );
    }

    // Applying a plan (R8.22, R8.17).

    /// Round 2 of a duel: player 0 placed Strikers in round 1 and owns Range
    /// Boost for them; player 1 placed a Sniper. Both hold 1,000 gold.
    fn second_round() -> MatchState {
        let mut state = duel_with_strikers(1_000);
        state.players[0].techs = vec![owned(UnitKind::Striker, Tech::RangeBoost)];
        state.players[1].packs = vec![placed_pack(UnitKind::Sniper, 1, 1, point(1_260, 480), 1)];
        state.players[1].next_unit_counter = 2;
        state.pack_totals = vec![no_totals(0x0000_0001), no_totals(0x0100_0001)];
        state
    }

    fn no_totals(pack: u32) -> PackTotals {
        PackTotals {
            pack: PackId(pack),
            last_round: StatTotals::default(),
            whole_match: StatTotals::default(),
        }
    }

    /// Chaff (18 units from counter 4) and a rotated Sniper (counter 30),
    /// the second Striker tech (400) and the first Chaff tech (200): 800.
    fn second_round_plan() -> RoundPlan {
        let mut lone = sniper(30, point(200, 300));
        lone.rotated = true;
        plan(
            &[planned_pack(UnitKind::Chaff, 0, 4, point(200, 100)), lone],
            &[
                planned_tech(UnitKind::Striker, Tech::ArmourBoost),
                planned_tech(UnitKind::Chaff, Tech::Expendable),
            ],
        )
    }

    #[test]
    fn r8_22_a_valid_plan_is_applied_to_the_players_state() {
        let mut state = second_round();
        let before = state.clone();
        assert_eq!(
            validate_plan(&state, Slot(0), &second_round_plan()),
            Ok(200)
        );
        assert_eq!(
            apply_plan(&mut state, Slot(0), &second_round_plan()),
            Ok(200)
        );

        let player = &state.players[0];
        assert_eq!(player.gold, 200);
        // The packs are placed in purchase order with the round number.
        assert_eq!(
            player.packs,
            vec![
                placed_pack(UnitKind::Striker, 0, 1, point(400, 480), 1),
                placed_pack(UnitKind::Chaff, 0, 4, point(200, 100), 2),
                PlacedPack {
                    kind: UnitKind::Sniper,
                    centre: point(200, 300),
                    rotated: true,
                    first_unit_id: UnitId(30),
                    round: 2,
                    level: 1,
                    xp: 0,
                    paid: 100,
                },
            ]
        );
        // The techs are owned in purchase order.
        assert_eq!(
            player.techs,
            vec![
                owned(UnitKind::Striker, Tech::RangeBoost),
                owned(UnitKind::Striker, Tech::ArmourBoost),
                owned(UnitKind::Chaff, Tech::Expendable),
            ]
        );
        // The last pack's counter + its size.
        assert_eq!(player.next_unit_counter, 31);
        assert_eq!(player.lp, 3_000);
        assert!(!player.out);
        // Nothing else moved.
        assert_eq!(state.players[1], before.players[1]);
        assert_eq!(state.round, 2);
        assert_eq!(state.banned, before.banned);
        assert_eq!(state.layout, before.layout);
        assert_eq!(state.wall_layout, before.wall_layout);
    }

    #[test]
    fn r8_17_a_placed_pack_gets_its_totals_at_zero_in_pack_id_order() {
        // R6.20: a pack's ID is the ID of its first unit.
        let mut state = second_round();
        assert_eq!(
            apply_plan(&mut state, Slot(0), &second_round_plan()),
            Ok(200)
        );
        assert_eq!(
            state.pack_totals,
            vec![
                no_totals(0x0000_0001),
                no_totals(0x0000_0004),
                no_totals(0x0000_001E),
                no_totals(0x0100_0001),
            ]
        );
    }

    #[test]
    fn r8_22_the_next_plan_starts_from_the_applied_one() {
        let mut state = second_round();
        assert_eq!(
            apply_plan(&mut state, Slot(0), &second_round_plan()),
            Ok(200)
        );
        state.round = 3;
        // Counter 30 was the Sniper's: the next free one is 31.
        assert_eq!(
            apply_plan(
                &mut state,
                Slot(0),
                &plan(&[sniper(30, point(300, 300))], &[])
            ),
            rejected(PlanFault::UnitId, Some(0))
        );
        // The Sniper of round 2 is in the way at (200, 300).
        assert_eq!(
            apply_plan(
                &mut state,
                Slot(0),
                &plan(&[sniper(31, point(200, 300))], &[])
            ),
            rejected(PlanFault::Placement(PlacementFault::OverlapsPack), Some(0))
        );
        // Expendable, which has one level, is owned now; Overwhelm is the
        // second Chaff tech: 400 of
        // the 200 left.
        let expendable = planned_tech(UnitKind::Chaff, Tech::Expendable);
        assert_eq!(
            apply_plan(&mut state, Slot(0), &plan(&[], &[expendable])),
            rejected(PlanFault::Tech(TechFault::AlreadyOwned), Some(0))
        );
        let overwhelm = planned_tech(UnitKind::Chaff, Tech::Overwhelm);
        assert_eq!(
            apply_plan(&mut state, Slot(0), &plan(&[], &[overwhelm])),
            rejected(PlanFault::Gold, None)
        );
        assert_eq!(
            apply_plan(
                &mut state,
                Slot(0),
                &plan(&[sniper(31, point(300, 300))], &[])
            ),
            Ok(100)
        );
        assert_eq!(state.players[0].packs.len(), 4);
        assert_eq!(state.players[0].packs[3].round, 3);
        assert_eq!(state.players[0].next_unit_counter, 32);
    }

    #[test]
    fn r8_22_an_empty_plan_changes_nothing() {
        let mut state = second_round();
        let before = state.clone();
        assert_eq!(
            apply_plan(&mut state, Slot(1), &RoundPlan::default()),
            Ok(1_000)
        );
        assert_eq!(state, before);
    }

    #[test]
    fn r8_22_a_plan_that_fails_leaves_the_state_unchanged() {
        let good = second_round_plan();
        let with_packs = |packs: &[PlannedPack]| plan(packs, &good.techs);
        let with_techs = |techs: &[PlannedTech]| plan(&good.packs, techs);
        let mut unknown_kind = good.packs[1];
        unknown_kind.kind = 16;
        let mut wrong_owner = good.packs[1];
        wrong_owner.first_unit_id = UnitId(0x0100_001E);
        let mut on_the_strikers = good.packs[1];
        on_the_strikers.centre = point(400, 480);
        let first = good.packs[0];
        let failing = [
            (
                with_packs(&[
                    first,
                    good.packs[1],
                    sniper(40, point(300, 300)),
                    sniper(41, point(300, 400)),
                ]),
                PlanFault::PackCount,
                None,
            ),
            (with_packs(&[first, unknown_kind]), PlanFault::Kind, Some(1)),
            (
                with_packs(&[first, wrong_owner]),
                PlanFault::UnitId,
                Some(1),
            ),
            (
                with_packs(&[first, on_the_strikers]),
                PlanFault::Placement(PlacementFault::OverlapsPack),
                Some(1),
            ),
            (
                with_techs(&[good.techs[1], good.techs[1]]),
                PlanFault::Tech(TechFault::AlreadyOwned),
                Some(1),
            ),
            (
                with_techs(&[
                    good.techs[0],
                    good.techs[1],
                    planned_tech(UnitKind::Striker, Tech::HardenedFrame),
                ]),
                PlanFault::Gold,
                None,
            ),
        ];
        for (bad_plan, fault, index) in failing {
            let mut state = second_round();
            let before = state.clone();
            assert_eq!(
                apply_plan(&mut state, Slot(0), &bad_plan),
                rejected(fault, index)
            );
            assert_eq!(state, before, "{fault:?}");
            assert_eq!(
                validate_plan(&state, Slot(0), &bad_plan),
                rejected(fault, index)
            );
        }
    }

    #[test]
    fn r8_22_a_plan_for_a_slot_without_a_player_changes_nothing() {
        let mut state = second_round();
        let before = state.clone();
        assert_eq!(
            apply_plan(&mut state, Slot(7), &RoundPlan::default()),
            rejected(PlanFault::UnitId, None)
        );
        assert_eq!(state, before);
    }
}
