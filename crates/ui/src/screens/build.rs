//! The Build screen (SPECS.md sections 10.5 and 8.9). The draft plan is
//! `session`'s: this screen holds the selection, sends edits as
//! `Command::Draft`, and hands the selection, a drag under way and the grid
//! out in `UiOutput::world`. There is no placement ghost: a shop item buys
//! its pack at once, and the draft plan drops it into the deploy zone
//! (R8.25; Q136, Q147). The info box floats over the arena's lower right
//! corner and never changes the arena view (Q146; UI16).
//!
//! The table of the hint line, [`HINT_LINE`], belongs to the interface.

mod beacon;
mod coach;
mod field;
mod icons;
mod info_box;
mod offer;
mod sell;
mod shop;
mod texts;
mod toolbar;

// The Units guide (section 10.15) shows a kind's stats as lines with
// their names, and its techs in this screen's words.
pub(crate) use info_box::stats;
// Its group "What the stats mean" lists the texts of the stats' cards
// (R18.9).
pub(crate) use info_box::stat_meanings;
pub(crate) use info_box::summons_words;
pub(crate) use texts::EACH_THRALL;
pub(crate) use texts::tech_effect;
pub(crate) use texts::tech_name;

#[cfg(test)]
mod chaff_bay_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_stat_cards;

use egui::{Rect, UiBuilder};
use protocol::MatchId;
use session::draft::{DraftShown, can_buy, check_edit, gold_back, gold_left};
use session::match_flow::half_turned;
use session::view::{BuildStage, BuildView, MatchView, PhaseView, Place, own_pair};
use session::{Command, DraftEdit, EditRefusal};
use settings::{Action, Bindings};
use sim::data::{layout, pack};
use sim::rules::{
    army_value, level_price, level_threshold, moves_per_round, next_tech_price, pack_price,
    packs_per_round, player_after_plan, player_for_plan, sells_per_round,
};
use sim::state::player_stats;
use sim::{
    Direction, Fx, MatchState, Offer, OwnedTech, PackId, PlacedPack, PlayerState, RoundPlan,
    SeatRow, Slot, Tech, UnitId, UnitKind, Vec2,
};

use crate::base::context::{ScreenContext, text};
use crate::base::focus;
use crate::base::pieces::{
    NUMBER, fill, key_label, pack_name, standings, timer_alert, timer_alert_shows,
};
use crate::base::scale::{self, MATCH_BAR_HEIGHT_POINTS};
use crate::base::text::TextEntry;
use crate::frame::{UiOutput, WorldOverlay};

/// What the screen keeps from one frame to the next: the selection and a
/// drag under way.
#[derive(Debug, Default)]
pub struct State {
    /// The selected packs, in the order they were selected: any pack on the
    /// field (section 10.5, "Selection"). The last is the one
    /// `build.next_pack` steps on from.
    selection: Vec<PackId>,
    /// A drag with the left button over the field, if one is under way.
    drag: Option<field::Drag>,
    /// Whether the grid is shown. It lasts until the game closes and is not
    /// saved (section 10.5).
    grid: bool,
    /// The offer of reinforcement cards (section 20.10).
    offer: offer::Panel,
    /// The shop's items, one stop in the Tab order.
    shop: focus::Group,
    /// The round this state is of; a new round starts afresh.
    round: Option<u32>,
    /// The match this state is of.
    of_match: Option<MatchId>,
    /// A new match has begun: the shop's list is shown from its top once
    /// (section 10.5, "The shop").
    shop_to_top: bool,
    /// After a buy: the packs of the plan before it, so the new pack, the
    /// last of the plan's packs, can be selected once the view shows it
    /// (section 10.5, "Buying": the pack "becomes the selection, alone").
    awaiting_new_pack: Option<Vec<PackId>>,
    /// The left button went down on the field while packs were grabbed: its
    /// release places them (section 10.5, "Grabbing").
    placing: bool,
    /// Whether the first grabbed pack was turned when the grab last centred
    /// the packs on the cursor: a turn at the zone's edge moves them in the
    /// plan, so they are centred again.
    grab_turned: Option<bool>,
    /// This frame's time, on `game`'s clock.
    now_ms: u64,
    /// A refusal said in words, and when it was said.
    notice: Option<Notice>,
    /// The info box's Level up and tiles, one stop in the Tab order after
    /// the field (section 10.5, "Focus and the field").
    info_box: focus::Group,
    /// The selection the info box was last shown for: it starts at Level
    /// up for each new one.
    box_of: Vec<PackId>,
    /// A level was bought with the pointer or the focus on Level up, so
    /// the box shows the new totals without a level's gains until it has
    /// left Level up and come back (A171).
    gains_hidden: bool,
    /// The tile or Level up of the info box that had the keyboard focus
    /// when the box was last shown, and the refund `build.refund` makes
    /// there in place of the selected packs' (section 10.5; A195).
    refund_focus: Option<(egui::Id, info_box::Asked)>,
    /// The Sell button over the field (section 20.10).
    selling: sell::Selling,
    /// The beacon being drawn, while the button "Beacon" is pressed
    /// (section 20.10).
    beacon: Option<beacon::Drawing>,
    /// How many edits of the plan were sent this frame. Every edit asked
    /// for is sent, in order (section 10.5; Q133); only the first of a
    /// frame meets the plan this frame's view shows, so only it is held
    /// back when that plan would refuse it.
    edits_sent: usize,
}

/// A refusal the screen says in words, shown in place of the hint line.
#[derive(Clone, PartialEq, Debug)]
struct Notice {
    /// What it says.
    words: String,
    /// When it was said, on `game`'s clock.
    since_ms: u64,
}

/// How long a refusal said in words stays in the toolbar, in milliseconds.
const NOTICE_MS: u64 = 5_000;

/// The shop's preferred width, in points.
const SHOP_POINTS: f32 = 280.0;

/// What the shop always leaves of the arena view, in points: the info
/// box's width and a strip beside it.
const ARENA_MIN_POINTS: f32 = info_box::BOX_POINTS + 160.0;

/// Shows the screen for one frame: draws it from the frame's input and
/// pushes what the player asks onto the frame's output.
pub fn show(context: &mut ScreenContext<'_, '_>, state: &mut State) {
    let view = context.input.view;
    let Place::Match(in_match) = &view.place else {
        return;
    };
    let PhaseView::Build(phase) = &in_match.phase else {
        return;
    };
    let build = Build::new(in_match, phase);
    let ctx = context.egui.clone();
    // Section 10.5 (Q216): "The screen opens with focus on the field". A
    // screen back on top after a menu closed has had focus given back to
    // the control that opened the menu (W6), so it is left there.
    if context.opened && focus::focused(&ctx).is_none() {
        focus::start_on(&ctx, field::field_id());
    }
    let now_ms = context.input.now_ms;
    state.begin_frame(&build, now_ms);
    // After a pack just bought was selected, so that it goes too, and
    // with it whatever is grabbed or dragged (section 10.17, "The
    // selection").
    if coach::deselects(&ctx) {
        state.selection.clear();
        state.drag = None;
    }

    // `build.refund` is the info box's while a tile or Level up of it still
    // has the keyboard focus (section 10.5; A195).
    let focused = focus::focused(&ctx);
    state.refund_focus = state.refund_focus.filter(|&(id, _)| focused == Some(id));
    let shift = ctx.input(|input| input.modifiers.shift);
    for &action in context.input.actions {
        state.act(&ctx, action, &build, context.out, shift);
    }
    // The box says anew which of its controls has the focus, if it shows.
    state.refund_focus = None;
    state.take_escape(&ctx, &build);

    let full = context.ui.max_rect();
    let drawing = state.beacon.is_some();
    let (bar, beacon_pressed) = toolbar::top_bar(context, &build, drawing);
    let top = bar.rect.bottom();
    let regions = Regions::new(full, top);
    // Section 16.8: in a larger battle the standings float at the upper
    // left of the field.
    // The open offer covers the folded list, which is then not drawn
    // (section 20.10).
    let list = if state.offer_open(&build) {
        None
    } else {
        let own_cards = build.after.as_ref().map(|player| player.cards.as_slice());
        standings(context, regions.field, true, own_cards)
    };
    let zoom = scale::zoom(context.input.settings.display.interface_scale);
    let settings = context.input.settings;
    let looks = context.looks;

    let ui = &mut *context.ui;
    let out = &mut *context.out;

    // Section 20.10: the offer lies over the top of the field and comes
    // before the shop in the Tab order.
    let room = offer::Room {
        field: regions.field,
        standings: list,
        info_box: info_box::place(state, &build, regions.field),
    };
    let offer = offer::show(&ctx, state, &build, &room, &looks, out, now_ms);
    if let Some(offer) = &offer {
        out.arena_covers.push(scale::view_rect(offer.rect, zoom));
    }

    // Whether the field had focus as the frame began.
    let field_focused = ctx.memory(|memory| memory.has_focus(field::field_id()));
    let mut shop_ui = region(ui, "build_shop", regions.shop);
    if let Some(kind) = shop::show(&mut shop_ui, state, &build, &looks) {
        state.buy(&build, out, kind, now_ms);
    }

    let projection = field::Projection::new(context.input.camera, regions.field, zoom);
    let mut field_ui = region(ui, "build_field", regions.field);
    let keys = field::Keys {
        focused: field_focused,
        arrows_move_packs: settings.controls.arrows_move_packs,
        pack_names: settings.interface.pack_names,
    };
    // Section 20.10: letting go of packs bought this round over the shop
    // refunds them; until then the shop says what for.
    let refunded = state.refunded_over(&ctx, &build, regions.shop);
    if !refunded.is_empty() {
        sell::paint_shop_refund(shop_ui.painter(), regions.shop, &build, &refunded);
    }
    let shown = field::show(
        &mut field_ui,
        state,
        &build,
        projection,
        keys,
        &refunded,
        out,
    );
    // Once the field has been shown, so that the press of Enter that begins
    // the drawing does not also set its first point.
    if beacon_pressed {
        state.toggle_beacon(&ctx, &build);
    }
    // Section 20.10: the label at a beacon's circle, with its button, is a
    // stop after the field.
    let mut beacon_ui = region(ui, "build_beacon", regions.field);
    let beacon_label = projection.and_then(|projection| {
        beacon::label(&mut beacon_ui, regions.field, state, &build, projection)
    });
    let beacon_rect = beacon_label.map(|(rect, _)| rect);
    if let Some((rect, removed)) = beacon_label {
        out.arena_covers.push(scale::view_rect(rect, zoom));
        if removed {
            state.edit(out, &build, DraftEdit::RemoveBeacon).ok();
            focus::start_on(&ctx, field::field_id());
        }
    }
    // Section 10.1, "The timer alert" (UI24): over the field and its marks
    // and under the info box, painted so that it takes no pointer; not
    // once the plan is locked in.
    let timer = build.phase.timer_left_ms.map(u64::from);
    if let Some(left) = timer
        && timer_alert_shows(timer, settings.interface.timer_alert, build.planning())
    {
        let reduced = settings.interface.reduced_motion;
        // "While the panel is open the timer alert shows below it"
        // (section 20.10).
        let open = offer.as_ref().filter(|offer| offer.open);
        timer_alert(&field_ui, below(regions.field, open), left, reduced);
    }

    // Section 10.17: in the tutorial the coach panel is over the field and
    // under the info box.
    let coach_slot = coach::after_field(&field_ui, &build, projection, regions.field);

    // Section 20.10: the Sell button floats over the field's lower left
    // corner, after the field in the Tab order.
    let mut sell_ui = region(ui, "build_sell", regions.field);
    let sell_tip = toolbar::tooltip_text(
        &texts::SELL,
        &settings.controls.bindings,
        Action::BuildSellPack,
    );
    let (sell_rect, sell_pressed) =
        sell::button(&mut sell_ui, regions.field, state, &build, &sell_tip);
    if sell_pressed {
        state.toggle_selling(&ctx, &build);
    }

    // The info box floats over the arena's lower right corner, drawn after
    // the field so that it is on top and the pointer over it is its own,
    // and before the toolbar, as it comes after the field in the Tab
    // order; it never changes the arena view (section 10.5; Q146, UI16).
    // Where the window is too low for the open offer and the box, the box
    // waits until the offer folds (section 20.10, P71.9).
    let under_the_offer = |rect: &Rect| {
        offer
            .as_ref()
            .is_some_and(|offer| offer.rect.intersects(*rect))
    };
    let box_rect =
        info_box::place(state, &build, regions.field).filter(|rect| !under_the_offer(rect));
    if let Some(box_rect) = box_rect {
        // Over the box the camera neither zooms nor drags (section 10.12,
        // "Whose the mouse is"; A123).
        out.arena_covers.push(scale::view_rect(box_rect, zoom));
        let mut box_ui = region(ui, "build_info_box", regions.field);
        match info_box::show(&mut box_ui, box_rect, state, &build, &looks) {
            Some(info_box::Asked::Tech(kind, tech)) => {
                state.buy_tech(&build, out, kind, tech, now_ms);
            }
            Some(info_box::Asked::Level(pack)) => state.buy_level(&build, out, pack, now_ms),
            Some(info_box::Asked::Refund(pack)) => {
                let sent = state.edits_sent;
                state.refund(&build, out, &[pack]);
                state.focus_after_the_box(&ctx, sent);
            }
            Some(info_box::Asked::Sell(pack)) => {
                let sent = state.edits_sent;
                state.sell(&build, out, pack);
                state.focus_after_the_box(&ctx, sent);
            }
            Some(given) => state.refund_bought(&build, out, given),
            None => {}
        }
    }

    // The coach panel is a stop after the field and the info box. It stands
    // below the offer, or below its tab (section 20.10, P71.10).
    let coach_room = below(regions.field, offer.as_ref());
    let coach_rect = coach::after_info_box(ui, out, coach_slot, coach_room, box_rect, zoom);

    // The field's covers end with the Sell button, which always shows.
    out.arena_covers.push(scale::view_rect(sell_rect, zoom));

    let mut toolbar_ui = region(ui, "build_toolbar", regions.toolbar);
    let press = toolbar::show(
        &mut toolbar_ui,
        state,
        &build,
        &settings.controls.bindings,
        now_ms,
    );
    if let Some(press) = press {
        state.press(&ctx, press, &build, out, now_ms);
    }

    // The pointer over the info box is the box's, not the pack's beneath
    // it (Q146), and so it is over the coach panel.
    let hovered = shown.hovered.filter(|_| {
        !ctx.pointer_hover_pos().is_some_and(|at| {
            [box_rect, coach_rect, beacon_rect, Some(sell_rect)]
                .into_iter()
                .flatten()
                .any(|rect| rect.contains(at))
        })
    });
    out.world = WorldOverlay {
        selection: state.selection.clone(),
        drag: shown.drag,
        beacon: state.beacon_drawn(&build),
        grid: state.grid,
        ranges: build.ranges(&state.selection, hovered),
        carded_units: Vec::new(),
    };
    out.arena_view = scale::view_rect(regions.field, zoom);
}

/// The part of `field` below the offer or its tab, all of it without one.
fn below(field: Rect, offer: Option<&offer::Shown>) -> Rect {
    let top = offer.map_or(field.top(), |offer| offer.rect.bottom());
    Rect::from_min_max(egui::pos2(field.left(), top.min(field.bottom())), field.max)
}

/// A child region of the screen, drawn and clipped inside `rect`.
fn region(ui: &mut egui::Ui, salt: &str, rect: Rect) -> egui::Ui {
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt(salt)
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    child
}

/// Where each part of the screen is drawn, in points (sections 10.1,
/// "Bars", 10.5 and 10.13).
#[derive(Clone, Copy, PartialEq, Debug)]
struct Regions {
    /// The shop, docked at the left between the bars.
    shop: Rect,
    /// The arena view: everything between the shop, the top bar and the
    /// toolbar, whether a pack is selected or not (section 10.12, "The
    /// view"; Q146).
    field: Rect,
    /// The toolbar: the bottom row, one line high, the window's full width,
    /// under the shop and the arena (Q145).
    toolbar: Rect,
}

impl Regions {
    /// The regions of a window `full`, below a top bar whose bottom edge is
    /// at `top`.
    fn new(full: Rect, top: f32) -> Regions {
        let bottom = (full.bottom() - MATCH_BAR_HEIGHT_POINTS).max(top);
        let toolbar = Rect::from_min_max(egui::pos2(full.left(), bottom), full.max);
        let middle = Rect::from_min_max(
            egui::pos2(full.left(), top),
            egui::pos2(full.right(), bottom),
        );
        // The shop keeps its width whatever is selected, and leaves the
        // arena view room for the info box.
        let [shop_width] = scale::docked_widths(middle.width(), [SHOP_POINTS], ARENA_MIN_POINTS);
        let shop = Rect::from_min_max(
            middle.min,
            egui::pos2(middle.left() + shop_width, middle.bottom()),
        );
        let field = Rect::from_min_max(egui::pos2(shop.right(), middle.top()), middle.max);
        Regions {
            shop,
            field,
            toolbar,
        }
    }
}

// ---------------------------------------------------------------------------
// What a frame of the Build screen knows.
// ---------------------------------------------------------------------------

/// Where a pack on the field comes from, which says what can be done to it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Origin {
    /// Placed in an earlier round, by any player.
    Earlier,
    /// Bought this round by the local player: it can be refunded.
    Bought,
    /// Dropped this round for the local player (R20.14): it can be sold,
    /// not refunded.
    Dropped,
}

/// A pack on the field: the local player's as the draft plan leaves them,
/// the other players' as the match state has them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct FieldPack {
    /// Its ID: its first unit's ID (R6.20).
    id: PackId,
    /// Its owner.
    owner: Slot,
    /// Its kind.
    kind: UnitKind,
    /// Its centre.
    centre: Vec2,
    /// Whether it is turned a quarter.
    rotated: bool,
    /// Where it comes from.
    origin: Origin,
    /// Its level (R17.6), for an own pack with what this round's plan makes
    /// of it: the levels bought (Q139) and those the card taken gives.
    level: u32,
    /// Its experience, after the levels bought.
    xp: u32,
    /// The gold paid for it (R20.9), which selling it returns.
    paid: u32,
}

impl FieldPack {
    /// Whether it is a pack of this round.
    fn this_round(&self) -> bool {
        self.origin != Origin::Earlier
    }
}

/// The facts of one frame of the screen, from the view.
#[derive(Debug)]
struct Build<'v> {
    /// The match.
    view: &'v MatchView<'v>,
    /// The build phase.
    phase: &'v BuildView<'v>,
    /// The local player's seat, if the layout has one.
    seat: Option<&'static SeatRow>,
    /// The local player as step 0 of R8.22 leaves them for the draft: with
    /// the card taken, and the gold and packs of its sells and moves. Prices
    /// and limits are asked of it. `None` when they have no seat.
    buyer: Option<PlayerState>,
    /// The local player as the whole draft leaves them (section 20.10, "The
    /// board as the draft leaves it"): what the screen shows and counts.
    after: Option<PlayerState>,
    /// Every pack on the field, in the order `build.next_pack` steps
    /// through them: the local player's in purchase order, then the other
    /// players' by slot and purchase order (section 10.5).
    packs: Vec<FieldPack>,
}

impl<'v> Build<'v> {
    fn new(view: &'v MatchView<'v>, phase: &'v BuildView<'v>) -> Build<'v> {
        let seat = layout(view.state.layout).seat(view.local_slot);
        // The draft is valid after every edit (R8.25); a plan that is not
        // changes nothing here.
        let as_it_was = || view.state.player(view.local_slot).cloned();
        let buyer = player_for_plan(view.state, view.local_slot, phase.plan)
            .ok()
            .or_else(as_it_was);
        let after = player_after_plan(view.state, view.local_slot, phase.plan)
            .ok()
            .or_else(as_it_was);
        let packs = field_packs(view, phase, after.as_ref());
        Build {
            view,
            phase,
            seat,
            buyer,
            after,
            packs,
        }
    }

    /// The player in `slot` as the screen shows them: the local player as
    /// the draft leaves them, another as the match state has them.
    fn player(&self, slot: Slot) -> Option<&PlayerState> {
        if slot == self.slot() {
            self.after.as_ref()
        } else {
            self.view.state.player(slot)
        }
    }

    /// What a pack of `kind` costs the local player now (R20.16).
    fn pack_price(&self, kind: UnitKind) -> u32 {
        let buyer = self.buyer.as_ref();
        buyer.map_or_else(|| pack(kind).cost, |player| pack_price(player, kind))
    }

    /// What the next level of a pack of `kind` costs them (R20.16).
    fn level_price(&self, kind: UnitKind) -> u32 {
        let buyer = self.buyer.as_ref();
        buyer.map_or_else(|| pack(kind).cost, |player| level_price(player, kind))
    }

    /// What the next tech for `kind` costs them after those the draft buys
    /// (R20.16).
    fn tech_price(&self, kind: UnitKind) -> u32 {
        let bought: Vec<OwnedTech> = self
            .plan()
            .techs
            .iter()
            .filter_map(|planned| {
                Some(OwnedTech {
                    kind: UnitKind::from_number(planned.kind)?,
                    tech: Tech::from_number(planned.tech)?,
                })
            })
            .collect();
        let buyer = self.buyer.as_ref();
        buyer.map_or(0, |player| next_tech_price(player, &bought, kind))
    }

    /// The packs the local player can buy this round (R20.20).
    fn packs_most(&self) -> u32 {
        self.buyer
            .as_ref()
            .map_or(0, |player| packs_per_round(self.state(), player))
    }

    fn state(&self) -> &'v MatchState {
        self.view.state
    }

    /// The round's offer of reinforcement cards; none for a player who is
    /// out (R20.2).
    fn offer(&self) -> Option<&'v Offer> {
        let offer = self.state().offer.as_ref();
        offer.filter(|_| !self.view.is_out(self.slot()))
    }

    fn slot(&self) -> Slot {
        self.view.local_slot
    }

    fn plan(&self) -> &'v RoundPlan {
        self.phase.plan
    }

    /// Whether the draft plan can still be edited. Otherwise nothing leaves
    /// the screen, and no edit can be made: a control that edits is faded
    /// and says "Locked in" (section 10.5, "Locked in"; Q130, A192).
    fn planning(&self) -> bool {
        self.phase.stage == BuildStage::Planning
    }

    /// The level `pack` has in the match state, before this round's plan.
    fn level_before(&self, pack: &FieldPack) -> u32 {
        self.state()
            .player(pack.owner)
            .and_then(|player| player.placed_pack(UnitId(pack.id.0)))
            .map_or(pack.level, |placed| placed.level)
    }

    /// Section 10.5 (A188): what the level line of the label of `pack` on
    /// the field carries after its name. The arrow shows while planning
    /// and after Lock in alike (A192).
    fn level_mark(&self, pack: &FieldPack) -> LevelMark {
        LevelMark {
            level: pack.level,
            can_level: pack.owner == self.slot()
                && !pack.this_round()
                && u64::from(pack.xp) >= level_threshold(pack.kind, pack.level),
            dropped: sell::is_drop(pack),
        }
    }

    /// Section 10.5 (A128): the range circles of the selected packs and of
    /// the pack under the pointer, each pack once, in that order, with its
    /// units' attack range and minimum range as the info box
    /// counts them.
    fn ranges(&self, selection: &[PackId], hovered: Option<PackId>) -> Vec<(PackId, Fx, Fx)> {
        let mut ranges: Vec<(PackId, Fx, Fx)> = Vec::new();
        for id in selection.iter().copied().chain(hovered) {
            if ranges.iter().any(|&(listed, _, _)| listed == id) {
                continue;
            }
            if let Some(pack) = self.pack(id)
                && let Some(player) = self.player(pack.owner)
            {
                let stats = player_stats(player, pack.kind, info_box::unit_level(pack.level));
                ranges.push((id, stats.range, stats.min_range));
            }
        }
        ranges
    }

    fn pack(&self, id: PackId) -> Option<&FieldPack> {
        self.packs.iter().find(|pack| pack.id == id)
    }

    /// Whether `pack` can be moved and rotated now: one of the local
    /// player's of this round; one of an earlier round that the draft moves
    /// already, or while a move is left (R20.23).
    fn can_move(&self, pack: &FieldPack) -> bool {
        self.planning()
            && pack.owner == self.slot()
            && (pack.this_round() || self.is_moved(pack.id) || self.phase.moves_left > 0)
    }

    /// Whether the draft moves the pack `id` of an earlier round.
    fn is_moved(&self, id: PackId) -> bool {
        let mut moves = self.plan().moves.iter();
        moves.any(|moved| moved.first_unit_id.0 == id.0)
    }

    /// Of `selection`, the packs that can be moved and rotated, in the
    /// field's order (section 10.5).
    fn movable(&self, selection: &[PackId]) -> Vec<PackId> {
        self.packs
            .iter()
            .filter(|pack| self.can_move(pack) && selection.contains(&pack.id))
            .map(|pack| pack.id)
            .collect()
    }

    /// Of `selection`, the packs a refund gives back: those bought this
    /// round, while planning (R20.24).
    fn refundable(&self, selection: &[PackId]) -> Vec<PackId> {
        if !self.planning() {
            return Vec::new();
        }
        self.packs
            .iter()
            .filter(|pack| pack.origin == Origin::Bought && selection.contains(&pack.id))
            .map(|pack| pack.id)
            .collect()
    }

    /// The draft plan with whether Skip counts as clicked: once the plan
    /// is locked in a skip is one whether it was clicked or not (R20.8).
    fn draft(&self) -> DraftShown<'v> {
        let draft = self.phase.draft();
        DraftShown {
            skip_clicked: draft.skip_clicked || !self.planning(),
            ..draft
        }
    }

    /// Whether `edit` would be accepted now, and why not.
    fn check(&self, edit: &DraftEdit) -> Result<(), EditRefusal> {
        check_edit(self.state(), self.slot(), self.draft(), edit)
    }

    /// Whether a pack of `kind` can be bought now, and why not.
    fn can_buy(&self, kind: UnitKind) -> Result<(), EditRefusal> {
        can_buy(self.state(), self.slot(), self.draft(), kind)
    }

    /// The gold `edit` would give back now, if it would be accepted: what
    /// the sale of a tech or a level taken back returns (R8.25).
    fn gold_back(&self, edit: &DraftEdit) -> Option<u32> {
        gold_back(self.state(), self.slot(), self.draft(), edit)
    }

    /// The player's gold after the plan (R8.22, step 5).
    fn gold(&self) -> u32 {
        gold_left(self.state(), self.slot(), self.draft())
    }

    /// The sells left of the round's, as "1 / 1" (R20.24).
    fn sells_shown(&self) -> String {
        let most = self
            .buyer
            .as_ref()
            .map_or(0, |player| sells_per_round(self.state(), player));
        count_of(self.phase.sells_left, most)
    }

    /// The moves left of the round's, as "1 / 1" (R20.23); `None` in a
    /// round without any.
    fn moves_shown(&self) -> Option<String> {
        let player = self.buyer.as_ref()?;
        let most = moves_per_round(self.state(), player);
        (most > 0).then(|| count_of(self.phase.moves_left, most))
    }

    /// The army value (R8.26) of the packs as the draft leaves them.
    fn army_value(&self) -> u32 {
        self.after.as_ref().map_or(0, army_value)
    }

    /// The world direction that points up the local player's screen at the
    /// seat's start (section 12.5).
    fn camera_up(&self) -> Direction {
        self.seat
            .map_or(Direction { x: 0, y: -1 }, |seat| seat.camera_up)
    }
}

/// Section 10.17, "Keyboard": the tutorial's coach panel went away while
/// it had focus, and on this screen focus goes to the field, where the
/// screen opens (section 10.5; Q216).
pub(crate) fn focus_field(ctx: &egui::Context) {
    ctx.memory_mut(|memory| memory.request_focus(field::field_id()));
}

/// Section 16.8, the Build screen of a round robin: the field is "the
/// player's own board in their planning frame: their half at the bottom,
/// and the opponent's packs from earlier rounds on the other half, turned
/// as they will stand in the battle (R16.6)". The match state as that field
/// shows it: the local player as they are, the opponent of this round's
/// pair (for a copy, the copied player) with every pack turned a half turn
/// about the arena's centre, and no other player. An opponent who has gone
/// out since the pairing has no units on the board (R16.6), and shows
/// none; a copy of such a player is still their army. `None` in every other
/// mode, whose field shows the match state itself.
///
/// `game` hands the renderer the same state, so the world and the labels
/// agree.
pub fn planning_state(view: &MatchView<'_>) -> Option<MatchState> {
    if !view.is_round_robin() {
        return None;
    }
    let local = view.local_slot;
    let facing = own_pair(view.pairs(), local).map(|pair| pair.opponent_of(local));
    let row = layout(view.state.layout);
    let mut state = view.state.clone();
    state.players.retain_mut(|player| {
        if player.slot == local {
            return true;
        }
        let Some((other, copy)) = facing else {
            return false;
        };
        if player.slot != other {
            return false;
        }
        if player.out && !copy {
            player.packs.clear();
        }
        for pack in &mut player.packs {
            pack.centre = half_turned(row.arena_width, row.arena_height, pack.centre);
        }
        true
    });
    Some(state)
}

/// Every pack on the field in the order of [`Build::packs`]: the local
/// player's as `after`, the player the draft leaves, has them. Another
/// player's packs of this round are not in the match state, so they are not
/// shown. In a round robin the field is the player's own board
/// ([`planning_state`]).
fn field_packs(
    view: &MatchView<'_>,
    phase: &BuildView<'_>,
    after: Option<&PlayerState>,
) -> Vec<FieldPack> {
    let planning = planning_state(view);
    let state = planning.as_ref().unwrap_or(view.state);
    let mut players: Vec<&PlayerState> = state
        .players
        .iter()
        .filter(|player| player.slot != view.local_slot)
        .collect();
    players.sort_by_key(|player| player.slot);
    let plan = phase.plan;
    let own = |placed: &PlacedPack| {
        let id = placed.first_unit_id;
        if plan.packs.iter().any(|bought| bought.first_unit_id == id) {
            Origin::Bought
        } else if plan.drops.iter().any(|drop| drop.pack.first_unit_id == id) {
            Origin::Dropped
        } else {
            Origin::Earlier
        }
    };
    after
        .into_iter()
        .chain(players)
        .flat_map(|player| {
            player.packs.iter().map(|placed| FieldPack {
                id: PackId(placed.first_unit_id.0),
                owner: player.slot,
                kind: placed.kind,
                centre: placed.centre,
                rotated: placed.rotated,
                origin: if player.slot == view.local_slot {
                    own(placed)
                } else {
                    Origin::Earlier
                },
                level: placed.level,
                xp: placed.xp,
                paid: placed.paid,
            })
        })
        .collect()
}

// ---------------------------------------------------------------------------
// What the player does.
// ---------------------------------------------------------------------------

/// A button of the toolbar that was pressed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Press {
    Undo,
    Grid,
    Rotate,
    Refund,
    LockIn,
}

impl State {
    /// Brings the state up to this frame's view: a new round starts afresh,
    /// a pack that is gone is no longer selected, a pack just bought is
    /// selected, nothing is dragged once the plan is locked in, and a
    /// notice that has had its time goes.
    fn begin_frame(&mut self, build: &Build<'_>, now_ms: u64) {
        self.now_ms = now_ms;
        self.edits_sent = 0;
        // Another match, or the same one played again from its first
        // round (the tutorial's match ID is the same every time).
        let match_id = build.view.match_id;
        if self.of_match != Some(match_id)
            || self.round.is_some_and(|round| build.phase.round < round)
        {
            self.of_match = Some(match_id);
            self.shop_to_top = true;
        }
        if self.round != Some(build.phase.round) {
            self.round = Some(build.phase.round);
            self.drag = None;
            self.awaiting_new_pack = None;
            self.notice = None;
            self.offer = offer::Panel::default();
            self.selling = sell::Selling::default();
            self.beacon = None;
        }
        self.begin_selling(build);
        self.begin_beacon(build);
        if let Some(before) = self.awaiting_new_pack.take()
            && let Some(new) = build.plan().packs.last()
        {
            // The pack bought is the last of the plan's packs; it is
            // selected by its first unit's ID once the view shows it.
            let id = PackId(new.first_unit_id.0);
            if !before.contains(&id) {
                self.selection = vec![id];
            }
        }
        self.selection.retain(|&id| build.pack(id).is_some());
        if !build.planning() && matches!(self.drag, Some(field::Drag::Packs { .. })) {
            self.drag = None;
        }
        // A pack that an edit removed (a sale, an undone purchase) leaves a
        // drag or a grab, which ends when no pack is left in it (section
        // 10.5, "Grabbing"; A123).
        if let Some(field::Drag::Packs { packs, .. }) = &mut self.drag {
            packs.retain(|&id| build.pack(id).is_some_and(|pack| build.can_move(pack)));
            if packs.is_empty() {
                self.drag = None;
            }
        }
        if self
            .notice
            .as_ref()
            .is_some_and(|notice| now_ms.saturating_sub(notice.since_ms) >= NOTICE_MS)
        {
            self.notice = None;
        }
    }

    /// Sends one edit of the draft plan. Every edit asked for in a frame is
    /// sent, in the order asked (section 10.5; Q133). The first of a frame
    /// is checked against the plan this frame's view shows and is not sent
    /// if that plan would refuse it. A later one meets a plan the earlier
    /// ones have changed, which this frame's view does not show, so it is
    /// sent unchecked: the session applies the edits one by one, and one it
    /// refuses changes nothing (R8.25).
    fn edit(
        &mut self,
        out: &mut UiOutput,
        build: &Build<'_>,
        edit: DraftEdit,
    ) -> Result<(), EditRefusal> {
        if self.edits_sent == 0 {
            build.check(&edit)?;
        }
        self.offer.after_edit(build, &edit);
        out.commands.push(Command::Draft(edit));
        self.edits_sent += 1;
        // A notice lasts until the next edit (section 10.5, "Cannot buy").
        self.notice = None;
        Ok(())
    }

    /// Says "Locked in" in place of the hint line for 5 seconds: a control
    /// that edits was tried once the plan was locked in (section 10.5,
    /// "Locked in"; A192).
    fn say_locked(&mut self, now_ms: u64) {
        self.say_words(text(&texts::LOCKED_IN).to_string(), now_ms);
    }

    /// Says `words` in place of the hint line for 5 seconds.
    fn say_words(&mut self, words: String, now_ms: u64) {
        self.notice = Some(Notice {
            words,
            since_ms: now_ms,
        });
    }

    /// Whether the offer's panel lies over the field.
    fn offer_open(&self, build: &Build<'_>) -> bool {
        self.offer.is_open(build)
    }

    /// Says why something cannot be bought, in place of the hint line, for
    /// 5 seconds or until the next edit (section 10.5, "Cannot buy"; Q129).
    fn say(&mut self, refusal: EditRefusal, packs_most: u32, now_ms: u64) {
        if let Some(words) = refusal_words(refusal, packs_most) {
            self.say_words(words, now_ms);
        }
    }

    /// One rebindable action of section 12.10. After Lock in the pack
    /// stepping and the grid stay active, and the actions that edit do
    /// nothing and show nothing (A192).
    fn act(
        &mut self,
        ctx: &egui::Context,
        action: Action,
        build: &Build<'_>,
        out: &mut UiOutput,
        shift: bool,
    ) {
        // While a card waits for a pack the keys step through the packs it
        // can be given (section 20.10).
        let stepping = self.offer.waits_for_pack(build);
        match action {
            Action::BuildNextPack if stepping => self.offer.step(build, true),
            Action::BuildPreviousPack if stepping => self.offer.step(build, false),
            Action::BuildNextPack if self.beacon.is_some() => self.step_beacon(build, true),
            Action::BuildPreviousPack if self.beacon.is_some() => self.step_beacon(build, false),
            Action::BuildNextPack if self.selling.on => self.step_sale(build, true),
            Action::BuildPreviousPack if self.selling.on => self.step_sale(build, false),
            Action::BuildNextPack => self.step_selection(build, true, shift),
            Action::BuildPreviousPack => self.step_selection(build, false, shift),
            Action::BuildToggleGrid => self.grid = !self.grid,
            Action::BuildCards => self.offer.toggle(),
            _ if !build.planning() => {}
            Action::BuildRotate => self.rotate(ctx, build, out),
            Action::BuildRefund => match self.refund_focus {
                Some((_, given)) => self.refund_bought(build, out, given),
                None => self.refund(build, out, &self.selection.clone()),
            },
            Action::BuildSellPack => self.sell_key(ctx, build, out),
            Action::BuildUndo => self.undo(build, out),
            Action::BuildLockIn => self.lock_in(out),
            _ => {}
        }
    }

    /// A button of the toolbar. After Lock in Grid still works, and Undo,
    /// Rotate and Refund change nothing and say "Locked in" (section 10.5,
    /// "Locked in"; A192).
    fn press(
        &mut self,
        ctx: &egui::Context,
        press: Press,
        build: &Build<'_>,
        out: &mut UiOutput,
        now_ms: u64,
    ) {
        if !build.planning() {
            match press {
                Press::Grid => self.grid = !self.grid,
                Press::Undo | Press::Rotate | Press::Refund => self.say_locked(now_ms),
                Press::LockIn => {}
            }
            return;
        }
        match press {
            Press::Undo => self.undo(build, out),
            Press::Grid => self.grid = !self.grid,
            Press::Rotate => self.rotate(ctx, build, out),
            Press::Refund => self.refund(build, out, &self.selection.clone()),
            Press::LockIn => self.lock_in(out),
        }
    }

    /// `build.rotate`, the toolbar's Rotate, and a middle click while packs
    /// are grabbed or dragged: each selected pack that can be changed, also
    /// while it follows the cursor (section 10.5, "Grabbing"). A turn the
    /// plan refuses says so.
    fn rotate(&mut self, ctx: &egui::Context, build: &Build<'_>, out: &mut UiOutput) {
        let packs = build.movable(&self.selection);
        if packs.is_empty() {
            return;
        }
        let turned = self.edit(out, build, DraftEdit::Rotate { packs });
        if let Err(refusal) = turned {
            if refusal == EditRefusal::NoMoveLeft {
                self.say(refusal, build.packs_most(), self.now_ms);
            } else {
                self.say_words(text(&texts::NO_ROOM_TO_TURN).to_string(), self.now_ms);
            }
        } else if matches!(self.drag, Some(field::Drag::Packs { .. })) {
            coach::note(ctx, coach::Deed::TurnPack);
        }
    }

    /// Escape or a right click while packs are grabbed: they go back where
    /// they were, and the selection stays (section 10.5, "Grabbing").
    /// Escape does the same to a drag under way.
    fn put_back(&mut self, ctx: &egui::Context) {
        if matches!(self.drag, Some(field::Drag::Packs { grabbed: true, .. })) {
            coach::note(ctx, coach::Deed::PutBack);
        }
        self.drag = None;
    }

    /// `build.refund`, the toolbar's Refund and the info box's: each of
    /// `packs` that was bought this round. The techs stay, also when a pack
    /// given back is the last of its kind (R8.25, Q151). Refused for want of
    /// room for Bulk Order's copy of another pack (R20.17), it says so.
    fn refund(&mut self, build: &Build<'_>, out: &mut UiOutput, packs: &[PackId]) {
        if !build.planning() {
            self.say_locked(self.now_ms);
            return;
        }
        let packs = build.refundable(packs);
        if packs.is_empty() {
            return;
        }
        if let Err(refusal) = self.edit(out, build, DraftEdit::Refund { packs }) {
            self.say(refusal, build.packs_most(), self.now_ms);
        }
    }

    /// The focus goes to the field when the box's pack went, which more
    /// edits than the `sent` before tell: the box goes with it (P71.12).
    fn focus_after_the_box(&self, ctx: &egui::Context, sent: usize) {
        if self.edits_sent > sent {
            focus::start_on(ctx, field::field_id());
        }
    }

    /// A right click on a tile or on Level up of the info box, or
    /// `build.refund` with one of them focused: the tech's last level bought
    /// this build phase is refunded, or the pack's last level bought in it
    /// taken back (R8.25; A195, Q428). With nothing there to give back, and once
    /// locked in, nothing happens, and nothing is said.
    fn refund_bought(&mut self, build: &Build<'_>, out: &mut UiOutput, given: info_box::Asked) {
        if !build.planning() {
            return;
        }
        if let Some(edit) = given.given_back() {
            self.edit(out, build, edit).ok();
        }
    }

    /// `build.undo`.
    fn undo(&mut self, build: &Build<'_>, out: &mut UiOutput) {
        if self.offer.undo_wait() {
            return;
        }
        if build.phase.can_undo {
            self.edit(out, build, DraftEdit::Undo).ok();
        }
    }

    /// `build.lock_in` (R8.28).
    fn lock_in(&mut self, out: &mut UiOutput) {
        out.commands.push(Command::LockIn);
    }

    /// `build.next_pack` and `build.previous_pack`: the next pack on the
    /// field after the last one selected; with Shift held it is added to
    /// the selection.
    fn step_selection(&mut self, build: &Build<'_>, forward: bool, extend: bool) {
        let count = build.packs.len();
        if count == 0 {
            return;
        }
        let current = self
            .selection
            .last()
            .and_then(|&id| build.packs.iter().position(|pack| pack.id == id));
        let next = match (current, forward) {
            (Some(index), true) => (index + 1) % count,
            (Some(index), false) => (index + count - 1) % count,
            (None, true) => 0,
            (None, false) => count - 1,
        };
        let id = build.packs[next].id;
        // The box will show another pack: `build.refund` asked for in this
        // frame is not the old box's tile's.
        self.refund_focus = None;
        if extend {
            self.selection.retain(|&selected| selected != id);
            self.selection.push(id);
        } else {
            self.selection = vec![id];
        }
    }

    /// Escape: cancels a drag or puts grabbed packs back, or else releases
    /// the Sell button over the field, or else drops the last point of a
    /// beacon being drawn, or else drops the
    /// choice a card waits for, or else folds the offer, or else clears the
    /// selection; with none of them it is left for the escape menu (section
    /// 10.5, "Focus and the field"; section 20.10).
    fn take_escape(&mut self, ctx: &egui::Context, build: &Build<'_>) {
        if !focus::escape_pressed(ctx) {
            return;
        }
        if self.drag.is_some() {
            self.put_back(ctx);
        } else if self.selling.on {
            self.selling = sell::Selling::default();
        } else if self.beacon.is_some() {
            self.drop_beacon_point();
        } else if !self.offer.take_escape(ctx, build) {
            if self.selection.is_empty() {
                return;
            }
            self.selection.clear();
        }
        focus::take_escape(ctx);
    }

    /// A shop item was clicked, or Enter pressed on it: its pack is bought
    /// at once. The draft plan drops it into the deploy zone at the free
    /// spot nearest the zone's centre, turned for the seat (R8.25), and it
    /// becomes the selection once the view shows it. Focus stays on the
    /// shop item (section 10.5, "Buying"; Q147). An item that cannot be
    /// bought buys nothing and says why (section 10.5, "Cannot buy"; Q129).
    fn buy(&mut self, build: &Build<'_>, out: &mut UiOutput, kind: UnitKind, now_ms: u64) {
        if !build.planning() {
            self.say_locked(now_ms);
            return;
        }
        if let Err(refusal) = build.can_buy(kind) {
            self.say(refusal, build.packs_most(), now_ms);
            return;
        }
        let before: Vec<PackId> = build
            .packs
            .iter()
            .filter(|pack| pack.this_round())
            .map(|pack| pack.id)
            .collect();
        match self.edit(out, build, DraftEdit::Buy { kind }) {
            Ok(()) => {
                self.drag = None;
                // The new pack becomes the selection.
                self.selling = sell::Selling::default();
                self.beacon = None;
                self.awaiting_new_pack = Some(before);
            }
            Err(refusal) => self.say(refusal, build.packs_most(), now_ms),
        }
    }

    /// Level up was pressed in the info box: the level is bought for the
    /// pack (R17.10). A pack that cannot level, or a player without the
    /// gold, buys nothing and says why: "Not enough XP" or "Not enough
    /// gold" (section 10.5, "Cannot buy").
    fn buy_level(&mut self, build: &Build<'_>, out: &mut UiOutput, pack: PackId, now_ms: u64) {
        if !build.planning() {
            self.say_locked(now_ms);
            return;
        }
        if let Err(refusal) = self.edit(out, build, DraftEdit::BuyLevel { pack }) {
            self.say(refusal, build.packs_most(), now_ms);
        }
    }

    /// A tech's tile was clicked in the info box, or Enter pressed on it:
    /// its next level is bought, from the box of any own pack, of this
    /// round or an earlier one (R8.27; Q130). A tile the player cannot
    /// afford buys nothing and says why, as the shop does (section 10.5,
    /// "Contents"; Q129).
    fn buy_tech(
        &mut self,
        build: &Build<'_>,
        out: &mut UiOutput,
        kind: UnitKind,
        tech: Tech,
        now_ms: u64,
    ) {
        if !build.planning() {
            self.say_locked(now_ms);
            return;
        }
        if let Err(refusal) = self.edit(out, build, DraftEdit::BuyTech { kind, tech }) {
            self.say(refusal, build.packs_most(), now_ms);
        }
    }
}

// ---------------------------------------------------------------------------
// Words.
// ---------------------------------------------------------------------------

/// What the level line of a pack's label on the field carries after its
/// name (section 10.5; A188, A196).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct LevelMark {
    /// The pack's level, an own pack's with the levels bought this round.
    level: u32,
    /// Whether the label ends in the level-up arrow: an own pack of an
    /// earlier round that can level (R17.10).
    can_level: bool,
    /// Whether the label starts with the mark of a pack dropped this round
    /// (section 20.10).
    dropped: bool,
}

impl LevelMark {
    /// How many diamonds follow the name: one for each level
    /// from level 2 to level 5, and none at level 1 or from level 6, where
    /// the label says "Lv N" instead.
    fn diamonds(self) -> usize {
        if self.level >= 2 {
            info_box::level_diamonds(self.level)
        } else {
            0
        }
    }
}

/// The words of the level line of a pack's label on the field (section
/// 10.5; A188, A196): the pack's name where it shows (`named`), as
/// "Strikers", and from level 6, where no diamonds are drawn, "Strikers ·
/// Lv 6", or "Lv 6" without the name. The round a pack was bought is not
/// written. Empty where the line has no words.
fn field_label(kind: UnitKind, level: u32, named: bool) -> String {
    let lettered = level > info_box::MOST_DIAMONDS;
    let level = level.to_string();
    match (named, lettered) {
        (true, true) => put(
            text(&texts::PACK_LABEL_LEVEL),
            &[("LABEL", pack_name(kind)), ("LEVEL", &level)],
        ),
        (true, false) => pack_name(kind).to_string(),
        (false, true) => put(text(&texts::PACK_LEVEL), &[("LEVEL", &level)]),
        (false, false) => String::new(),
    }
}

/// "N / M", as the top bar counts packs, sells and moves.
fn count_of(number: u32, most: u32) -> String {
    let (number, most) = (number.to_string(), most.to_string());
    fill(&texts::PACK_COUNT, &[(NUMBER, &number), ("M", &most)])
}

/// `template` with each placeholder replaced by its value, scanning it once
/// from the start: at each place the longest placeholder that stands there
/// wins, and a value is never searched again. Unlike [`fill`] it also
/// replaces a placeholder that touches a letter, as the N of "RN".
fn put(template: &str, values: &[(&str, &str)]) -> String {
    let mut out = String::new();
    let mut rest = template;
    'scan: while let Some(first) = rest.chars().next() {
        let mut found: Option<(&str, &str)> = None;
        for &(placeholder, value) in values {
            if !placeholder.is_empty()
                && rest.starts_with(placeholder)
                && found.is_none_or(|(longest, _)| placeholder.len() > longest.len())
            {
                found = Some((placeholder, value));
            }
        }
        if let Some((placeholder, value)) = found {
            out.push_str(value);
            rest = &rest[placeholder.len()..];
            continue 'scan;
        }
        out.push(first);
        rest = &rest[first.len_utf8()..];
    }
    out
}

/// A pack's unit count: "3 units", "1 unit".
pub(crate) fn unit_count(kind: UnitKind) -> String {
    match pack(kind).size {
        1 => text(&texts::ONE_UNIT).to_string(),
        size => fill(&texts::UNITS, &[(NUMBER, &size.to_string())]),
    }
}

/// Why a pack or a tech cannot be bought, in the words of section 10.5,
/// "Cannot buy"; `None` for a refusal the screen does not say in words.
/// `packs_most` is the match's packs per round (A142).
fn refusal_words(refusal: EditRefusal, packs_most: u32) -> Option<String> {
    let words = match refusal {
        EditRefusal::NotEnoughGold => text(&texts::NOT_ENOUGH_GOLD).to_string(),
        EditRefusal::PackLimit => fill(&texts::PACK_LIMIT, &[(NUMBER, &packs_most.to_string())]),
        EditRefusal::NoRoom => text(&texts::NO_ROOM).to_string(),
        EditRefusal::NoSellLeft => text(&texts::NO_SELL_LEFT).to_string(),
        EditRefusal::NoMoveLeft => text(&texts::NO_MOVE_LEFT).to_string(),
        EditRefusal::Beacon(fault) => text(beacon::fault_words(fault)?).to_string(),
        EditRefusal::Level(_) => text(&texts::NOT_ENOUGH_XP).to_string(),
        _ => return None,
    };
    Some(words)
}

/// Paints the warning sign that goes with a refusal said in words: a
/// triangle with an exclamation mark, in the warning colour (R11.4: alerts
/// carry an icon and words).
fn paint_warning(painter: &egui::Painter, rect: Rect) {
    let warning = crate::base::theme::colour(crate::base::theme::COLOURS.warning);
    let stroke = egui::Stroke::new(1.5, warning);
    let at = |x: f32, y: f32| rect.lerp_inside(egui::vec2(x, y));
    painter.add(egui::Shape::closed_line(
        vec![at(0.5, 0.05), at(0.95, 0.95), at(0.05, 0.95)],
        stroke,
    ));
    painter.line_segment([at(0.5, 0.35), at(0.5, 0.65)], stroke);
    painter.circle_filled(at(0.5, 0.8), 1.0, warning);
}

/// The key of an action as the player reads it: the first of its two slots
/// that holds one.
fn bound_key(bindings: &Bindings, action: Action) -> Option<String> {
    bindings.of(action).iter().flatten().next().map(key_label)
}

/// The key of an action as the hint line and the toolbar's tooltips show
/// it: its bound key, or "unbound" where it has none (section 10.5; Q125).
/// The Battle screen's speed tooltip names its keys the same way (section
/// 10.6; Q301).
pub(crate) fn key_or_unbound(bindings: &Bindings, action: Action) -> String {
    bound_key(bindings, action).unwrap_or_else(|| text(&texts::UNBOUND).to_string())
}

/// What names the control of one hint of the toolbar's hint line.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HintKey {
    /// Grabbing or dragging with the left button of the mouse, which is not
    /// rebindable (section 12.10): "Click twice or drag" (Q241).
    Drag,
    /// A drag with the right button of the mouse: "Right drag" (Q241).
    RightDrag,
    /// The wheel of the mouse, which is not rebindable either: "Wheel".
    Wheel,
    /// The key bound to this action at that moment: the first of its two
    /// slots that holds one.
    Bound(Action),
}

/// What a hint says its control does.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HintEffect {
    /// "move".
    Move,
    /// "rotate".
    Rotate,
    /// "refund".
    Refund,
    /// "sell".
    Sell,
    /// "grid".
    Grid,
    /// "undo".
    Undo,
    /// "zoom".
    Zoom,
    /// "pan" (Q241).
    Pan,
}

/// One hint of the toolbar's hint line: a control and what it does, shown as
/// "R: rotate".
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Hint {
    /// What names the control.
    pub key: HintKey,
    /// What it does.
    pub effect: HintEffect,
}

/// Section 10.5, the toolbar: the hints of the hint line, in the order they
/// are shown. With the default keys the line reads "Click twice or drag:
/// move · R: rotate · Z: refund · X: sell · G: grid · Ctrl+Z: undo · Right drag: pan ·
/// Wheel: zoom" (Q241).
pub const HINT_LINE: [Hint; 8] = [
    Hint {
        key: HintKey::Drag,
        effect: HintEffect::Move,
    },
    Hint {
        key: HintKey::Bound(Action::BuildRotate),
        effect: HintEffect::Rotate,
    },
    Hint {
        key: HintKey::Bound(Action::BuildRefund),
        effect: HintEffect::Refund,
    },
    Hint {
        key: HintKey::Bound(Action::BuildSellPack),
        effect: HintEffect::Sell,
    },
    Hint {
        key: HintKey::Bound(Action::BuildToggleGrid),
        effect: HintEffect::Grid,
    },
    Hint {
        key: HintKey::Bound(Action::BuildUndo),
        effect: HintEffect::Undo,
    },
    Hint {
        key: HintKey::RightDrag,
        effect: HintEffect::Pan,
    },
    Hint {
        key: HintKey::Wheel,
        effect: HintEffect::Zoom,
    },
];

/// Section 10.5, the toolbar: the text of the hint line, built from
/// [`HINT_LINE`] with the keys bound at that moment (the bindings of the
/// settings in effect) and the words of the text table. It is one line of
/// small muted text between Refund and Lock in, cut at the end and never
/// wrapped where the toolbar is too narrow. An action with no key keeps its
/// place, with "unbound" where the key would be, as "unbound: rotate"
/// (Q125).
pub fn hint_line(bindings: &Bindings) -> String {
    let separator = format!(" {} ", text(&texts::HINT_SEPARATOR));
    HINT_LINE
        .iter()
        .map(|hint| {
            let key = match hint.key {
                HintKey::Drag => text(&texts::HINT_DRAG).to_string(),
                HintKey::RightDrag => text(&texts::HINT_RIGHT_DRAG).to_string(),
                HintKey::Wheel => text(&texts::HINT_WHEEL).to_string(),
                HintKey::Bound(action) => key_or_unbound(bindings, action),
            };
            let effect = text(match hint.effect {
                HintEffect::Move => &texts::HINT_MOVE,
                HintEffect::Rotate => &texts::HINT_ROTATE,
                HintEffect::Refund => &texts::HINT_REFUND,
                HintEffect::Sell => &texts::HINT_SELL,
                HintEffect::Grid => &texts::HINT_GRID,
                HintEffect::Undo => &texts::HINT_UNDO,
                HintEffect::Zoom => &texts::HINT_ZOOM,
                HintEffect::Pan => &texts::HINT_PAN,
            });
            fill(&texts::HINT, &[("KEY", &key), ("EFFECT", effect)])
        })
        .collect::<Vec<_>>()
        .join(&separator)
}

/// The screen's part of the text table.
pub const TEXT: &[TextEntry] = &texts::ALL;
