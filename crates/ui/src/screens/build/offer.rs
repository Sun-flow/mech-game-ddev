//! The offer of reinforcement cards (SPECS.md section 20.10, "The offer"):
//! the panel over the top of the field with the round's cards and Skip, the
//! line in which a card asks for its choice, and the tab the panel folds
//! to. What is taken is the draft plan's ([`session::DraftEdit::TakeCard`]
//! and its two companions); this file keeps only whether the panel is open
//! and the choice a card still waits for, which "enters the draft only when
//! its choice is complete" (R20.8).

use std::sync::Arc;

use egui::{
    Align2, Area, Galley, Id, Order, Painter, Rect, Response, Role, ScrollArea, Sense, Shape,
    Stroke, TextStyle, Ui, UiBuilder, Vec2, WidgetInfo,
};
use session::{DraftEdit, EditRefusal};
use sim::data::{Asks, SKIP_GOLD, card_row, techs_for};
use sim::rules::{card_cost, level_threshold};
use sim::{Card, Offer, OfferedCard, PackId, RoundPlan, Tech, UnitKind};

use super::{Build, FieldPack, State, field, shop, texts};
use crate::base::card_texts::{self, card_text, category_name, offered_name, variant_kind};
use crate::base::context::text;
use crate::base::controls::paint_tick;
use crate::base::focus::{self, Group, GroupAxis};
use crate::base::pieces::{
    Looks, NAME, NUMBER, faded_painter, fill, kind_name, pack_name, paint_kind_icon, team_colour,
    thousands,
};
use crate::base::theme::{
    COLOURS, CONTROL_HEIGHT_POINTS, CONTROL_OUTLINE, ITEM_SPACING_POINTS,
    PANEL_CORNER_RADIUS_POINTS, choice_outline, colour, font, outline_stroke, paint_control_box,
};
use crate::frame::UiOutput;

/// The space between the panel and the edges of the field, and between two
/// cards, in points.
const GAP: f32 = 10.0;
/// The space between the field's top edge and the panel, in points.
const TOP_GAP: f32 = 8.0;
/// The space between a card's or the panel's edge and what is in it, in
/// points.
const MARGIN: f32 = 12.0;
/// The height of the panel's heading row, in points.
const HEADING_HEIGHT: f32 = 40.0;
/// A card's least height, in points, while all stand in one row; a text
/// that needs more raises them all.
const CARD_HEIGHT: f32 = 128.0;
/// The narrowest a card may be, in points: where four in a row would be
/// narrower they stand two by two (section 10.13).
const CARD_MIN_WIDTH: f32 = 150.0;
/// The most width the Skip button takes, in points.
const SKIP_WIDTH: f32 = 130.0;
/// The part of the field the panel leaves free under it, in points: room
/// for the timer alert in its corner.
const FIELD_KEPT: f32 = 90.0;
/// The least height the cards are given to end above the info box, in
/// points.
const LEAST_SEEN: f32 = 120.0;
/// The side of a kind's shape on a card and on a kind's tile, in points.
const SHAPE: f32 = 18.0;
/// The side of the tick beside what is chosen, in points.
const TICK: f32 = 16.0;
/// The space between two lines of a card, in points.
const LINE_GAP: f32 = 4.0;

/// What the panel keeps from one frame to the next.
#[derive(Clone, PartialEq, Debug)]
pub(super) struct Panel {
    /// Whether the panel is open rather than folded to its tab.
    open: bool,
    /// Whether it has folded by itself this round, which it does once.
    folded_itself: bool,
    /// The cards and Skip, one stop in the Tab order.
    cards: Group,
    /// The kinds a waiting card may be given, and the techs after them.
    kinds: Group,
    techs: Group,
    /// The card clicked that still waits for its choice.
    wait: Option<Wait>,
    /// Whether a control of the panel had the keyboard focus in the last
    /// frame: the interface library takes it away at a press of Escape,
    /// before the screen can ask.
    had_focus: bool,
    /// The control the focus goes to in the next frame: in the frame of a
    /// click the interface library takes it from every control the click
    /// did not hit.
    focus_to: Option<Id>,
    /// Whether the waiting card's question is to be scrolled into view.
    reveal: bool,
}

impl Default for Panel {
    /// The panel as a build phase opens: open, with nothing waiting.
    fn default() -> Panel {
        Panel {
            open: true,
            folded_itself: false,
            cards: Group::default(),
            kinds: Group::default(),
            techs: Group::default(),
            wait: None,
            had_focus: false,
            focus_to: None,
            reveal: false,
        }
    }
}

/// A card that waits for its choice.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Wait {
    /// Its position in the offer, 1 to 4.
    position: u8,
    /// The kind chosen already, where a tech is still asked for.
    kind: Option<UnitKind>,
    /// The pack `build.next_pack` stepped to.
    stepped: Option<PackId>,
    /// Whether choosing the card unmarked a card or Skip, which is a step
    /// of Undo (R20.8).
    unmarked: bool,
}

/// What the player chose for a card, as [`DraftEdit::TakeCard`] carries it.
type Choice = (Option<UnitKind>, Option<Tech>, Option<PackId>);

/// What is marked in the panel.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Marked {
    Nothing,
    Skip,
    Card(u8),
}

/// What was clicked in the panel this frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Clicked {
    Fold,
    Card(u8),
    Skip,
    Kind(UnitKind),
    Tech(Tech),
}

/// The fold button's and the tab's ID: one control in two shapes, so the
/// focus stays on it when the panel folds and opens.
fn toggle_id() -> Id {
    Id::unique("build_offer_toggle")
}

/// A card's ID, by its position in the offer.
fn card_id(position: u8) -> Id {
    Id::unique("build_offer_card").with(position)
}

/// What the draft plan holds of the offer. Locking in with nothing chosen
/// is a skip (R20.8), so from then on Skip is what is marked.
fn marked(build: &Build<'_>) -> Marked {
    match build.plan().card {
        RoundPlan::NO_CARD if build.draft().skip_clicked => Marked::Skip,
        RoundPlan::NO_CARD => Marked::Nothing,
        position => Marked::Card(position),
    }
}

/// What the card at `position` asks for.
fn asks(offer: &Offer, position: u8) -> Asks {
    offer
        .at(position)
        .map_or(Asks::NONE, |offered| card_row(offered.card).asks)
}

fn take(position: u8, (kind, tech, pack): Choice) -> DraftEdit {
    DraftEdit::TakeCard {
        position,
        kind,
        tech,
        pack,
    }
}

/// Every choice that could complete the card, given what is chosen: the
/// plan's check says which of them the rules accept.
fn choices<'b>(
    build: &'b Build<'_>,
    offered: &OfferedCard,
    chosen_kind: Option<UnitKind>,
) -> Box<dyn Iterator<Item = Choice> + 'b> {
    let row = card_row(offered.card);
    if row.asks.pack {
        // R20.18: "packs placed in earlier rounds only".
        let own = build
            .planning
            .packs
            .iter()
            .filter(|pack| pack.owner == build.slot() && !pack.this_round());
        return Box::new(own.map(|pack| (None, None, Some(pack.id))));
    }
    if !row.asks.kind {
        return Box::new(std::iter::once((None, None, None)));
    }
    let kinds = shop::offered(build)
        .into_iter()
        .filter(move |&kind| {
            row.needs_tier
                .is_none_or(|tier| sim::data::pack(kind).tier == tier)
        })
        .filter(move |&kind| chosen_kind.is_none_or(|chosen| chosen == kind));
    if !row.asks.tech {
        return Box::new(kinds.map(|kind| (Some(kind), None, None)));
    }
    // Cross-Training gives a kind a tech it is not listed for; every other
    // card gives one it is (R20.14, R20.18).
    let listed = offered.card != Card::CrossTraining;
    Box::new(kinds.flat_map(move |kind| {
        Tech::ALL
            .into_iter()
            .filter(move |tech| techs_for(kind).contains(tech) == listed)
            .map(move |tech| (Some(kind), Some(tech), None))
    }))
}

/// Whether the card at `position` could be taken now with some choice, and
/// why not. Its cost is the same whatever is chosen, so the first choice
/// the rules accept answers for all.
fn check_card(build: &Build<'_>, offer: &Offer, position: u8) -> Result<(), EditRefusal> {
    let offered = offer.at(position).ok_or(EditRefusal::Card)?;
    choices(build, offered, None)
        .map(|choice| build.check(&take(position, choice)))
        .find(|checked| *checked != Err(EditRefusal::Card))
        .unwrap_or(Err(EditRefusal::Card))
}

/// The kinds and then the techs a waiting card can be given, each once and
/// in the order they are offered: the techs once the kind is chosen.
fn open_choices(build: &Build<'_>, offer: &Offer, wait: Wait) -> (Vec<UnitKind>, Vec<Tech>) {
    let Some(offered) = offer.at(wait.position) else {
        return (Vec::new(), Vec::new());
    };
    let fits = |choice: &Choice| build.check(&take(wait.position, *choice)).is_ok();
    let mut kinds: Vec<UnitKind> = Vec::new();
    for choice in choices(build, offered, None) {
        // A kind is listed once one of its techs fits.
        if let (Some(kind), _, _) = choice
            && !kinds.contains(&kind)
            && fits(&choice)
        {
            kinds.push(kind);
        }
    }
    let techs = if wait.kind.is_some() {
        choices(build, offered, wait.kind)
            .filter(fits)
            .filter_map(|(_, tech, _)| tech)
            .collect()
    } else {
        Vec::new()
    };
    (kinds, techs)
}

impl Panel {
    /// The open panel with the card at `position` waiting for its choice,
    /// for the checks of a screen a test cannot click through.
    #[cfg(test)]
    pub(super) fn waiting(position: u8, kind: Option<UnitKind>) -> Panel {
        Panel {
            wait: Some(Wait {
                position,
                kind,
                stepped: None,
                unmarked: false,
            }),
            ..Panel::default()
        }
    }

    /// The card that waits for a click on a pack, if one does.
    fn pack_wait(&self, build: &Build<'_>) -> Option<Wait> {
        let offer = build.offer()?;
        self.wait
            .filter(|wait| build.planning() && asks(offer, wait.position).pack)
    }

    /// Whether a click on the field chooses a pack for a card.
    pub(super) fn waits_for_pack(&self, build: &Build<'_>) -> bool {
        self.pack_wait(build).is_some()
    }

    /// The packs that can be chosen for the waiting card, in the field's
    /// order.
    pub(super) fn packs<'b>(&self, build: &'b Build<'_>) -> Vec<&'b FieldPack> {
        let Some(wait) = self.pack_wait(build) else {
            return Vec::new();
        };
        build
            .planning
            .packs
            .iter()
            .filter(|pack| {
                build
                    .check(&take(wait.position, (None, None, Some(pack.id))))
                    .is_ok()
            })
            .collect()
    }

    /// The pack the keys stepped to.
    pub(super) fn stepped(&self) -> Option<PackId> {
        self.wait.and_then(|wait| wait.stepped)
    }

    /// `build.next_pack` and `build.previous_pack` while a card waits for a
    /// pack: through the packs that can be chosen, round and round.
    pub(super) fn step(&mut self, build: &Build<'_>, forward: bool) {
        let packs = self.packs(build);
        let Some(last) = packs.len().checked_sub(1) else {
            return;
        };
        let current = packs
            .iter()
            .position(|pack| Some(pack.id) == self.stepped());
        let next = match (current, forward) {
            (Some(index), true) if index < last => index + 1,
            (Some(index), false) if index > 0 => index - 1,
            (Some(_) | None, true) => 0,
            (Some(_) | None, false) => last,
        };
        if let Some(wait) = &mut self.wait {
            wait.stepped = Some(packs[next].id);
        }
    }

    /// What the waiting card would do to `pack`, said at the pointer:
    /// "Strikers: level 1 to 2".
    pub(super) fn effect(&self, build: &Build<'_>, pack: &FieldPack) -> Option<String> {
        let wait = self.pack_wait(build)?;
        let card = build.offer()?.at(wait.position)?.card;
        let name = pack_name(pack.kind);
        Some(if card == Card::Drill {
            // R20.18: half of the next threshold, rounded down, "before the
            // plan's levels", so of the level in the match state.
            let gained = level_threshold(pack.kind, build.level_before(pack)) / 2;
            let gained = thousands(i64::try_from(gained).unwrap_or(i64::MAX));
            fill(&texts::OFFER_GAINS_XP, &[(NAME, name), (NUMBER, &gained)])
        } else {
            // The level the pack's label shows, with this round's (Q139).
            let level = pack.level;
            fill(
                &texts::OFFER_GAINS_LEVEL,
                &[
                    (NAME, name),
                    (NUMBER, &level.to_string()),
                    ("M", &(level + 1).to_string()),
                ],
            )
        })
    }

    /// Whether the panel lies over the field.
    pub(super) fn is_open(&self, build: &Build<'_>) -> bool {
        self.open && build.offer().is_some()
    }

    /// `build.cards`: folds the panel, or opens it.
    pub(super) fn toggle(&mut self) {
        self.open = !self.open;
        if self.had_focus {
            self.focus_to = Some(toggle_id());
        }
    }

    /// Drops the choice a card waits for, and leaves the focus alone.
    pub(super) fn drop_wait(&mut self) {
        self.wait = None;
    }

    /// Undo: drops the waiting choice. Whether that is all there is to undo:
    /// where choosing the card unmarked something the plan has a step for
    /// it (P71.9).
    pub(super) fn undo_wait(&mut self) -> bool {
        let Some(wait) = self.wait.take() else {
            return false;
        };
        if self.had_focus {
            self.focus_to = Some(card_id(wait.position));
        }
        !wait.unmarked
    }

    /// Escape: drops the waiting choice, or else folds the panel; whether
    /// there was either (P71.9). A focus that was in the panel goes to the
    /// card that waited, or to the tab.
    pub(super) fn take_escape(&mut self, ctx: &egui::Context, build: &Build<'_>) -> bool {
        let goes_to = if let Some(wait) = self.wait.take() {
            card_id(wait.position)
        } else if self.is_open(build) {
            self.open = false;
            toggle_id()
        } else {
            return false;
        };
        if self.had_focus {
            ctx.memory_mut(|memory| memory.request_focus(goes_to));
        }
        true
    }

    /// An edit was sent: the panel "folds by itself at the first purchase
    /// after a choice", once a round (P71.9).
    pub(super) fn after_edit(&mut self, build: &Build<'_>, edit: &DraftEdit) {
        let purchase = matches!(
            edit,
            DraftEdit::Buy { .. } | DraftEdit::BuyTech { .. } | DraftEdit::BuyLevel { .. }
        );
        if purchase
            && !self.folded_itself
            && build.offer().is_some()
            && marked(build) != Marked::Nothing
        {
            self.open = false;
            self.folded_itself = true;
        }
    }
}

impl State {
    /// A click on a pack, or Enter on the one stepped to, while a card
    /// waits for a pack: it is taken with that pack. A pack that cannot be
    /// chosen changes nothing.
    pub(super) fn choose_pack(&mut self, build: &Build<'_>, out: &mut UiOutput, pack: PackId) {
        if let Some(wait) = self.offer.pack_wait(build)
            && self
                .edit(out, build, take(wait.position, (None, None, Some(pack))))
                .is_ok()
        {
            self.offer.wait = None;
        }
    }

    /// Says why a card or Skip was refused.
    fn say_card(&mut self, refusal: EditRefusal, build: &Build<'_>, now_ms: u64) {
        if refusal == EditRefusal::Card {
            self.say_words(text(&texts::OFFER_NO_CHOICE).to_string(), now_ms);
        } else if matches!(
            refusal,
            EditRefusal::NoSellLeft | EditRefusal::NoMoveLeft | EditRefusal::Beacon(_)
        ) {
            // The draft uses what the card taken gives.
            self.say_words(text(&texts::OFFER_IN_USE).to_string(), now_ms);
        } else {
            self.say(refusal, build.packs_most(), now_ms);
        }
    }

    /// Something in the panel was clicked, or Space or Enter pressed on it.
    fn offer_clicked(
        &mut self,
        build: &Build<'_>,
        offer: &Offer,
        out: &mut UiOutput,
        clicked: Clicked,
        now_ms: u64,
    ) {
        if clicked == Clicked::Fold {
            self.offer.toggle();
            return;
        }
        if !build.planning() {
            self.say_locked(now_ms);
            return;
        }
        let now = marked(build);
        let result = match clicked {
            Clicked::Fold => Ok(()),
            Clicked::Skip => {
                self.offer.wait = None;
                let edit = if now == Marked::Skip {
                    DraftEdit::ClearCard
                } else {
                    DraftEdit::SkipCard
                };
                self.edit(out, build, edit)
            }
            Clicked::Card(position) if now == Marked::Card(position) => {
                self.edit(out, build, DraftEdit::ClearCard)
            }
            Clicked::Card(position) => self.try_card(build, offer, out, position),
            Clicked::Kind(kind) => {
                let Some(wait) = self.offer.wait else {
                    return;
                };
                if asks(offer, wait.position).tech {
                    // The kind chosen is left again by a second click.
                    let kind = (wait.kind != Some(kind)).then_some(kind);
                    self.offer.wait = Some(Wait { kind, ..wait });
                    self.offer.techs = Group::default();
                    self.offer.reveal = true;
                    Ok(())
                } else {
                    self.complete(build, out, wait, (Some(kind), None, None))
                }
            }
            Clicked::Tech(tech) => {
                let Some(wait) = self.offer.wait else {
                    return;
                };
                self.complete(build, out, wait, (wait.kind, Some(tech), None))
            }
        };
        if let Err(refusal) = result {
            self.say_card(refusal, build, now_ms);
        }
    }

    /// The last part of a choice: the card is taken, and the focus goes
    /// back to it from the tile, which is gone.
    fn complete(
        &mut self,
        build: &Build<'_>,
        out: &mut UiOutput,
        wait: Wait,
        choice: Choice,
    ) -> Result<(), EditRefusal> {
        self.edit(out, build, take(wait.position, choice))?;
        self.offer.wait = None;
        self.offer.cards = Group::starting_at(usize::from(wait.position) - 1);
        self.offer.focus_to = Some(card_id(wait.position));
        Ok(())
    }

    /// A card that is not marked was clicked: it is taken, or starts to
    /// wait for its choice, or, waiting already, stops.
    fn try_card(
        &mut self,
        build: &Build<'_>,
        offer: &Offer,
        out: &mut UiOutput,
        position: u8,
    ) -> Result<(), EditRefusal> {
        if self
            .offer
            .wait
            .is_some_and(|wait| wait.position == position)
        {
            self.offer.wait = None;
            return Ok(());
        }
        check_card(build, offer, position)?;
        let asks = asks(offer, position);
        if asks == Asks::NONE {
            self.edit(out, build, take(position, (None, None, None)))?;
            self.offer.wait = None;
            return Ok(());
        }
        // R20.8: until the choice is complete the draft holds a skip, and
        // "choosing a card unmarks it at once, also while the card still
        // waits for its choice".
        let unmarked = marked(build) != Marked::Nothing;
        if unmarked {
            self.edit(out, build, DraftEdit::ClearCard)?;
        }
        self.offer.reveal = true;
        self.offer.wait = Some(Wait {
            position,
            kind: None,
            stepped: None,
            unmarked,
        });
        self.offer.kinds = Group::default();
        self.offer.techs = Group::default();
        if asks.pack {
            // A drag would hold the button the choice needs.
            self.drag = None;
            // The group would give the clicked card the focus.
            self.offer.cards = Group::starting_at(usize::from(position) - 1);
            self.offer.focus_to = Some(field::field_id());
        }
        Ok(())
    }
}

/// What the panel has to keep clear of, in points.
pub(super) struct Room {
    /// The arena view.
    pub(super) field: Rect,
    /// The standings list of a larger match, where it is drawn.
    pub(super) standings: Option<Rect>,
    /// Where the info box would stand.
    pub(super) info_box: Option<Rect>,
}

impl Room {
    /// How low the open panel may reach from `top`: the timer alert needs
    /// the lowest part of the field, and the info box what it covers, where
    /// that leaves the panel [`LEAST_SEEN`] (P71.9).
    fn bottom(&self, top: f32) -> f32 {
        let lowest = self.field.bottom() - FIELD_KEPT;
        self.info_box
            .map(|info| info.top() - GAP)
            .filter(|bottom| bottom - top >= HEADING_HEIGHT + LEAST_SEEN + MARGIN)
            .map_or(lowest, |bottom| bottom.min(lowest))
    }
}

/// What the panel took of the field, in points.
pub(super) struct Shown {
    /// The panel or its tab.
    pub(super) rect: Rect,
    /// Whether the panel is open.
    pub(super) open: bool,
}

/// Shows the panel, or its tab, over the top of `field`; the tab stands
/// right of the `standings` where a match has them. `None` in a round
/// without an offer (R20.2).
pub(super) fn show(
    ctx: &egui::Context,
    state: &mut State,
    build: &Build<'_>,
    around: &Room,
    looks: &Looks,
    out: &mut UiOutput,
    now_ms: u64,
) -> Option<Shown> {
    let offer = build.offer()?;
    let field = around.field;
    if let Some(id) = state.offer.focus_to.take() {
        ctx.memory_mut(|memory| memory.request_focus(id));
    }
    if !build.planning() {
        state.offer.wait = None;
    } else if let Some(wait) = state.offer.wait
        && let Err(refusal) = check_card(build, offer, wait.position)
    {
        // It could no longer be taken, as when its gold was spent on a pack
        // (P71.9).
        state.offer.wait = None;
        state.say_card(refusal, build, now_ms);
    }
    let open = state.offer.open;
    let left = match around.standings {
        Some(list) if !open => list.right() + GAP,
        _ => field.left() + GAP,
    };
    let top = field.top() + TOP_GAP;
    let room = Rect::from_min_max(
        egui::pos2(left, top),
        egui::pos2(field.right() - GAP, around.bottom(top)),
    );
    let area = Area::new(Id::unique("build_offer"))
        .order(Order::Middle)
        .constrain(false)
        .fixed_pos(room.min)
        .show(ctx, |ui| {
            ui.set_clip_rect(field.intersect(ui.ctx().content_rect()));
            state.offer.had_focus = false;
            if open {
                panel(ui, state, build, offer, room, looks)
            } else {
                tab(ui, build, offer, room)
            }
        });
    if let Some(clicked) = area.inner {
        state.offer_clicked(build, offer, out, clicked, now_ms);
        ctx.request_repaint();
    }
    Some(Shown {
        rect: area.response.rect,
        open,
    })
}

/// The box of the panel and of its tab.
fn paint_box(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, PANEL_CORNER_RADIUS_POINTS, colour(COLOURS.panel));
    painter.rect_stroke(
        rect,
        PANEL_CORNER_RADIUS_POINTS,
        outline_stroke(CONTROL_OUTLINE),
        egui::StrokeKind::Inside,
    );
}

/// A chevron about `centre`, up while the panel is open and down on the
/// tab.
fn paint_chevron(painter: &Painter, centre: egui::Pos2, up: bool) {
    let tip = if up { -3.5 } else { 3.5 };
    painter.add(Shape::line(
        vec![
            centre + egui::vec2(-7.0, -tip),
            centre + egui::vec2(0.0, tip),
            centre + egui::vec2(7.0, -tip),
        ],
        Stroke::new(2.0, colour(COLOURS.text)),
    ));
}

/// The words of one line, not wrapped.
fn line(painter: &Painter, words: &str, style: &TextStyle, muted: bool) -> Arc<Galley> {
    let ink = colour(if muted {
        COLOURS.muted_text
    } else {
        COLOURS.text
    });
    painter.layout_no_wrap(words.to_string(), font(style), ink)
}

/// Paints `galley` with its left edge at `left` and its middle at `y`.
fn paint_line(painter: &Painter, left: f32, y: f32, galley: Arc<Galley>) -> f32 {
    let at = egui::pos2(left, y - galley.size().y / 2.0);
    let right = left + galley.size().x;
    painter.galley(at, galley, colour(COLOURS.text));
    right
}

/// "Skip · +50".
fn skip_words() -> String {
    fill(&texts::OFFER_SKIP, &[(NUMBER, &SKIP_GOLD.to_string())])
}

/// A card's cost: a bare number, or "Free".
fn cost_words(build: &Build<'_>, offered: &OfferedCard) -> String {
    let cost = build
        .state()
        .player(build.slot())
        .map_or(0, |player| card_cost(player, offered));
    if cost == 0 {
        text(&card_texts::FREE).to_string()
    } else {
        thousands(cost.into())
    }
}

/// The name of a card: with the kind and the tech chosen for it once it is
/// taken, as "Line Drop: Strikers".
fn title(build: &Build<'_>, offered: &OfferedCard, taken: bool) -> String {
    let name = offered_name(offered);
    let plan = build.plan();
    let Some(kind) = UnitKind::from_number(plan.card_kind).filter(|_| taken) else {
        return name;
    };
    let chosen = [("CARD", name.as_str()), ("KIND", pack_name(kind))];
    match Tech::from_number(plan.card_tech) {
        Some(tech) => fill(
            &texts::OFFER_TAKEN_TECH,
            &[chosen[0], chosen[1], ("TECH", texts::tech_name(tech))],
        ),
        None => fill(&texts::OFFER_TAKEN_KIND, &chosen),
    }
}

/// The tab the panel folds to: "Reinforcements", then the card taken, or
/// "Skip · +50", or "Choose a card" (section 20.10).
fn tab(ui: &mut Ui, build: &Build<'_>, offer: &Offer, room: Rect) -> Option<Clicked> {
    let painter = ui.painter().clone();
    let (words, cost) = match marked(build) {
        Marked::Nothing => (text(&texts::OFFER_CHOOSE).to_string(), None),
        Marked::Skip => (skip_words(), None),
        Marked::Card(position) => offer.at(position).map_or_else(
            || (String::new(), None),
            |offered| {
                (
                    title(build, offered, true),
                    Some(cost_words(build, offered)),
                )
            },
        ),
    };
    let ticked = marked(build) != Marked::Nothing;
    let heading = line(
        &painter,
        text(&texts::OFFER_HEADING),
        &TextStyle::Small,
        true,
    );
    let name = line(&painter, &words, &TextStyle::Body, false);
    let cost = cost.map(|cost| line(&painter, &cost, &TextStyle::Body, true));
    let width = MARGIN
        + heading.size().x
        + MARGIN
        + if ticked { TICK + LINE_GAP } else { 0.0 }
        + name.size().x
        + cost.as_ref().map_or(0.0, |cost| MARGIN + cost.size().x)
        + 40.0;
    let size = egui::vec2(
        width.min(room.width().max(0.0)),
        CONTROL_HEIGHT_POINTS + 2.0,
    );
    let rect = Rect::from_min_size(room.min, size);
    ui.allocate_rect(rect, Sense::hover());
    let response = ui.interact(rect, toggle_id(), Sense::click());
    let label = fill(&texts::OFFER_TAB, &[("CHOICE", &words)]);
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, false, &label));
    let painter = ui.painter_at(rect);
    paint_box(&painter, rect);
    if response.hovered() {
        painter.rect_stroke(
            rect,
            PANEL_CORNER_RADIUS_POINTS,
            choice_outline(false, true),
            egui::StrokeKind::Inside,
        );
    }
    let y = rect.center().y;
    let mut x = paint_line(&painter, rect.left() + MARGIN, y, heading) + MARGIN;
    if ticked {
        let tick = Rect::from_center_size(egui::pos2(x + TICK / 2.0, y), Vec2::splat(TICK));
        paint_tick(&painter, tick, colour(COLOURS.success));
        x += TICK + LINE_GAP;
    }
    x = paint_line(&painter, x, y, name) + MARGIN;
    if let Some(cost) = cost {
        paint_line(&painter, x, y, cost);
    }
    paint_chevron(&painter, egui::pos2(rect.right() - 19.0, y), false);
    response.clicked().then_some(Clicked::Fold)
}

/// How a card is drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Look {
    /// It can be taken.
    Plain,
    /// It is the card taken.
    Taken,
    /// It was clicked and waits for its choice.
    Waiting,
    /// It cannot be taken now.
    Faded,
}

/// The words of a card, laid out for its width.
struct Face {
    kind: Option<UnitKind>,
    label: String,
    name: Arc<Galley>,
    cost: Arc<Galley>,
    category: Arc<Galley>,
    body: Arc<Galley>,
}

impl Face {
    fn new(
        painter: &Painter,
        build: &Build<'_>,
        offer: &Offer,
        offered: &OfferedCard,
        taken: bool,
        width: f32,
    ) -> Face {
        let row = card_row(offered.card);
        // The kind the card's name leaves unsaid stands after its category:
        // a variant's, and the one Wild Drop brings this player (R20.15).
        let unsaid = variant_kind(offered.card).or_else(|| {
            (offered.card == Card::WildDrop)
                .then(|| offer.wild_kind(build.slot()))
                .flatten()
        });
        let kind = offered.kind.or(unsaid);
        let category = match unsaid {
            Some(kind) => fill(
                &card_texts::CATEGORY_KIND,
                &[
                    ("CATEGORY", category_name(row.category)),
                    ("KIND", pack_name(kind)),
                ],
            ),
            None => category_name(row.category).to_string(),
        };
        let cost = line(
            painter,
            &cost_words(build, offered),
            &TextStyle::Body,
            false,
        );
        let shape = if kind.is_some() {
            SHAPE + LINE_GAP
        } else {
            0.0
        };
        let inner = (width - 2.0 * MARGIN).max(1.0);
        let label = title(build, offered, taken);
        let name = painter.layout(
            label.clone(),
            font(&TextStyle::Body),
            colour(COLOURS.text),
            (inner - shape - cost.size().x - ITEM_SPACING_POINTS).max(1.0),
        );
        Face {
            kind,
            label,
            name,
            cost,
            category: line(painter, &category, &TextStyle::Small, true),
            body: painter.layout(
                card_text(offered.card).to_string(),
                font(&TextStyle::Small),
                colour(COLOURS.text),
                inner,
            ),
        }
    }

    /// The height the card needs.
    fn height(&self) -> f32 {
        2.0 * MARGIN
            + self.name.size().y
            + LINE_GAP
            + self.category.size().y
            + ITEM_SPACING_POINTS
            + self.body.size().y
    }

    fn paint(self, painter: &Painter, rect: Rect, look: Look, looks: &Looks, ink: egui::Color32) {
        let inner = rect.shrink(MARGIN);
        let mut left = inner.left();
        if let Some(kind) = self.kind {
            let first_row = self.cost.size().y;
            let shape = Rect::from_min_size(
                egui::pos2(left, inner.top() + (first_row - SHAPE) / 2.0),
                Vec2::splat(SHAPE),
            );
            paint_kind_icon(painter, shape, &(looks.kind)(kind), ink);
            left += SHAPE + LINE_GAP;
        }
        let text_ink = colour(COLOURS.text);
        let cost_left = inner.right() - self.cost.size().x;
        painter.galley(egui::pos2(cost_left, inner.top()), self.cost, text_ink);
        let mut y = inner.top() + self.name.size().y + LINE_GAP;
        painter.galley(egui::pos2(left, inner.top()), self.name, text_ink);
        let category_right = inner.left() + self.category.size().x;
        let row_height = self.category.size().y;
        painter.galley(egui::pos2(inner.left(), y), self.category, text_ink);
        paint_state(
            painter,
            Rect::from_min_max(
                egui::pos2(category_right + ITEM_SPACING_POINTS, y),
                egui::pos2(inner.right(), y + row_height),
            ),
            look,
        );
        y += row_height + ITEM_SPACING_POINTS;
        painter.galley(egui::pos2(inner.left(), y), self.body, text_ink);
    }
}

/// At the right end of a card's second row, "Taken" with a tick, or "Choose
/// below" for a card that waits; left out where `room` is too narrow, as
/// the card's frame says the same.
fn paint_state(painter: &Painter, room: Rect, look: Look) {
    let (words, ink, tick) = match look {
        Look::Taken => (text(&texts::OFFER_TAKEN), COLOURS.success, true),
        Look::Waiting => (text(&texts::OFFER_CHOOSE_BELOW), COLOURS.muted_text, false),
        Look::Plain | Look::Faded => return,
    };
    let galley = painter.layout_no_wrap(words.to_string(), font(&TextStyle::Small), colour(ink));
    let mut left = room.right() - galley.size().x;
    if left < room.left() {
        if tick {
            let at = egui::pos2(room.right() - TICK / 2.0, room.center().y);
            paint_tick(
                painter,
                Rect::from_center_size(at, Vec2::splat(TICK)),
                colour(ink),
            );
        }
        return;
    }
    painter.galley(egui::pos2(left, room.top()), galley, colour(ink));
    if tick {
        left -= LINE_GAP + TICK / 2.0;
        let at = egui::pos2(left, room.center().y);
        paint_tick(
            painter,
            Rect::from_center_size(at, Vec2::splat(TICK)),
            colour(ink),
        );
    }
}

/// The words after the panel's heading: what to do, or what a waiting card
/// still needs.
fn note(build: &Build<'_>, offer: &Offer, wait: Option<Wait>) -> String {
    if !build.planning() {
        return text(&texts::LOCKED_IN).to_string();
    }
    let waiting = wait.and_then(|wait| offer.at(wait.position));
    let Some(offered) = waiting else {
        return text(&texts::OFFER_NOTE).to_string();
    };
    let asks = card_row(offered.card).asks;
    let needs = match (asks.pack, asks.tech) {
        (true, _) => &texts::OFFER_NEEDS_PACK,
        (false, true) => &texts::OFFER_NEEDS_KIND_AND_TECH,
        (false, false) => &texts::OFFER_NEEDS_KIND,
    };
    fill(needs, &[("CARD", &offered_name(offered))])
}

/// The open panel. Returns what was clicked in it.
fn panel(
    ui: &mut Ui,
    state: &mut State,
    build: &Build<'_>,
    offer: &Offer,
    room: Rect,
    looks: &Looks,
) -> Option<Clicked> {
    let mut clicked = None;
    let painter = ui.painter().clone();
    let wait = state.offer.wait;
    let chosen = marked(build);
    let inner_width = (room.width() - 2.0 * MARGIN).max(1.0);
    let skip_width = SKIP_WIDTH.min(inner_width / 5.0);
    let width_of = |columns: usize| (inner_width - skip_width) / columns.max(1) as f32 - GAP;
    let small = width_of(offer.cards.len()) < CARD_MIN_WIDTH;
    // In a small window a card that waits stands alone with its question.
    let alone = wait.filter(|_| small);
    let shown = |position: u8| alone.is_none_or(|wait| wait.position == position);
    let count = (1u8..)
        .zip(&offer.cards)
        .filter(|(at, _)| shown(*at))
        .count();
    let columns = if small { count.min(2) } else { count };
    let card_width = if alone.is_some() {
        inner_width
    } else {
        width_of(columns).max(1.0)
    };
    let rows = count.div_ceil(columns.max(1)).max(1);

    let faces: Vec<(u8, Face)> = (1u8..)
        .zip(&offer.cards)
        .filter(|(position, _)| shown(*position))
        .map(|(position, offered)| {
            let taken = chosen == Marked::Card(position);
            let face = Face::new(&painter, build, offer, offered, taken, card_width);
            (position, face)
        })
        .collect();
    let least = if small { 0.0 } else { CARD_HEIGHT };
    let heights = faces.iter().map(|(_, face)| face.height());
    let card_height = heights.fold(least, f32::max);
    let cards_height = (card_height + GAP) * rows as f32 - GAP;
    let ask = wait.map(|wait| Ask::new(&painter, build, offer, wait, inner_width));
    let ask_height = ask
        .as_ref()
        .map_or(0.0, |ask| ask.height + ITEM_SPACING_POINTS);
    // Where the field is too low for all of it the cards scroll under the
    // heading (section 10.13).
    let content = cards_height + ask_height;
    let seen = content.min((room.height() - HEADING_HEIGHT - MARGIN).max(1.0));
    let height = HEADING_HEIGHT + seen + MARGIN;
    let rect = Rect::from_min_size(room.min, egui::vec2(room.width(), height));
    ui.allocate_rect(rect, Sense::hover());
    paint_box(&painter, rect);

    // The heading row, with the fold button at its end.
    let left = rect.left() + MARGIN;
    let y = rect.top() + HEADING_HEIGHT / 2.0;
    let heading = line(
        &painter,
        text(&texts::OFFER_HEADING),
        &TextStyle::Heading,
        false,
    );
    let heading_right = paint_line(&painter, left, y, heading);
    let fold = Rect::from_center_size(
        egui::pos2(rect.right() - MARGIN - CONTROL_HEIGHT_POINTS / 2.0, y),
        Vec2::splat(CONTROL_HEIGHT_POINTS),
    );
    let note = line(&painter, &note(build, offer, wait), &TextStyle::Small, true);
    let before_fold = painter.with_clip_rect(
        Rect::from_min_max(rect.min, egui::pos2(fold.left(), rect.bottom()))
            .intersect(painter.clip_rect()),
    );
    paint_line(&before_fold, heading_right + MARGIN, y + 2.0, note);
    let fold = fold_button(ui, fold);
    state.offer.had_focus |= fold.has_focus();
    if fold.clicked() {
        clicked = Some(Clicked::Fold);
    }

    let below = Rect::from_min_size(
        egui::pos2(left, rect.top() + HEADING_HEIGHT),
        egui::vec2(inner_width, seen),
    );
    let mut below_ui = ui.new_child(UiBuilder::new().max_rect(below));
    let row = Row {
        faces,
        card: egui::vec2(card_width, card_height),
        columns,
        skip: alone
            .is_none()
            .then_some(egui::vec2(skip_width, cards_height)),
        ask,
    };
    let inside = ScrollArea::vertical()
        .id_salt("build_offer_cards")
        .auto_shrink([false, false])
        .max_height(seen)
        .show(&mut below_ui, |ui| {
            // Room for the outlines and the focus ring at the edges.
            ui.set_clip_rect(ui.clip_rect().expand(4.0));
            let size = egui::vec2(inner_width, content);
            let (whole, _) = ui.allocate_exact_size(size, Sense::hover());
            row.show(ui, state, build, offer, whole, looks)
        });
    inside.inner.or(clicked)
}

/// What stands under the panel's heading, laid out: the cards, Skip beside
/// them, and the line of a card that waits.
struct Row {
    /// Each card with its position in the offer.
    faces: Vec<(u8, Face)>,
    /// One card's size.
    card: Vec2,
    /// How many cards stand side by side.
    columns: usize,
    /// Skip's size; none where a waiting card stands alone.
    skip: Option<Vec2>,
    ask: Option<Ask>,
}

impl Row {
    /// Shows it in `whole` and returns what was clicked.
    fn show(
        self,
        ui: &mut Ui,
        state: &mut State,
        build: &Build<'_>,
        offer: &Offer,
        whole: Rect,
        looks: &Looks,
    ) -> Option<Clicked> {
        let mut clicked = None;
        let count = self.faces.len();
        let stops = count + usize::from(self.skip.is_some());
        let chosen = marked(build);
        let wait = state.offer.wait;
        let ink = team_colour(looks, build.view, build.slot());
        // The cards and Skip are one group.
        for (index, (position, face)) in self.faces.into_iter().enumerate() {
            let step = self.card + Vec2::splat(GAP);
            let column = (index % self.columns.max(1)) as f32;
            let line = (index / self.columns.max(1)) as f32;
            let at = Rect::from_min_size(
                whole.min + egui::vec2(step.x * column, step.y * line),
                self.card,
            );
            let look = if chosen == Marked::Card(position) {
                Look::Taken
            } else if wait.is_some_and(|wait| wait.position == position) {
                Look::Waiting
            } else if !build.planning() || check_card(build, offer, position).is_err() {
                Look::Faded
            } else {
                Look::Plain
            };
            let response = stop(
                ui,
                &mut state.offer.cards,
                (index, stops),
                at,
                card_id(position),
                (look != Look::Faded, look == Look::Taken, &face.label),
            );
            state.offer.had_focus |= response.has_focus();
            let card = faded_painter(ui, at, look == Look::Faded);
            let heavy = matches!(look, Look::Taken | Look::Waiting);
            let hovered = response.hovered() && look != Look::Faded;
            let frame = choice_outline(heavy, hovered);
            paint_control_box(&card, at, colour(COLOURS.raised), frame);
            face.paint(&card, at, look, looks, ink);
            if response.clicked() {
                clicked = Some(Clicked::Card(position));
            }
        }
        if let Some(size) = self.skip {
            let at = egui::pos2(whole.right() - size.x, whole.top());
            let skip = Rect::from_min_size(at, size);
            if skip_button(ui, state, build, skip, count, chosen == Marked::Skip) {
                clicked = Some(Clicked::Skip);
            }
        }
        if let Some(ask) = self.ask {
            let at = egui::pos2(whole.left(), whole.bottom() - ask.height);
            if std::mem::take(&mut state.offer.reveal) {
                let last = ask.rows.last().map_or(0.0, |row| row.top);
                let question = Rect::from_min_max(at + egui::vec2(0.0, last), whole.max);
                ui.scroll_to_rect(question, None);
            }
            clicked = ask.show(ui, state, at, looks, ink).or(clicked);
        }
        clicked
    }
}

/// One control of a group of the panel at `rect`: `(index, count)` is its
/// place in the group, `(enabled, chosen, label)` what it says of itself.
fn stop(
    ui: &mut Ui,
    group: &mut Group,
    (index, count): (usize, usize),
    rect: Rect,
    id: Id,
    (enabled, chosen, label): (bool, bool, &str),
) -> Response {
    let response = group.item(ui, index, count, GroupAxis::Horizontal, |ui, sense| {
        ui.interact(rect, id, sense)
    });
    response.widget_info(|| WidgetInfo::selected(Role::Button, enabled, chosen, label));
    response
}

/// The fold button at the heading's end.
fn fold_button(ui: &Ui, rect: Rect) -> Response {
    let response = ui.interact(rect, toggle_id(), Sense::click());
    let label = text(&texts::OFFER_HEADING);
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, true, label));
    if response.hovered() {
        let outline = choice_outline(false, true);
        paint_control_box(ui.painter(), rect, colour(COLOURS.panel), outline);
    }
    paint_chevron(ui.painter(), rect.center(), true);
    response
}

/// "Skip · +50", the last of the row; whether it was clicked. After Lock in
/// it is faded unless it is the choice.
fn skip_button(
    ui: &mut Ui,
    state: &mut State,
    build: &Build<'_>,
    rect: Rect,
    cards: usize,
    chosen: bool,
) -> bool {
    let faded = !build.planning() && !chosen;
    let words = skip_words();
    // The place after the most cards an offer holds.
    let id = card_id(5);
    let place = (cards, cards + 1);
    let response = stop(
        ui,
        &mut state.offer.cards,
        place,
        rect,
        id,
        (!faded, chosen, &words),
    );
    state.offer.had_focus |= response.has_focus();
    let painter = faded_painter(ui, rect, faded);
    let hovered = response.hovered() && !faded;
    let frame = choice_outline(chosen, hovered);
    paint_control_box(&painter, rect, colour(COLOURS.raised), frame);
    let galley = line(&painter, &words, &TextStyle::Body, false);
    let tick = if chosen { TICK + LINE_GAP } else { 0.0 };
    let left = rect.center().x - (galley.size().x + tick) / 2.0;
    if chosen {
        let at = egui::pos2(left + TICK / 2.0, rect.center().y);
        let square = Rect::from_center_size(at, Vec2::splat(TICK));
        paint_tick(&painter, square, colour(COLOURS.success));
    }
    paint_line(&painter, left + tick, rect.center().y, galley);
    response.clicked()
}

/// The line under the row in which a waiting card asks for its choice.
struct Ask {
    /// The rows of tiles, or the sentence that asks for a pack.
    rows: Vec<AskRow>,
    /// Their height, in points.
    height: f32,
}

/// One question: its words and the tiles that answer it, laid out from the
/// line's left edge and top.
struct AskRow {
    words: Arc<Galley>,
    top: f32,
    tiles: Vec<(Tile, Arc<Galley>, Rect)>,
    chosen: Option<Tile>,
}

/// A tile that answers a waiting card.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tile {
    Kind(UnitKind),
    /// A tech for the kind chosen.
    Tech(Tech, UnitKind),
}

impl Tile {
    fn name(self) -> &'static str {
        match self {
            Tile::Kind(kind) => kind_name(kind),
            Tile::Tech(tech, _) => texts::tech_name(tech),
        }
    }
}

impl Ask {
    fn new(painter: &Painter, build: &Build<'_>, offer: &Offer, wait: Wait, width: f32) -> Ask {
        let mut ask = Ask {
            rows: Vec::new(),
            height: 0.0,
        };
        let asks = asks(offer, wait.position);
        if asks.pack {
            ask.add(painter, width, text(&texts::OFFER_ASK_PACK), &[], None);
            return ask;
        }
        let (kinds, techs) = open_choices(build, offer, wait);
        let tier = offer
            .at(wait.position)
            .and_then(|offered| card_row(offered.card).needs_tier);
        let question = match tier {
            Some(tier) => fill(&texts::OFFER_ASK_TIER, &[(NUMBER, &tier.to_string())]),
            None => text(&texts::OFFER_ASK_KIND).to_string(),
        };
        let kinds: Vec<Tile> = kinds.into_iter().map(Tile::Kind).collect();
        let chosen = wait.kind.map(Tile::Kind);
        ask.add(painter, width, &question, &kinds, chosen);
        if let Some(kind) = wait.kind {
            let techs: Vec<Tile> = techs
                .into_iter()
                .map(|tech| Tile::Tech(tech, kind))
                .collect();
            ask.add(painter, width, text(&texts::OFFER_ASK_TECH), &techs, None);
        }
        ask
    }

    /// Adds a question under the ones there are; its tiles go on in a
    /// further row where `width` is used up.
    fn add(
        &mut self,
        painter: &Painter,
        width: f32,
        question: &str,
        tiles: &[Tile],
        chosen: Option<Tile>,
    ) {
        let words = line(painter, question, &TextStyle::Body, false);
        let start = words.size().x + 2.0 * ITEM_SPACING_POINTS;
        let top = if self.rows.is_empty() {
            0.0
        } else {
            self.height + ITEM_SPACING_POINTS
        };
        let mut at = egui::pos2(start, top);
        let mut laid = Vec::new();
        for &tile in tiles {
            let name = line(painter, tile.name(), &TextStyle::Body, false);
            let shape = match tile {
                Tile::Kind(_) => SHAPE + LINE_GAP,
                Tile::Tech(..) => 0.0,
            };
            let tile_width = 2.0 * MARGIN + shape + name.size().x;
            if at.x + tile_width > width && at.x > start {
                at = egui::pos2(start, at.y + CONTROL_HEIGHT_POINTS + ITEM_SPACING_POINTS);
            }
            let rect = Rect::from_min_size(at, egui::vec2(tile_width, CONTROL_HEIGHT_POINTS));
            at.x = rect.right() + ITEM_SPACING_POINTS;
            laid.push((tile, name, rect));
        }
        self.height = at.y + CONTROL_HEIGHT_POINTS;
        self.rows.push(AskRow {
            words,
            top,
            tiles: laid,
            chosen,
        });
    }

    /// Shows the questions with the line's upper left corner at `at`, and
    /// returns the tile clicked. A tech's tile says what the tech does
    /// beside the pointer, or beside the tile while it has the focus.
    fn show(
        self,
        ui: &mut Ui,
        state: &mut State,
        at: egui::Pos2,
        looks: &Looks,
        ink: egui::Color32,
    ) -> Option<Clicked> {
        let mut clicked = None;
        for row in self.rows {
            let middle = at.y + row.top + CONTROL_HEIGHT_POINTS / 2.0;
            paint_line(ui.painter(), at.x, middle, row.words);
            let count = row.tiles.len();
            for (index, (tile, name, rect)) in row.tiles.into_iter().enumerate() {
                let rect = rect.translate(at.to_vec2());
                let (group, id) = match tile {
                    Tile::Kind(kind) => {
                        let id = Id::unique("build_offer_kind").with(kind as u8);
                        (&mut state.offer.kinds, id)
                    }
                    Tile::Tech(tech, _) => {
                        let id = Id::unique("build_offer_tech").with(tech as u8);
                        (&mut state.offer.techs, id)
                    }
                };
                let chosen = row.chosen == Some(tile);
                let says = (true, chosen, tile.name());
                let response = stop(ui, group, (index, count), rect, id, says);
                state.offer.had_focus |= response.has_focus();
                let outline = choice_outline(chosen, response.hovered());
                paint_control_box(ui.painter(), rect, colour(COLOURS.raised), outline);
                let mut left = rect.left() + MARGIN;
                if let Tile::Kind(kind) = tile {
                    let middle = egui::pos2(left + SHAPE / 2.0, rect.center().y);
                    let shape = Rect::from_center_size(middle, Vec2::splat(SHAPE));
                    paint_kind_icon(ui.painter(), shape, &(looks.kind)(kind), ink);
                    left += SHAPE + LINE_GAP;
                }
                paint_line(ui.painter(), left, rect.center().y, name);
                let response = match tile {
                    Tile::Kind(_) => response,
                    Tile::Tech(tech, kind) => {
                        focus::tooltip(response, texts::tech_effect(tech, kind))
                    }
                };
                if response.clicked() {
                    clicked = Some(match tile {
                        Tile::Kind(kind) => Clicked::Kind(kind),
                        Tile::Tech(tech, _) => Clicked::Tech(tech),
                    });
                }
            }
        }
        clicked
    }
}

/// Paints what the field shows while a card waits for a pack: a dashed
/// outline around `packs`, those that can be chosen, a full one around
/// `on`, the pack under the pointer or stepped to, and the effect beside
/// `at`. The rectangles are the packs' boxes on the screen.
pub(super) fn paint_pack_choice(
    painter: &Painter,
    packs: &[(PackId, Rect)],
    on: Option<(PackId, egui::Pos2, String)>,
) {
    let accent = colour(COLOURS.accent);
    for &(id, rect) in packs {
        let rect = rect.expand(6.0);
        if on.as_ref().is_some_and(|(chosen, _, _)| *chosen == id) {
            painter.rect_filled(rect, 0, accent.gamma_multiply(0.25));
            let stroke = Stroke::new(3.0, accent);
            painter.rect_stroke(rect, 0, stroke, egui::StrokeKind::Outside);
        } else {
            let corners = [
                rect.left_top(),
                rect.right_top(),
                rect.right_bottom(),
                rect.left_bottom(),
                rect.left_top(),
            ];
            let stroke = Stroke::new(2.0, accent);
            painter.extend(Shape::dashed_line(&corners, stroke, 7.0, 4.0));
        }
    }
    let Some((_, at, words)) = on else {
        return;
    };
    let words = line(painter, &words, &TextStyle::Small, false);
    let size = words.size() + egui::vec2(2.0 * ITEM_SPACING_POINTS, ITEM_SPACING_POINTS);
    let whole = painter.clip_rect();
    // Beside the pointer, and inside the field.
    let min = egui::pos2(
        (at.x + 16.0).min(whole.right() - size.x),
        (at.y + 16.0).min(whole.bottom() - size.y),
    );
    let tip = Rect::from_min_size(min, size);
    paint_control_box(
        painter,
        tip,
        colour(COLOURS.panel),
        outline_stroke(CONTROL_OUTLINE),
    );
    let text_at = Align2::CENTER_CENTER.anchor_size(tip.center(), words.size());
    painter.galley(text_at.min, words, colour(COLOURS.text));
}
