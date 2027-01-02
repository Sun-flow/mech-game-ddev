//! The info box, shown while a pack is selected (SPECS.md section 10.5,
//! "The info box" and "The info box for other selections"; UI16, UN15). It
//! floats over the lower right corner of the arena view and never changes
//! the arena view (Q146). Until package 50 it was the selected-pack panel
//! (UI4).
//!
//! The box is as high as its contents, and it stands on the toolbar, so its
//! height is worked out from what it holds before anything is drawn: every
//! part has a fixed height.

use egui::{
    Align, Align2, FontId, Grid, Id, Layout, Order, Rect, Response, RichText, Role, Sense, Stroke,
    StrokeKind, TextStyle, TextWrapMode, Ui, UiBuilder, WidgetInfo,
};
use session::DraftEdit;
use session::EditRefusal;
use sim::data::{pack, rule_constants, techs_for, unit_stats};
use sim::rules::{level_threshold, tech_applies_for};
use sim::state::{player_stats, stats_at_level, unit_level};
use sim::{
    Fx, HeldCard, PackId, PlayerState, ProjectileKind, Slot, StatTotals, Tech, TechFault, UnitKind,
    UnitStats,
};

use super::icons::{self, ICON_POINTS, Stat};
use super::{Build, FieldPack, Origin, State, put, texts};
use crate::base::card_texts::variant_kind;
use crate::base::context::text;
use crate::base::controls::paint_tick;
use crate::base::focus::{self, GroupAxis};
use crate::base::pieces::{
    HELD_TILE_HEIGHT, Looks, NAME, NUMBER, attack_rate, faded_painter, fill, kind_icon, kind_name,
    match_entry, number, pack_name, raw_sum, small_muted, team_colour, text_width, thousands,
    variant_tile,
};
use crate::base::text::TextEntry;
use crate::base::theme::{
    COLOURS, CONTROL_OUTLINE, CORNER_RADIUS_POINTS, DIVIDER, ITEM_SPACING_POINTS,
    PANEL_CORNER_RADIUS_POINTS, SMALL_POINTS, colour, font, paint_control_box,
};

// ---------------------------------------------------------------------------
// Sizes, in points (section 10.5, "Place and size").
// ---------------------------------------------------------------------------

/// The box's width.
pub(super) const BOX_POINTS: f32 = 300.0;
/// Its distance from the arena view's right edge and from the toolbar.
pub(super) const BOX_GAP_POINTS: f32 = 10.0;
/// The side of a tech's tile.
pub(super) const TILE_POINTS: f32 = 34.0;
/// How many tiles a row holds before it wraps.
pub(super) const TILES_PER_ROW: usize = 7;
/// The stats stand in a grid of this many columns.
const STAT_COLUMNS: usize = 3;
/// Where each column of the stats starts, and where the last ends, as
/// shares of the box's inner width: the third, which holds DPS with its
/// letters and a level's gain, is the widest, and the second, which holds
/// the short attacks per second and armour, the narrowest.
const STAT_COLUMN_EDGES: [f32; STAT_COLUMNS + 1] = [0.0, 96.0 / 280.0, 172.0 / 280.0, 1.0];
/// Between the box's edge and its contents.
const MARGIN: f32 = 10.0;
/// The first line: shape, name, count and level.
const HEADER: f32 = 24.0;
/// The experience bar.
const BAR: f32 = 6.0;
/// The line under the bar: "XP a / b" and Level up. A control is at least
/// 24 points high (R11.8 d).
const XP_ROW: f32 = 24.0;
/// One row of the stats.
const STAT_ROW: f32 = 20.0;
/// One row of the table of damage and kills, or one line of several packs.
const TABLE_ROW: f32 = 18.0;
/// A thin line with its space above and below.
const DIVIDER_HEIGHT: f32 = 9.0;
/// A small space between two parts.
const GAP: f32 = 4.0;
/// The width of a tech's card.
const CARD_POINTS: f32 = 260.0;
/// The size of the cost and the level in a tile's corners.
const TILE_TEXT_POINTS: f32 = 10.0;

/// What the player asked of the box this frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Asked {
    /// The next level of a tech for a kind: its tile was clicked, or Enter
    /// pressed on it.
    Tech(UnitKind, Tech),
    /// A level for a pack: Level up.
    Level(PackId),
    /// The refund of a tech's last level bought this build phase for a kind:
    /// a right click on its tile, or `build.refund` with the tile focused
    /// (R8.25; A195).
    RefundTech(UnitKind, Tech),
    /// A pack's last level bought this build phase is taken back: a right
    /// click on Level up, or `build.refund` with it focused (R8.25; Q428).
    TakeBack(PackId),
    /// A pack bought this round goes back for what was paid (R20.24).
    Refund(PackId),
    /// A pack is sold (R20.24).
    Sell(PackId),
}

impl Asked {
    /// The edit that gives a tech or a level back: for
    /// [`Asked::RefundTech`] and [`Asked::TakeBack`]; the others have none.
    pub(super) fn given_back(self) -> Option<DraftEdit> {
        match self {
            Asked::RefundTech(kind, tech) => Some(DraftEdit::RefundTech { kind, tech }),
            Asked::TakeBack(pack) => Some(DraftEdit::TakeBackLevel { pack }),
            Asked::Tech(..) | Asked::Level(_) | Asked::Refund(_) | Asked::Sell(_) => None,
        }
    }
}

// ---------------------------------------------------------------------------
// What the box holds.
// ---------------------------------------------------------------------------

/// The techs the owner of `pack` has for its kind, in purchase order.
fn techs_of(build: &Build<'_>, pack: &FieldPack) -> Vec<Tech> {
    player_techs(build, pack.owner, pack.kind)
}

/// The techs the player in `owner` has for `kind`, in purchase order: what
/// the match state holds, and for the local player the techs of the draft
/// plan too (Q139). The shop's stat block counts them as the panel does.
pub(super) fn player_techs(build: &Build<'_>, owner: Slot, kind: UnitKind) -> Vec<Tech> {
    build
        .player(owner)
        .into_iter()
        .flat_map(|player| &player.techs)
        .filter(|owned| owned.kind == kind)
        .map(|owned| owned.tech)
        .collect()
}

/// The techs of `kind` for the player in `owner`: those section 12.3 lists
/// for it, then those a Cross-Training they hold allows it (R20.18).
pub(super) fn techs_open_to(build: &Build<'_>, owner: Slot, kind: UnitKind) -> Vec<Tech> {
    let mut techs = techs_for(kind).to_vec();
    if let Some(player) = build.player(owner) {
        let given =
            |tech: &Tech| !techs_for(kind).contains(tech) && tech_applies_for(player, kind, *tech);
        techs.extend(Tech::ALL.into_iter().filter(given));
    }
    techs
}

/// One tile of the box: a tech of the pack's kind.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Tile {
    tech: Tech,
    /// The level the pack's owner has it at; 0 when not owned.
    owned: u8,
    /// Whether a further level can be bought: by the local player, for an
    /// own pack, while the tech has a level left.
    more: bool,
    /// Whether a level of it was bought this build phase, for an own pack:
    /// the tile carries the dot, and that level can be sold (A195).
    bought: bool,
}

impl Tile {
    /// The level the tile's card names: the next level to buy, or the
    /// level reached once nothing more can be bought.
    fn card_level(&self) -> u8 {
        if self.more {
            self.owned.saturating_add(1)
        } else {
            self.owned.max(1)
        }
    }

    /// The card's heading, and the tile's name: the tech's name, and the
    /// level for a tech that has levels, as "High-Caliber II".
    fn title(&self) -> String {
        let name = texts::tech_name(self.tech);
        if self.tech.levels() <= 1 {
            return name.to_string();
        }
        fill(
            &texts::TECH_LEVEL,
            &[(NAME, name), ("LEVEL", texts::numeral(self.card_level()))],
        )
    }
}

/// One selected pack, as the box shows it.
struct OnePack<'a> {
    pack: &'a FieldPack,
    /// Whether it is the local player's.
    own: bool,
    /// Its level and experience, counting the levels this round's plan
    /// buys for an own pack (Q139).
    level: u32,
    xp: u64,
    /// What the next level needs (R17.10).
    threshold: u64,
    stats: Vec<StatLine>,
    tiles: Vec<Tile>,
    /// The variant its owner holds for its kind (section 20.10).
    variant: Option<HeldCard>,
    /// The stats of the Thralls the pack summons, for a Summoner's.
    thrall: Option<Vec<StatLine>>,
}

impl<'a> OnePack<'a> {
    fn new(build: &Build<'_>, pack: &'a FieldPack) -> OnePack<'a> {
        let own = pack.owner == build.slot();
        let (level, xp) = (pack.level, u64::from(pack.xp));
        let techs = techs_of(build, pack);
        let owned = |tech: Tech| {
            let count = techs.iter().filter(|&&has| has == tech).count();
            u8::try_from(count).unwrap_or(u8::MAX)
        };
        let tiles = techs_open_to(build, pack.owner, pack.kind)
            .into_iter()
            .map(|tech| Tile {
                tech,
                owned: owned(tech),
                more: own && owned(tech) < tech.levels(),
                bought: own && bought_this_phase(build, pack.kind, tech),
            })
            // Another player's pack shows only the techs they own.
            .filter(|tile| own || tile.owned > 0)
            .collect();
        OnePack {
            pack,
            own,
            level,
            xp,
            threshold: level_threshold(pack.kind, level),
            stats: build
                .player(pack.owner)
                .map(|player| player_box_stats(player, pack.kind, level))
                .unwrap_or_default(),
            thrall: build
                .player(pack.owner)
                .and_then(|player| thrall_box_stats(player, pack.kind, level)),
            tiles,
            variant: build.player(pack.owner).and_then(|player| {
                let mut cards = player.cards.iter();
                cards
                    .find(|held| variant_kind(held.card) == Some(pack.kind))
                    .copied()
            }),
        }
    }

    /// How many controls stand before the tiles in the box's group: for an
    /// own pack Level up, Refund where it was bought this round, and Sell.
    fn first_tile(&self) -> usize {
        if self.own {
            2 + usize::from(self.refundable())
        } else {
            0
        }
    }

    /// Whether the pack was bought this round.
    fn refundable(&self) -> bool {
        self.pack.origin == Origin::Bought
    }

    /// How many controls the box's group holds.
    fn stops(&self) -> usize {
        self.first_tile() + self.tiles.len() + usize::from(self.variant.is_some())
    }

    /// The space above the variant's tile: that between two tiles, or a line
    /// where there are none, as for another player without a tech.
    fn variant_gap(&self) -> f32 {
        if self.tiles.is_empty() {
            DIVIDER_HEIGHT
        } else {
            tile_gap()
        }
    }

    fn height(&self) -> f32 {
        let stat_rows = self.stats.len().div_ceil(STAT_COLUMNS);
        let mut height = 2.0 * MARGIN
            + HEADER
            + GAP
            + BAR
            + GAP
            + XP_ROW
            + GAP
            + STAT_ROW * (stat_rows + usize::from(self.thrall.is_some())) as f32
            + DIVIDER_HEIGHT
            + TABLE_ROW * 3.0;
        if self.own {
            height += XP_ROW + GAP;
        }
        if !self.tiles.is_empty() {
            let tile_rows = self.tiles.len().div_ceil(TILES_PER_ROW);
            height += DIVIDER_HEIGHT
                + TABLE_ROW
                + TILE_POINTS * tile_rows as f32
                + tile_gap() * (tile_rows - 1) as f32;
        }
        if self.variant.is_some() {
            height += self.variant_gap() + HELD_TILE_HEIGHT;
        }
        height
    }
}

/// Whether this build phase's plan holds a purchase of `tech` for `kind`:
/// a level of it that can be sold (R8.25; A195).
fn bought_this_phase(build: &Build<'_>, kind: UnitKind, tech: Tech) -> bool {
    build
        .plan()
        .techs
        .iter()
        .any(|planned| planned.kind == kind as u8 && planned.tech == tech as u8)
}

/// Whether this build phase's plan holds a level for the pack `pack`: one
/// that can be taken back (R8.25; Q428).
fn levelled_this_phase(build: &Build<'_>, pack: PackId) -> bool {
    build.plan().levels.iter().any(|named| named.0 == pack.0)
}

/// The space between two tiles: seven fill the box's width.
fn tile_gap() -> f32 {
    let inner = BOX_POINTS - 2.0 * MARGIN;
    (inner - TILE_POINTS * TILES_PER_ROW as f32) / (TILES_PER_ROW - 1) as f32
}

/// The selection, as the box shows it.
enum Content<'a> {
    One(Box<OnePack<'a>>),
    Several(Vec<&'a FieldPack>),
}

impl Content<'_> {
    fn height(&self) -> f32 {
        match self {
            Content::One(one) => one.height(),
            Content::Several(packs) => {
                2.0 * MARGIN + HEADER + TABLE_ROW + DIVIDER_HEIGHT + TABLE_ROW * packs.len() as f32
            }
        }
    }
}

fn content<'a>(state: &State, build: &'a Build<'_>) -> Option<Content<'a>> {
    let selected: Vec<&FieldPack> = state
        .selection
        .iter()
        .filter_map(|&id| build.pack(id))
        .collect();
    match selected.as_slice() {
        [] => None,
        [one] => Some(Content::One(Box::new(OnePack::new(build, one)))),
        _ => Some(Content::Several(selected)),
    }
}

/// Where the box stands for the selection: in the lower right corner of
/// the arena view `field`, 10 points from its right edge and from the
/// toolbar under it, 300 points wide and as high as its contents; never
/// higher or wider than the view. `None` with nothing selected.
pub(super) fn place(state: &State, build: &Build<'_>, field: Rect) -> Option<Rect> {
    let height = content(state, build)?.height();
    let max = egui::pos2(
        field.right() - BOX_GAP_POINTS,
        field.bottom() - BOX_GAP_POINTS,
    );
    let min = egui::pos2(
        (max.x - BOX_POINTS).max(field.left()),
        (max.y - height).max(field.top()),
    );
    Some(Rect::from_min_max(min, max))
}

// ---------------------------------------------------------------------------
// Drawing it.
// ---------------------------------------------------------------------------

/// Shows the box in `rect`, from [`place`], for the selection. Returns what
/// the player asked of it, if anything, whether it can be bought or not:
/// the screen buys it or says why.
pub(super) fn show(
    ui: &mut Ui,
    rect: Rect,
    state: &mut State,
    build: &Build<'_>,
    looks: &Looks,
) -> Option<Asked> {
    let content = content(state, build)?;
    // The box starts at Level up for each new selection (section 10.5,
    // "Focus and the field").
    if state.box_of != state.selection {
        state.box_of.clone_from(&state.selection);
        state.info_box = focus::Group::default();
        state.gains_hidden = false;
    }
    // The pointer over the box is the box's, not the field's under it: a
    // backdrop under the box's own controls takes its clicks and drags
    // (Q146). It is no Tab stop.
    ui.interact(
        rect,
        ui.scope_id().with("info_box_backdrop"),
        Sense::CLICK | Sense::DRAG,
    );
    let painter = ui.painter_at(rect.expand(1.0));
    painter.rect_filled(rect, PANEL_CORNER_RADIUS_POINTS, colour(COLOURS.panel));
    painter.rect_stroke(
        rect,
        PANEL_CORNER_RADIUS_POINTS,
        Stroke::new(1.0, colour(CONTROL_OUTLINE)),
        StrokeKind::Inside,
    );
    let inner = rect.shrink(MARGIN);
    let mut inner_ui = ui.new_child(
        UiBuilder::new()
            .id_salt("info_box")
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
    );
    inner_ui.set_clip_rect(rect.intersect(ui.clip_rect()));
    match content {
        Content::One(one) => one_pack(&mut inner_ui, inner, state, build, looks, &one),
        Content::Several(packs) => {
            several_packs(&mut inner_ui, inner, &packs);
            None
        }
    }
}

/// A part of the box: a child of `ui` in `rect`, laid out by `layout`,
/// whose texts are never wrapped.
fn part(ui: &mut Ui, salt: impl egui::AsIdSalt, rect: Rect, layout: Layout) -> Ui {
    let mut child = ui.new_child(UiBuilder::new().id_salt(salt).max_rect(rect).layout(layout));
    child.style_mut().wrap_mode = Some(TextWrapMode::Extend);
    child.spacing_mut().item_spacing = egui::vec2(GAP, 0.0);
    child
}

/// A row of the box `height` high whose top is at `*y`, which moves on.
fn row(inner: Rect, y: &mut f32, height: f32) -> Rect {
    let rect = Rect::from_min_size(
        egui::pos2(inner.left(), *y),
        egui::vec2(inner.width(), height),
    );
    *y += height;
    rect
}

/// The thin line between two parts of the box.
fn line(ui: &Ui, inner: Rect, y: &mut f32) {
    let rect = row(inner, y, DIVIDER_HEIGHT);
    let at = Rect::from_center_size(rect.center(), egui::vec2(rect.width(), 1.0));
    ui.painter().rect_filled(at, 0, colour(DIVIDER));
}

/// One selected pack (section 10.5, "Contents, top to bottom").
fn one_pack(
    ui: &mut Ui,
    inner: Rect,
    state: &mut State,
    build: &Build<'_>,
    looks: &Looks,
    one: &OnePack<'_>,
) -> Option<Asked> {
    let selected = one.pack;
    let kind = selected.kind;
    let mut asked = None;
    let mut y = inner.top();

    // 1. Shape, name, count; the level at the right. The round the pack
    // was bought is not written (A196).
    let header = row(inner, &mut y, HEADER);
    {
        let mut ui = part(ui, "header", header, Layout::left_to_right(Align::Center));
        kind_icon(
            &mut ui,
            looks,
            kind,
            team_colour(looks, build.view, selected.owner),
        );
        ui.label(RichText::new(kind_name(kind)).strong());
        let count = pack(kind).size.to_string();
        ui.label(put(text(&texts::COUNT), &[(NUMBER, &count)]));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            // Right to left: the diamonds stand after "Lv N" (A171).
            paint_diamonds(ui, level_diamonds(one.level));
            let level = thousands(one.level.into());
            ui.label(RichText::new(fill(&texts::LEVEL, &[(NUMBER, &level)])).strong());
        });
    }
    y += GAP;

    // 2. The experience bar, "XP a / b" and Level up.
    let bar = row(inner, &mut y, BAR);
    let can_level = one.xp >= one.threshold;
    let share = if can_level || one.threshold == 0 {
        1.0
    } else {
        one.xp as f32 / one.threshold as f32
    };
    ui.painter()
        .rect_filled(bar, BAR / 2.0, colour(COLOURS.raised));
    let filled = Rect::from_min_size(bar.min, egui::vec2(bar.width() * share, bar.height()));
    ui.painter()
        .rect_filled(filled, BAR / 2.0, colour(COLOURS.success));
    y += GAP;
    let xp_row = row(inner, &mut y, XP_ROW);
    {
        let mut ui = part(ui, "xp", xp_row, Layout::left_to_right(Align::Center));
        let xp = thousands(i64::try_from(one.xp).unwrap_or(i64::MAX));
        let threshold = thousands(i64::try_from(one.threshold).unwrap_or(i64::MAX));
        ui.label(small_muted(fill(
            &texts::XP,
            &[("A", &xp), ("B", &threshold)],
        )));
    }
    let stops = one.stops();
    // The gains of a level show while the pointer or the keyboard focus is
    // on Level up; once a level is bought, not again until it has left and
    // come back (A171).
    let mut gains = false;
    if one.own {
        let button = level_up(ui, xp_row, state, build, one, stops);
        if button.pressed {
            asked = Some(Asked::Level(selected.id));
            state.gains_hidden |= button.buys;
        }
        if button.taken_back {
            asked = Some(Asked::TakeBack(selected.id));
        }
        if !button.pointed {
            state.gains_hidden = false;
        }
        gains = button.pointed && !state.gains_hidden;
        y += GAP;
        let buttons = row(inner, &mut y, XP_ROW);
        asked = refund_and_sell(ui, buttons, state, build, one).or(asked);
    }
    y += GAP;

    // 3. The stats, each an icon and the value. The cell the pointer is on
    // shows its stat's card (R18.9).
    let mut meant: Option<Stat> = None;
    for (index, stat) in one.stats.iter().enumerate() {
        let cell = stat_cell(inner, y, index);
        let mut ui = part(
            ui,
            ("stat", index),
            cell,
            Layout::left_to_right(Align::Center),
        );
        if ui.rect_contains_pointer(cell) {
            meant = Some(stat.stat);
        }
        stat_words(&mut ui, stat, gains);
    }
    y += STAT_ROW * one.stats.len().div_ceil(STAT_COLUMNS) as f32;
    if let Some(stat) = meant {
        // To the left of the box, its foot level with the foot of the
        // stats, clear of a tile's card at the box's foot (P58.1).
        let at = egui::pos2(inner.left() - MARGIN - ITEM_SPACING_POINTS, y);
        stat_card(ui.ctx(), Align2::RIGHT_BOTTOM, at, stat);
        // Section 10.17: a card of the info box ends the tutorial's step
        // 4; the Units guide's and the shop's cards do not.
        crate::base::pieces::coach::note_stat_card(ui.ctx());
    }
    if let Some(thrall) = &one.thrall {
        let at = row(inner, &mut y, STAT_ROW);
        let team = team_colour(looks, build.view, selected.owner);
        let swift = build.player(selected.owner).map_or(0, |player| {
            player.tech_level_of(UnitKind::Summoner, Tech::SwiftSummoning)
        });
        summons_line(ui, at, looks, team, swift);
        if ui.rect_contains_pointer(at) {
            // The Thralls' stats, where a stat's card stands (P78.1).
            let foot = egui::pos2(inner.left() - MARGIN - ITEM_SPACING_POINTS, y);
            thrall_card(ui.ctx(), foot, one.level, thrall);
        }
    }
    line(ui, inner, &mut y);

    // 4. Damage and kills, last round and whole match.
    let table = Rect::from_min_size(
        egui::pos2(inner.left(), y),
        egui::vec2(inner.width(), TABLE_ROW * 3.0),
    );
    statistics(ui, table, build, selected.id);
    y += TABLE_ROW * 3.0;

    // 5. The techs, as tiles.
    if one.tiles.is_empty() {
        if one.variant.is_some() {
            line(ui, inner, &mut y);
        }
        variant(ui, inner, y, state, build, looks, one);
        return asked;
    }
    line(ui, inner, &mut y);
    let heading = row(inner, &mut y, TABLE_ROW);
    part(ui, "techs", heading, Layout::left_to_right(Align::Center))
        .label(small_muted(text(&texts::TECHS)));
    let cost = build.tech_price(kind);
    let mut carded: Option<(Tile, bool)> = None;
    let mut focused: Option<(Tile, bool)> = None;
    // Locked in, a tile that could buy a level is faded and buys nothing
    // (section 10.5, "Locked in"; A192); every tile keeps its stop and its
    // card.
    let mut tiles_ui = ui.new_child(tiles_builder(inner));
    // Section 10.17: the tutorial's tenth step points at the tiles.
    let tile_step = TILE_POINTS + tile_gap();
    let across = one.tiles.len().min(TILES_PER_ROW) as f32;
    let down = one.tiles.len().div_ceil(TILES_PER_ROW) as f32;
    crate::base::pieces::coach::mark(
        &tiles_ui,
        crate::base::pieces::coach::Target::Tiles,
        Rect::from_min_size(
            egui::pos2(inner.left(), y),
            egui::vec2(
                tile_step * across - tile_gap(),
                tile_step * down - tile_gap(),
            ),
        ),
    );
    for (index, &tile) in one.tiles.iter().enumerate() {
        let at = Rect::from_min_size(
            egui::pos2(
                inner.left() + (TILE_POINTS + tile_gap()) * (index % TILES_PER_ROW) as f32,
                y + (TILE_POINTS + tile_gap()) * (index / TILES_PER_ROW) as f32,
            ),
            egui::Vec2::splat(TILE_POINTS),
        );
        let check = build.check(&DraftEdit::BuyTech {
            kind,
            tech: tile.tech,
        });
        // A tile the player cannot afford is faded (Q129), and after Lock
        // in every tile that could buy a level; one with nothing left to
        // buy, and another player's, is drawn whole.
        let faded = tile.more
            && (!build.planning()
                || check.is_err()
                    && !matches!(check, Err(EditRefusal::Tech(TechFault::AlreadyOwned))));
        let buyable = tile.more && build.planning() && check.is_ok();
        let shown = |ui: &mut Ui, sense: Sense| {
            let response = ui.allocate_rect(at, sense);
            let title = tile.title();
            response.widget_info(|| WidgetInfo::labeled(Role::Button, buyable, &title));
            paint_tile(ui, at, tile, cost, faded);
            response
        };
        let item = one.first_tile() + index;
        let response =
            state
                .info_box
                .item(&mut tiles_ui, item, stops, GroupAxis::Horizontal, shown);
        if response.clicked() && tile.more {
            asked = Some(Asked::Tech(kind, tile.tech));
        }
        // A right click sells the level bought this build phase, from a
        // faded tile too; `build.refund` does while the tile has the focus
        // (A195). Another player's tile offers neither.
        let sale = Asked::RefundTech(kind, tile.tech);
        if build.planning() && tile.bought && response.secondary_clicked() {
            asked = Some(sale);
        }
        // The key is the tile's only while the focus ring shows on it: a
        // click that buys from a tile leaves the key with the selected
        // packs (P56.4).
        if build.planning() && one.own && response.has_focus() && focus::ring_shown(ui.ctx()) {
            state.refund_focus = Some((response.id, sale));
        }
        if response.contains_pointer() {
            carded = Some((tile, faded));
        } else if response.has_focus() {
            focused = Some((tile, faded));
        }
    }
    // Hovering or focusing a tile opens its card to the left of the box.
    if let Some((tile, _)) = carded.or(focused) {
        let box_rect = inner.expand(MARGIN);
        // While planning, the card of a tile with a level bought this
        // build phase ends with what its sale gives back (A195).
        let sale = if build.planning() && tile.bought {
            build.gold_back(&DraftEdit::RefundTech {
                kind,
                tech: tile.tech,
            })
        } else {
            None
        };
        tech_card(ui.ctx(), box_rect, (kind, tile), cost, sale);
    }
    variant(ui, inner, y + tile_step * down, state, build, looks, one);
    asked
}

/// One stat in its cell: its icon, its value and, beside it, the base value
/// of a changed stat or, with `gains`, what a level would add.
fn stat_words(ui: &mut Ui, stat: &StatLine, gains: bool) {
    stat_icon(ui, stat.stat, stat.name);
    ui.label(&stat.value);
    // A level's gain stands where the base value stands.
    match (&stat.gain, &stat.base) {
        (Some(gain), _) if gains => {
            let words = RichText::new(gain)
                .text_style(TextStyle::Small)
                .color(colour(COLOURS.success));
            ui.label(words);
        }
        (_, Some(base)) if !gains => {
            ui.label(small_muted(base));
        }
        _ => {}
    }
}

/// The line "Summons 4 Thralls every 10 s" in `at`, after the Thrall's shape
/// in `team`, the owner's colour, with the time of an owner who has `swift`
/// levels of Swift Summoning (section 10.5, "Summoning"; A281).
fn summons_line(ui: &mut Ui, at: Rect, looks: &Looks, team: egui::Color32, swift: usize) {
    let mut ui = part(ui, "summons", at, Layout::left_to_right(Align::Center));
    kind_icon(&mut ui, looks, UnitKind::Thrall, team);
    ui.label(summons_words(swift));
}

/// "Summons 4 Thralls every 10 s": the group and the time of R21.14, the
/// time in seconds, for a player with `swift` levels of Swift Summoning
/// (A281): 0 where no player's techs count.
pub(crate) fn summons_words(swift: usize) -> String {
    let constants = rule_constants();
    let level = u8::try_from(swift).unwrap_or(u8::MAX);
    let seconds = u32::from(constants.summoning_ticks(level)) / constants.ticks_per_second.max(1);
    let group = constants.summon_group.to_string();
    fill(
        &texts::SUMMONS,
        &[("COUNT", &group), (NUMBER, &seconds.to_string())],
    )
}

/// The card of the line "Summons 4 Thralls every 10 s": the stats `lines` of
/// the Thralls a pack of level `level` summons, in the box's grid, framed
/// and placed as a stat's card, its lower right corner at `foot`
/// (section 10.5, "Summoning"; P78.1).
fn thrall_card(ctx: &egui::Context, foot: egui::Pos2, level: u32, lines: &[StatLine]) {
    egui::Area::new(stat_card_id())
        .order(Order::Tooltip)
        .pivot(Align2::RIGHT_BOTTOM)
        .fixed_pos(foot)
        .constrain_to(ctx.content_rect())
        .interactable(false)
        .show(ctx, |ui| {
            card_frame().show(ui, |ui| {
                let width = BOX_POINTS - 2.0 * MARGIN;
                let rows = lines.len().div_ceil(STAT_COLUMNS) as f32;
                let size = egui::vec2(width, HEADER + STAT_ROW * rows);
                let (inner, _) = ui.allocate_exact_size(size, Sense::hover());
                let mut y = inner.top();
                let header = row(inner, &mut y, HEADER);
                let mut head = part(ui, "thrall", header, Layout::left_to_right(Align::Center));
                head.label(RichText::new(kind_name(UnitKind::Thrall)).strong());
                let level = thousands(level.into());
                head.label(fill(&texts::LEVEL, &[(NUMBER, &level)]));
                for (index, stat) in lines.iter().enumerate() {
                    let cell = stat_cell(inner, y, index);
                    let layout = Layout::left_to_right(Align::Center);
                    stat_words(&mut part(ui, ("thrall", index), cell, layout), stat, false);
                }
            });
        });
}

/// The frame of a card the box opens at its left.
fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(colour(COLOURS.panel))
        .stroke(Stroke::new(1.0, colour(CONTROL_OUTLINE)))
        .inner_margin(ITEM_SPACING_POINTS)
        .corner_radius(CORNER_RADIUS_POINTS)
}

/// The cell of stat number `index` in the grid of three columns whose top is
/// at `top`, as wide as `inner`.
fn stat_cell(inner: Rect, top: f32, index: usize) -> Rect {
    let column = index % STAT_COLUMNS;
    let (from, to) = (STAT_COLUMN_EDGES[column], STAT_COLUMN_EDGES[column + 1]);
    Rect::from_min_size(
        egui::pos2(
            inner.left() + inner.width() * from,
            top + STAT_ROW * (index / STAT_COLUMNS) as f32,
        ),
        egui::vec2(inner.width() * (to - from), STAT_ROW),
    )
}

/// The tile of the variant the pack's owner holds for its kind, under the
/// techs with its top at `y`: the last item of the box's group (section
/// 20.10, "Held cards"; P71.14).
fn variant(
    ui: &mut Ui,
    inner: Rect,
    y: f32,
    state: &mut State,
    build: &Build<'_>,
    looks: &Looks,
    one: &OnePack<'_>,
) {
    let Some(held) = &one.variant else {
        return;
    };
    let size = egui::vec2(inner.width(), HELD_TILE_HEIGHT);
    let at = Rect::from_min_size(egui::pos2(inner.left(), y), size);
    let entry = match_entry(build.view, one.pack.owner);
    let shown = |ui: &mut Ui, sense: Sense| variant_tile(ui, sense, at, looks, entry, held);
    let mut controls = ui.new_child(tiles_builder(at).id_salt("variant"));
    let stops = one.stops();
    state.info_box.item(
        &mut controls,
        stops - 1,
        stops,
        GroupAxis::Horizontal,
        shown,
    );
}

/// The builder of the Ui the tiles and Level up stand in. It is never
/// disabled: once the plan is locked in they are faded, keep their stops
/// and still take a click, which says "Locked in" (A192).
fn tiles_builder(inner: Rect) -> UiBuilder {
    UiBuilder::new().id_salt("controls").max_rect(inner)
}

/// Level up, at the right of the line under the bar: "Level up · COST". It
/// is faded while the pack cannot level or the player lacks the gold, and
/// once the plan is locked in, and still takes a click, so the screen can
/// say why (Q129, A192). For a pack levelled this build phase it has,
/// while planning, a tooltip line that offers the level back, and a right
/// click takes it back, faded or not (R8.25; Q428).
fn level_up(
    ui: &mut Ui,
    xp_row: Rect,
    state: &mut State,
    build: &Build<'_>,
    one: &OnePack<'_>,
    stops: usize,
) -> LevelUp {
    let cost = thousands(build.level_price(one.pack.kind).into());
    let words = fill(&texts::LEVEL_UP, &[(NUMBER, &cost)]);
    let small = font(&TextStyle::Small);
    let width = text_width(ui, &words, small) + 2.0 * ITEM_SPACING_POINTS;
    let at = Rect::from_min_max(egui::pos2(xp_row.right() - width, xp_row.top()), xp_row.max);
    let can = build
        .check(&DraftEdit::BuyLevel { pack: one.pack.id })
        .is_ok();
    let buys = can && build.planning();
    let shown = |ui: &mut Ui, sense: Sense| box_button(ui, sense, at, &words, buys);
    let mut controls = ui.new_child(tiles_builder(xp_row).id_salt("level_up"));
    let response = state
        .info_box
        .item(&mut controls, 0, stops, GroupAxis::Horizontal, shown);
    let focused = response.has_focus() && focus::ring_shown(ui.ctx());
    let take_back = DraftEdit::TakeBackLevel { pack: one.pack.id };
    let given_back = if build.planning() && levelled_this_phase(build, one.pack.id) {
        build.gold_back(&take_back)
    } else {
        None
    };
    if build.planning() && focused {
        state.refund_focus = Some((response.id, Asked::TakeBack(one.pack.id)));
    }
    let taken_back = given_back.is_some() && response.secondary_clicked();
    let pointed = response.contains_pointer() || focused;
    let pressed = response.clicked();
    if let Some(gold) = given_back {
        let gold = thousands(gold.into());
        let line = fill(&texts::TAKE_BACK_LEVEL, &[(NUMBER, &gold)]);
        // The line shows to the pointer, and to the keyboard focus as a
        // tooltip does (R11.7), above the button: under it stand the stats
        // with the gains of a level, which the same hover shows (A171).
        let mut tooltip = egui::Tooltip::for_widget(&response);
        let open = focused || egui::Tooltip::should_show_tooltip(&response, true);
        tooltip.popup = tooltip.popup.open(open).align(egui::RectAlign::TOP_END);
        tooltip.show(|ui| {
            ui.label(&line);
        });
    }
    LevelUp {
        pressed,
        buys,
        pointed,
        taken_back,
    }
}

/// One of the box's buttons with words, in `at`: Level up, Refund or Sell.
/// While a press would do nothing (`usable` is false) it is faded, keeps its
/// stop and still takes the press, so the screen can say why (Q129, A192).
fn box_button(ui: &mut Ui, sense: Sense, at: Rect, words: &str, usable: bool) -> Response {
    let response = ui.allocate_rect(at, sense);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, usable, words));
    let painter = faded_painter(ui, at.expand(1.0), !usable);
    let fill_colour = if response.hovered() || response.has_focus() {
        ui.visuals().widgets.hovered.weak_bg_fill
    } else {
        colour(COLOURS.raised)
    };
    paint_control_box(
        &painter,
        at,
        fill_colour,
        Stroke::new(1.0, colour(CONTROL_OUTLINE)),
    );
    painter.text(
        at.center(),
        Align2::CENTER_CENTER,
        words,
        font(&TextStyle::Small),
        colour(COLOURS.text),
    );
    response
}

/// The buttons under Level up for an own pack (section 20.10, "Refund and
/// Sell"): "Refund · N" for a pack bought this round and "Sell · N" for any,
/// side by side or the one alone across the box, each with the pack's
/// `paid` (R20.9). A press that cannot be done says why: with no sell left,
/// and once the plan is locked in.
fn refund_and_sell(
    ui: &mut Ui,
    at: Rect,
    state: &mut State,
    build: &Build<'_>,
    one: &OnePack<'_>,
) -> Option<Asked> {
    let id = one.pack.id;
    let paid = thousands(one.pack.paid.into());
    let refund = (&texts::REFUND_FOR, Asked::Refund(id), build.planning());
    let sells = build.planning() && build.phase.sells_left > 0;
    let sell = (&texts::SELL_FOR, Asked::Sell(id), sells);
    let buttons = if one.refundable() {
        vec![refund, sell]
    } else {
        vec![sell]
    };
    let count = buttons.len() as f32;
    let width = (at.width() - GAP * (count - 1.0)) / count;
    let mut controls = ui.new_child(tiles_builder(at).id_salt("refund_and_sell"));
    let mut asked = None;
    for (index, (name, ask, usable)) in buttons.into_iter().enumerate() {
        let left = at.left() + (width + GAP) * index as f32;
        let place = Rect::from_min_size(egui::pos2(left, at.top()), egui::vec2(width, at.height()));
        let words = fill(name, &[(NUMBER, &paid)]);
        let shown = |ui: &mut Ui, sense: Sense| box_button(ui, sense, place, &words, usable);
        let response = state.info_box.item(
            &mut controls,
            1 + index,
            one.stops(),
            GroupAxis::Horizontal,
            shown,
        );
        if response.clicked() {
            asked = Some(ask);
        }
    }
    asked
}

/// What Level up reports for one frame.
struct LevelUp {
    /// It was clicked, or Enter pressed on it.
    pressed: bool,
    /// A press buys the level: the pack can level, the player has the
    /// gold and the plan is not locked in.
    buys: bool,
    /// The pointer is on it or it has the keyboard focus, while planning
    /// and after Lock in (A192).
    pointed: bool,
    /// It was right clicked while the pack has a level bought this build
    /// phase to take back.
    taken_back: bool,
}

/// The radius of the dot of a tile with a level bought this build phase,
/// and its centre's distance from the tile's upper and right edges.
const DOT_RADIUS: f32 = 2.5;
const DOT_INSET: f32 = 6.0;

/// The most levels the box draws as diamonds (section 10.5, "Contents" 1).
pub(super) const MOST_DIAMONDS: u32 = 5;
/// The side of the square a diamond stands in, in points.
const DIAMOND_POINTS: f32 = 8.0;

/// How many diamonds stand beside "Lv N" for a pack of `level`: one for
/// each level up to five, and none from level 6, where the row could no
/// longer be counted at a glance (A171).
pub(super) fn level_diamonds(level: u32) -> usize {
    if (1..=MOST_DIAMONDS).contains(&level) {
        level as usize
    } else {
        0
    }
}

/// Paints `count` filled diamonds in a row, in the text colour. They
/// repeat the number of "Lv N" and carry no label.
fn paint_diamonds(ui: &mut Ui, count: usize) {
    if count == 0 {
        return;
    }
    let size = egui::vec2(
        icons::diamond_row_width(count, DIAMOND_POINTS),
        DIAMOND_POINTS,
    );
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    icons::paint_diamond_row(
        ui.painter(),
        rect.left_center(),
        count,
        DIAMOND_POINTS,
        colour(COLOURS.text),
    );
}

/// A stat's icon, with the stat's name as its label (R11.8). It has no
/// tooltip: its cell shows the stat's card (R18.9).
fn stat_icon(ui: &mut Ui, stat: Stat, name: &'static str) {
    if stat == Stat::Dps {
        // The letters "DPS" stand where an icon would, with the words
        // "Damage per second" as their label (A171).
        let long = text(&texts::DPS_LONG);
        let galley = ui.painter().layout_no_wrap(
            name.to_string(),
            FontId::proportional(TILE_TEXT_POINTS),
            colour(COLOURS.muted_text),
        );
        let (rect, response) = ui.allocate_exact_size(galley.size(), Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Image, true, long));
        if ui.is_rect_visible(rect) {
            ui.painter()
                .galley(rect.min, galley, colour(COLOURS.muted_text));
        }
        return;
    }
    let (rect, response) = ui.allocate_exact_size(egui::Vec2::splat(ICON_POINTS), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, name));
    if ui.is_rect_visible(rect) {
        icons::paint(ui.painter(), rect, stat, colour(COLOURS.text));
    }
}

/// The stats in the order of the table "What a stat means" (section 10.5),
/// which is the order of the Units guide's group.
const MEANT: [Stat; 12] = [
    Stat::Hp,
    Stat::Damage,
    Stat::Attacks,
    Stat::Dps,
    Stat::Armour,
    Stat::MoveSpeed,
    Stat::Range,
    Stat::MinRange,
    Stat::ProjectileSpeed,
    Stat::Splash,
    Stat::BarrierRadius,
    Stat::BarrierHp,
];

/// What a stat means (R18.9, A197): the name the table gives it, which is
/// the heading of its card, and its text. The name is the stat's own but
/// for attacks per second, written in full here and "Attacks/s" beside its
/// value.
fn meaning(stat: Stat) -> (&'static str, &'static str) {
    let (name, means) = match stat {
        Stat::Hp => (&texts::HP, &texts::HP_MEANS),
        Stat::Damage => (&texts::DAMAGE, &texts::DAMAGE_MEANS),
        Stat::Range => (&texts::RANGE, &texts::RANGE_MEANS),
        Stat::Attacks => (&texts::ATTACKS_LONG, &texts::ATTACKS_MEANS),
        Stat::MoveSpeed => (&texts::MOVE_SPEED, &texts::MOVE_SPEED_MEANS),
        Stat::Armour => (&texts::ARMOUR, &texts::ARMOUR_MEANS),
        Stat::Dps => (&texts::DPS, &texts::DPS_MEANS),
        Stat::ProjectileSpeed => (&texts::PROJECTILE_SPEED, &texts::PROJECTILE_SPEED_MEANS),
        Stat::MinRange => (&texts::MIN_RANGE, &texts::MIN_RANGE_MEANS),
        Stat::Splash => (&texts::SPLASH, &texts::SPLASH_MEANS),
        Stat::BarrierRadius => (&texts::BARRIER_RADIUS, &texts::BARRIER_RADIUS_MEANS),
        Stat::BarrierHp => (&texts::BARRIER_HP, &texts::BARRIER_HP_MEANS),
    };
    (text(name), text(means))
}

/// All twelve stats with what they mean, each its name and its text, in
/// the table's order: the Units guide's group "What the stats mean"
/// (section 10.15).
pub(crate) fn stat_meanings() -> [(&'static str, &'static str); 12] {
    MEANT.map(meaning)
}

/// The id of a stat's card, and of its layer: one card shows at a time, the
/// info box's or the Units guide's.
pub(super) fn stat_card_id() -> Id {
    Id::unique("build_stat_card")
}

/// A stat's card (R18.9): the stat's name as a heading and what the stat
/// means, as wide as a tile's card and framed as one. `pivot` is the
/// corner of the card that stands at `at`.
fn stat_card(ctx: &egui::Context, pivot: Align2, at: egui::Pos2, stat: Stat) {
    let (name, means) = meaning(stat);
    egui::Area::new(stat_card_id())
        .order(Order::Tooltip)
        .pivot(pivot)
        .fixed_pos(at)
        .constrain_to(ctx.content_rect())
        .interactable(false)
        .show(ctx, |ui| {
            card_frame().show(ui, |ui| {
                ui.set_width(CARD_POINTS - 2.0 * ITEM_SPACING_POINTS);
                ui.label(RichText::new(name).strong());
                ui.add(egui::Label::new(small_muted(means)).wrap());
            });
        });
}

/// Paints one tile: the tech's icon or its two letters; in its lower right
/// corner the cost of its next level, or the level it is owned at once no
/// further level can be bought; in its lower left corner the level reached
/// while another can be bought; its outline in the success colour once
/// the tech is owned; and in its upper right corner a small dot in the
/// success colour while a level of it was bought this build phase (A195).
fn paint_tile(ui: &Ui, at: Rect, tile: Tile, cost: u32, faded: bool) {
    if !ui.is_rect_visible(at) {
        return;
    }
    let painter = faded_painter(ui, at.expand(1.0), faded);
    let text_colour = colour(COLOURS.text);
    let muted = colour(COLOURS.muted_text);
    painter.rect_filled(at, CORNER_RADIUS_POINTS, colour(COLOURS.raised));
    let outline = if tile.owned > 0 {
        Stroke::new(2.0, colour(COLOURS.success))
    } else {
        Stroke::new(1.0, colour(CONTROL_OUTLINE))
    };
    painter.rect_stroke(at, CORNER_RADIUS_POINTS, outline, StrokeKind::Inside);
    let middle = egui::pos2(at.center().x, at.top() + 13.0);
    match icons::tech_stat(tile.tech) {
        Some(stat) => {
            let icon = Rect::from_center_size(middle, egui::Vec2::splat(ICON_POINTS + 2.0));
            icons::paint(&painter, icon, stat, text_colour);
        }
        None => {
            let letters = texts::tech_letters(tile.tech).unwrap_or_default();
            painter.text(
                middle,
                Align2::CENTER_CENTER,
                letters,
                font(&TextStyle::Small),
                text_colour,
            );
        }
    }
    if tile.bought {
        // The dot speaks of selling, the fading of buying only, so a tile
        // faded for want of gold shows it whole.
        let centre = egui::pos2(at.right() - DOT_INSET, at.top() + DOT_INSET);
        ui.painter_at(at.expand(1.0))
            .circle_filled(centre, DOT_RADIUS, colour(COLOURS.success));
    }
    let tiny = FontId::proportional(TILE_TEXT_POINTS);
    let right = egui::pos2(at.right() - 3.0, at.bottom() - 2.0);
    let left = egui::pos2(at.left() + 3.0, at.bottom() - 2.0);
    if tile.more {
        let cost = thousands(cost.into());
        painter.text(right, Align2::RIGHT_BOTTOM, cost, tiny.clone(), muted);
        if tile.owned > 0 {
            let level = texts::numeral(tile.owned);
            painter.text(left, Align2::LEFT_BOTTOM, level, tiny, text_colour);
        }
    } else {
        let level = texts::numeral(tile.owned);
        painter.text(right, Align2::RIGHT_BOTTOM, level, tiny, text_colour);
    }
}

/// A tile's card, to the left of the box: the tech's name and the level it
/// names, that level's effect for the pack's `kind` (A234), and its cost, or "Owned" with the tick once
/// no further level can be bought. With `sale`, the gold the sale of the
/// level bought this build phase gives back, it ends with the line that
/// offers the sale (A195).
fn tech_card(
    ctx: &egui::Context,
    box_rect: Rect,
    (kind, tile): (UnitKind, Tile),
    cost: u32,
    sale: Option<u32>,
) {
    let at = egui::pos2(box_rect.left() - ITEM_SPACING_POINTS, box_rect.bottom());
    egui::Area::new(Id::unique("build_info_box_tech_card"))
        .order(Order::Tooltip)
        .pivot(Align2::RIGHT_BOTTOM)
        .fixed_pos(at)
        .constrain_to(ctx.content_rect())
        .interactable(false)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(colour(COLOURS.panel))
                .stroke(Stroke::new(1.0, colour(CONTROL_OUTLINE)))
                .inner_margin(ITEM_SPACING_POINTS)
                .corner_radius(CORNER_RADIUS_POINTS)
                .show(ui, |ui| {
                    ui.set_width(CARD_POINTS - 2.0 * ITEM_SPACING_POINTS);
                    ui.label(RichText::new(tile.title()).strong());
                    let effect = texts::tech_level_effect(tile.tech, kind, tile.card_level());
                    ui.add(egui::Label::new(small_muted(effect)).wrap());
                    if tile.more {
                        ui.label(fill(&texts::COST, &[(NUMBER, &thousands(cost.into()))]));
                    } else {
                        ui.horizontal(|ui| {
                            let success = colour(COLOURS.success);
                            let (mark, _) = ui.allocate_exact_size(
                                egui::Vec2::splat(SMALL_POINTS),
                                Sense::hover(),
                            );
                            paint_tick(ui.painter(), mark, success);
                            ui.label(RichText::new(text(&texts::OWNED)).color(success));
                        });
                    }
                    if let Some(gold) = sale {
                        let gold = thousands(gold.into());
                        let line = fill(&texts::REFUND_TECH, &[(NUMBER, &gold)]);
                        ui.add(egui::Label::new(small_muted(line)).wrap());
                    }
                });
        });
}

/// When a row of the stats is shown.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shown {
    /// For every kind.
    Always,
    /// Only when the kind has some of it.
    NotZero,
    /// Only for a kind that is not melee (A172).
    Ranged,
}

/// A row of the stats: its icon, its name, how to read it from a kind's
/// stats as a whole number, how to write that number, and when it is
/// shown.
type StatRow = (
    Stat,
    &'static TextEntry,
    fn(&UnitStats) -> i64,
    fn(i64) -> String,
    Shown,
);

/// One stat as the box, the shop's stat block and the Units guide show it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct StatLine {
    /// Which stat, for its icon.
    pub(crate) stat: Stat,
    /// Its name: the icon's label (DPS's is written in full), and the
    /// guide's word.
    pub(crate) name: &'static str,
    /// The effective value.
    pub(crate) value: String,
    /// The base value, the kind's own at level 1, beside a changed one.
    pub(crate) base: Option<String>,
    /// What the next level would add, as "+600", where it adds anything
    /// (A171). Only the info box shows it, while Level up is hovered or
    /// focused.
    pub(crate) gain: Option<String>,
}

/// A raw `Fx` as [`number`] writes it.
fn raw_number(raw: i64) -> String {
    number(Fx::from_raw(i32::try_from(raw).unwrap_or(i32::MAX)))
}

/// A raw `Fx` as [`attack_rate`] writes it.
fn raw_rate(raw: i64) -> String {
    attack_rate(Fx::from_raw(i32::try_from(raw).unwrap_or(i32::MAX)))
}

/// How far a stored attack rate may stand from a number of thousandths and
/// still count as that number, in raw units (section 10.5, "DPS"): a rate
/// of the tables is stored to the nearest raw unit, and a tech adds a few
/// such parts.
const RATE_SLACK: i64 = 2;

/// DPS before it is rounded: damage x attacks per second, in parts of
/// 2^32 x 1,000 (section 10.5, "DPS"; A258). The same for every kind: what
/// one unit's attacks deal to one target in a second before armour.
///
/// The rate counts as the thousandths it is written with wherever it is
/// stored within [`RATE_SLACK`] of them, so the Sentinel's 0.4, stored as
/// 26,214 raw, gives 85 x 0.4 = 34 and not 33.999; a rate that is no number
/// of thousandths, as a card's share of one, counts as stored. A level's
/// gain is the difference of two of these, so it is the true gain and not
/// that of two rounded numbers.
fn dps_exact(stats: &UnitStats) -> i64 {
    let one = 1_i64 << Fx::FRACTION_BITS;
    let rate = i64::from(stats.attacks_per_second.raw());
    let thousandths = (rate * 1_000 + one / 2).div_euclid(one);
    let written = i64::from(Fx::from_decimal(thousandths, 1_000).raw());
    let rate = if (rate - written).abs() <= RATE_SLACK {
        thousandths * one
    } else {
        rate * 1_000
    };
    i64::try_from(i128::from(stats.damage.raw()) * i128::from(rate)).unwrap_or(i64::MAX)
}

/// A [`dps_exact`] value with one decimal at least and three at most,
/// rounded half up at the third: "262.5", "240.0", "131.25", "69.375",
/// "1,050.0".
fn dps(exact: i64) -> String {
    let one = 1_i128 << (2 * Fx::FRACTION_BITS);
    let thousandths =
        i64::try_from((i128::from(exact) + one / 2).div_euclid(one)).unwrap_or(i64::MAX);
    let mut words = format!(
        "{}.{:03}",
        thousands(thousandths.div_euclid(1_000)),
        thousandths.rem_euclid(1_000)
    );
    while words.ends_with('0') && !words.ends_with(".0") {
        words.pop();
    }
    words
}

/// The stats of a kind with `techs` at `level`, in the order of the Units
/// guide (section 10.15): name, effective value, the base value beside a
/// changed one, and what the next level would add. Minimum range, splash
/// and the barrier only where the kind has them, and projectile speed only
/// for a kind that is not melee; an instant shot's reads "instant".
/// Attacks per second and DPS have one decimal at least, "1.0", and three
/// at most, and the other stats keep [`number`]'s form (section 10.1,
/// "Numbers"; Q294, A258).
pub(crate) fn stat_lines(kind: UnitKind, techs: &[Tech], level: u32) -> Vec<StatLine> {
    lines_of(
        unit_stats(kind),
        &stats_at_level(kind, techs, unit_level(level)),
        &stats_at_level(kind, techs, unit_level(level.saturating_add(1))),
    )
}

/// [`stat_lines`] of the stats `now`, beside `base`, the kind's own at level
/// 1, with the gains up to `next`, those of the next level.
fn lines_of(base: &UnitStats, now: &UnitStats, next: &UnitStats) -> Vec<StatLine> {
    let rows: [StatRow; 12] = [
        (
            Stat::Hp,
            &texts::HP,
            |s| s.hp.raw().into(),
            raw_number,
            Shown::Always,
        ),
        (
            Stat::Damage,
            &texts::DAMAGE,
            |s| s.damage.raw().into(),
            raw_number,
            Shown::Always,
        ),
        (
            Stat::Attacks,
            &texts::ATTACKS,
            |s| s.attacks_per_second.raw().into(),
            raw_rate,
            Shown::Always,
        ),
        (Stat::Dps, &texts::DPS, dps_exact, dps, Shown::Always),
        (
            Stat::Range,
            &texts::RANGE,
            |s| s.range.raw().into(),
            raw_number,
            Shown::Always,
        ),
        (
            Stat::MinRange,
            &texts::MIN_RANGE,
            |s| s.min_range.raw().into(),
            raw_number,
            Shown::NotZero,
        ),
        (
            Stat::ProjectileSpeed,
            &texts::PROJECTILE_SPEED,
            |s| s.projectile_speed.raw().into(),
            raw_number,
            Shown::Ranged,
        ),
        (
            Stat::MoveSpeed,
            &texts::MOVE_SPEED,
            |s| s.move_speed.raw().into(),
            raw_number,
            Shown::Always,
        ),
        (
            Stat::Armour,
            &texts::ARMOUR,
            |s| s.armour.raw().into(),
            raw_number,
            Shown::Always,
        ),
        (
            Stat::Splash,
            &texts::SPLASH,
            |s| s.splash_radius.raw().into(),
            raw_number,
            Shown::NotZero,
        ),
        (
            Stat::BarrierRadius,
            &texts::BARRIER_RADIUS,
            |s| s.barrier_radius.raw().into(),
            raw_number,
            Shown::NotZero,
        ),
        (
            Stat::BarrierHp,
            &texts::BARRIER_HP,
            |s| s.barrier_hp.raw().into(),
            raw_number,
            Shown::NotZero,
        ),
    ];
    let instant = now.projectile == Some(ProjectileKind::InstantShot);
    rows.into_iter()
        .filter_map(|(stat, name, value_of, write, shown)| {
            let (before, after, later) = (value_of(base), value_of(now), value_of(next));
            let hidden = match shown {
                Shown::Always => false,
                Shown::NotZero => before == 0 && after == 0,
                // The Summoner summons where others shoot (R21.12).
                Shown::Ranged => matches!(now.projectile, None | Some(ProjectileKind::Summon)),
            };
            if hidden {
                return None;
            }
            // Section 10.5: "A kind whose damage is 0, the Seeder, shows a
            // dash, "-", where its damage would stand and where its DPS
            // would" (A159), and the Summoner, which never attacks, one for
            // its attacks per second too; no level raises any of the three
            // from 0.
            if matches!(stat, Stat::Damage | Stat::Dps | Stat::Attacks) && after == 0 {
                return Some(StatLine {
                    stat,
                    name: text(name),
                    value: text(&texts::NO_DAMAGE).to_string(),
                    base: None,
                    gain: None,
                });
            }
            if stat == Stat::ProjectileSpeed && instant {
                return Some(StatLine {
                    stat,
                    name: text(name),
                    value: text(&texts::INSTANT).to_string(),
                    base: None,
                    gain: None,
                });
            }
            Some(StatLine {
                stat,
                name: text(name),
                value: write(after),
                base: (before != after).then(|| write(before)),
                gain: (later > after)
                    .then(|| fill(&texts::GAIN, &[(NUMBER, &write(later - after))])),
            })
        })
        .collect()
}

/// The stats in the order of the info box and the shop's stat block
/// (section 10.5): damage, attacks per second and DPS, the first row of
/// their grid of three columns, so that DPS stands next to both (A171);
/// HP, armour, move speed and range; then projectile speed, minimum range,
/// splash radius, barrier radius and barrier HP, each only where the kind
/// has it.
#[cfg(test)]
pub(crate) fn box_stats(kind: UnitKind, techs: &[Tech], level: u32) -> Vec<StatLine> {
    in_box_order(stat_lines(kind, techs, level))
}

/// The stats of the info box and the shop's stat block for a pack of `kind`
/// at `level` that `player` has: with their techs and after their cards
/// (R20.19; section 20.10), in the box's order.
pub(super) fn player_box_stats(player: &PlayerState, kind: UnitKind, level: u32) -> Vec<StatLine> {
    in_box_order(lines_of(
        unit_stats(kind),
        &player_stats(player, kind, unit_level(level)),
        &player_stats(player, kind, unit_level(level.saturating_add(1))),
    ))
}

/// The stats of the Thralls a pack of `kind` at `level` summons for
/// `player`: with the techs and cards they have for the Summoner and at the
/// pack's level (R21.13), in the box's order; `None` for a kind that does
/// not summon.
pub(super) fn thrall_box_stats(
    player: &PlayerState,
    kind: UnitKind,
    level: u32,
) -> Option<Vec<StatLine>> {
    (kind == UnitKind::Summoner).then(|| player_box_stats(player, UnitKind::Thrall, level))
}

/// `lines` in the order [`box_stats`] names.
fn in_box_order(mut lines: Vec<StatLine>) -> Vec<StatLine> {
    const ORDER: [Stat; 12] = [
        Stat::Damage,
        Stat::Attacks,
        Stat::Dps,
        Stat::Hp,
        Stat::Armour,
        Stat::MoveSpeed,
        Stat::Range,
        Stat::ProjectileSpeed,
        Stat::MinRange,
        Stat::Splash,
        Stat::BarrierRadius,
        Stat::BarrierHp,
    ];
    lines.sort_by_key(|line| ORDER.iter().position(|&stat| stat == line.stat));
    lines
}

/// The stats as the Units guide shows them (section 10.15): a grid of
/// name and value, one line per stat. The line the pointer is on shows its
/// stat's card to the right of the grid, its top level with the line
/// (R18.9).
pub(crate) fn stats(ui: &mut Ui, id_salt: &str, kind: UnitKind, techs: &[Tech]) {
    const ROW_GAP: f32 = 2.0;
    // Each line's stat with its top and bottom.
    let mut lines: Vec<(Stat, egui::Rangef)> = Vec::new();
    let grid = Grid::new(id_salt)
        .num_columns(3)
        .spacing(egui::vec2(ITEM_SPACING_POINTS * 2.0, ROW_GAP))
        .show(ui, |ui| {
            for line in stat_lines(kind, techs, 1) {
                let name = ui.label(small_muted(line.name)).rect;
                let value = ui.label(line.value).rect;
                match line.base {
                    Some(base) => ui.label(small_muted(base)),
                    None => ui.label(""),
                };
                ui.end_row();
                lines.push((line.stat, name.union(value).y_range()));
            }
        })
        .response
        .rect;
    // A line reaches half way to its neighbours, so that the card does not
    // flicker as the pointer crosses from one line to the next.
    let pointed = lines.into_iter().find(|(_, rows)| {
        let line = Rect::from_x_y_ranges(grid.x_range(), rows.expand(ROW_GAP / 2.0));
        ui.rect_contains_pointer(line)
    });
    if let Some((stat, rows)) = pointed {
        let at = egui::pos2(grid.right() + 2.0 * ITEM_SPACING_POINTS, rows.min);
        stat_card(ui.ctx(), Align2::LEFT_TOP, at, stat);
    }
}

/// The pack's damage dealt and kills, last round and whole match (UN15): a
/// table of two rows under its two column headings. Damage soaked is not
/// in the box.
fn statistics(ui: &mut Ui, table: Rect, build: &Build<'_>, id: PackId) {
    let totals = build
        .state()
        .pack_totals
        .iter()
        .find(|totals| totals.pack == id);
    let last = totals.map_or_else(StatTotals::default, |totals| totals.last_round);
    let whole = totals.map_or_else(StatTotals::default, |totals| totals.whole_match);
    // Damage is a raw `Fx` sum (R6.16), shown in whole points rounded down
    // as on the Result and Game over screens.
    let rows: [(String, String, String); 3] = [
        (
            String::new(),
            text(&texts::LAST_ROUND).to_string(),
            text(&texts::WHOLE_MATCH).to_string(),
        ),
        (
            text(&texts::DAMAGE_DEALT).to_string(),
            raw_sum(last.damage_dealt),
            raw_sum(whole.damage_dealt),
        ),
        (
            text(&texts::KILLS).to_string(),
            thousands(last.kills.into()),
            thousands(whole.kills.into()),
        ),
    ];
    // The two columns of numbers end at these distances from the right.
    let column = 84.0;
    for (index, (name, last, whole)) in rows.into_iter().enumerate() {
        let line = Rect::from_min_size(
            egui::pos2(table.left(), table.top() + TABLE_ROW * index as f32),
            egui::vec2(table.width(), TABLE_ROW),
        );
        let heading = index == 0;
        let mut names = part(
            ui,
            ("statistics", index),
            line,
            Layout::left_to_right(Align::Center),
        );
        if !name.is_empty() {
            names.label(small_muted(name));
        }
        let mut numbers = part(
            ui,
            ("statistics_numbers", index),
            line,
            Layout::right_to_left(Align::Center),
        );
        for words in [whole, last] {
            let (cell, _) =
                numbers.allocate_exact_size(egui::vec2(column, TABLE_ROW), Sense::hover());
            let mut cell_ui = part(
                &mut numbers,
                &words,
                cell,
                Layout::right_to_left(Align::Center),
            );
            if heading {
                cell_ui.label(small_muted(words));
            } else {
                cell_ui.label(words);
            }
        }
    }
}

/// Several packs selected: their number, their summed cost and one line per
/// pack, with no tiles.
fn several_packs(ui: &mut Ui, inner: Rect, packs: &[&FieldPack]) {
    let mut y = inner.top();
    let heading = row(inner, &mut y, HEADER);
    part(ui, "count", heading, Layout::left_to_right(Align::Center)).label(
        RichText::new(fill(
            &texts::SELECTED_COUNT,
            &[(NUMBER, &packs.len().to_string())],
        ))
        .strong(),
    );
    let total: u32 = packs
        .iter()
        .map(|selected| pack(selected.kind).cost)
        .fold(0, u32::saturating_add);
    let cost = row(inner, &mut y, TABLE_ROW);
    part(ui, "cost", cost, Layout::left_to_right(Align::Center)).label(fill(
        &texts::SELECTED_COST,
        &[(NUMBER, &thousands(total.into()))],
    ));
    line(ui, inner, &mut y);
    for (index, selected) in packs.iter().enumerate() {
        let at = row(inner, &mut y, TABLE_ROW);
        part(
            ui,
            ("pack", index),
            at,
            Layout::left_to_right(Align::Center),
        )
        .label(pack_name(selected.kind));
        let cost = thousands(pack(selected.kind).cost.into());
        part(
            ui,
            ("pack_cost", index),
            at,
            Layout::right_to_left(Align::Center),
        )
        .label(small_muted(fill(&texts::COST, &[(NUMBER, &cost)])));
    }
}
