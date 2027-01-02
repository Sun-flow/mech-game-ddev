//! The Draft/ban screen (SPECS.md sections 10.4 and 7.5).
//!
//! The screen shows the 13 kinds as cards in the order of section 12.2,
//! grouped by tier, and sends `Command::ToggleBan` and
//! `Command::ConfirmBans`. A third pick is refused here, before it is sent,
//! with "You can ban 2": the view says how many picks there are, so the
//! refusal can be told beforehand (`UiOutput::commands`).
//!
//! The role a card's detail line puts together from the data lives here;
//! the names of the kinds are the base's, which every screen shares.
//!
//! Draft/ban has no match top bar, as its mockup draws it (section 10.1,
//! Q194). The banner line keeps its place at the top centre of the screen,
//! through [`top_centre_lines`], which Game over shares.

use egui::accesskit::Role;
use egui::{
    Align, Color32, EventFilter, Key, Layout, Modifiers, Rect, Response, RichText, Sense, Stroke,
    TextStyle, Ui, UiBuilder, Vec2, WidgetInfo,
};
use session::Command;
use session::view::{BanStage, BanView, Banner, MatchView, PhaseView, Place, RevealedBan};
use sim::data::{Category, ProjectileKind, UnitKind, category, pack, packs, unit_stats};
use sim::{Fx, Slot};

use crate::base::context::{ScreenContext, text};
use crate::base::focus::{Group, GroupAxis, scroll_into_view};
use crate::base::pieces::{
    NUMBER, attack_rate, banner_is_alert, banner_text, faded_painter, fill, kind_name, match_entry,
    match_name, paint_kind_icon, phase_timer, small_muted, team_swatch, text_width, thousands,
    timer_alert, timer_alert_shows, warning_sign, whole,
};
use crate::base::scale::MATCH_BAR_HEIGHT_POINTS;
use crate::base::text::{TextEntry, entry, texts};
use crate::base::theme::{
    BODY_POINTS, COLOURS, CONTROL_HEIGHT_POINTS, CONTROL_OUTLINE, CORNER_RADIUS_POINTS,
    ITEM_SPACING_POINTS, PANEL_MARGIN_POINTS, colour, font, outline_stroke, paint_control_box,
};

use crate::screens::build::summons_words;

#[cfg(test)]
pub(crate) mod tests;

/// What the screen keeps from one frame to the next: where focus is among
/// the cards, and whether a third pick was just refused.
#[derive(Debug, Default)]
pub struct State {
    /// The cards, one stop: the arrow keys move between them (section 10.1).
    cards: Group,
    /// The card to give focus to in the next frame it is drawn, after Up or
    /// Down moved to a card drawn before the one that had focus.
    focus_card: Option<usize>,
    /// Where each card was drawn in the last frame, in card order: Up and
    /// Down go to the nearest card above or below.
    card_rects: Vec<Rect>,
    /// "You can ban 2" is showing: a third pick was refused. The next
    /// accepted toggle clears it.
    refused: bool,
    /// A toggle asked for this frame, sent once the cards are drawn.
    pending: Option<UnitKind>,
}

texts! {
    /// The screen's part of the text table.
    pub const TEXT;

    /// Section 10.4: the heading.
    pub(crate) const HEADING: TextEntry = entry("draft_ban.heading", "Choose up to M kinds to ban");

    /// A card's tier, and the heading of a row of cards.
    pub(crate) const TIER: TextEntry = entry("draft_ban.tier", "Tier N");

    /// Section 10.4, "Choosing": a banned card carries a cross and this word.
    pub(crate) const BANNED: TextEntry = entry("draft_ban.banned", "BANNED");

    /// Section 10.4: the count of the local player's picks.
    pub(crate) const YOUR_BANS: TextEntry = entry("draft_ban.your_bans", "Your bans: N / M");

    /// Section 10.4, "Choosing": a third pick is refused with this.
    pub(crate) const BAN_LIMIT: TextEntry = entry("draft_ban.ban_limit", "You can ban M");

    /// Section 10.4: the button that confirms the picks.
    pub(crate) const CONFIRM: TextEntry = entry("draft_ban.confirm", "Confirm bans");

    /// The detail line: hit points.
    pub(crate) const DETAIL_HP: TextEntry = entry("draft_ban.detail.hp", "HP N");

    /// The detail line: the damage of one attack.
    pub(crate) const DETAIL_DAMAGE: TextEntry = entry("draft_ban.detail.damage", "Damage N");

    /// The detail line: the damage of a kind whose damage is 0, the
    /// Seeder: a dash, as in the info box (sections 10.4 and 10.5; A159).
    pub(crate) const DETAIL_NO_DAMAGE: TextEntry =
        entry("draft_ban.detail.no_damage", "Damage -");

    /// The detail line: the attack range.
    pub(crate) const DETAIL_RANGE: TextEntry = entry("draft_ban.detail.range", "Range N");

    /// The detail line: attacks per second.
    pub(crate) const DETAIL_ATTACKS: TextEntry = entry("draft_ban.detail.attacks", "N attacks per second");

    /// The detail line: the pack size.
    pub(crate) const DETAIL_PACK: TextEntry = entry("draft_ban.detail.pack", "Pack of N");

    /// The detail line: the pack's cost.
    pub(crate) const DETAIL_COST: TextEntry = entry("draft_ban.detail.cost", "N gold");

    /// The role: the categories of R8.33, in the order of [`Category`].
    pub(crate) const CATEGORY_NAMES: [TextEntry; 4] = [
        entry("draft_ban.role.frontline", "Frontline"),
        entry("draft_ban.role.ranged", "Ranged"),
        entry("draft_ban.role.support", "Support"),
        entry("draft_ban.role.swarm", "Swarm"),
    ];

    /// The role: a kind whose projectile is "none".
    pub(crate) const ROLE_MELEE: TextEntry = entry("draft_ban.role.melee", "melee");

    /// The role: the projectiles' names, in the order bullet, laser,
    /// rocket, instant, pulse (section 12.1).
    pub(crate) const PROJECTILE_NAMES: [TextEntry; 6] = [
        entry("draft_ban.role.bullet", "bullet"),
        entry("draft_ban.role.laser", "laser"),
        entry("draft_ban.role.rocket", "rocket"),
        entry("draft_ban.role.instant", "instant"),
        entry("draft_ban.role.pulse", "pulse"),
        entry("draft_ban.role.canister", "canister"),
    ];

    /// The role: a kind that attacks nothing and summons (R21.12).
    pub(crate) const ROLE_SUMMONS: TextEntry = entry("draft_ban.role.summons", "summons");

    /// The role: a kind with a splash radius.
    pub(crate) const ROLE_SPLASH: TextEntry = entry("draft_ban.role.splash", "splash");

    /// The role: a kind with a barrier.
    pub(crate) const ROLE_BARRIER: TextEntry = entry("draft_ban.role.barrier", "barrier");

    /// The role: the Interceptor (R8.7).
    pub(crate) const ROLE_INTERCEPTS: TextEntry =
        entry("draft_ban.role.intercepts", "shoots down rockets");
}

/// Section 10.4: the role of a kind, put together from data: its category
/// (R8.33), then "melee" or its projectile's name, then "splash" if it has a
/// splash radius, "barrier" if it has one, and "shoots down rockets" for the
/// Interceptor. "Swarm, melee, splash".
pub(crate) fn role(kind: UnitKind) -> String {
    let stats = unit_stats(kind);
    let category_name = match category(kind) {
        Category::Frontline => &CATEGORY_NAMES[0],
        Category::Ranged => &CATEGORY_NAMES[1],
        Category::Support => &CATEGORY_NAMES[2],
        Category::Swarm => &CATEGORY_NAMES[3],
    };
    let attack = match stats.projectile {
        None => &ROLE_MELEE,
        Some(ProjectileKind::Bullet) => &PROJECTILE_NAMES[0],
        Some(ProjectileKind::Laser) => &PROJECTILE_NAMES[1],
        Some(ProjectileKind::Rocket) => &PROJECTILE_NAMES[2],
        Some(ProjectileKind::InstantShot) => &PROJECTILE_NAMES[3],
        Some(ProjectileKind::Pulse) => &PROJECTILE_NAMES[4],
        Some(ProjectileKind::Canister) => &PROJECTILE_NAMES[5],
        Some(ProjectileKind::Summon) => &ROLE_SUMMONS,
    };
    let mut words = vec![text(category_name), text(attack)];
    if stats.splash_radius > Fx::ZERO {
        words.push(text(&ROLE_SPLASH));
    }
    if stats.barrier_radius > Fx::ZERO {
        words.push(text(&ROLE_BARRIER));
    }
    if kind == UnitKind::Interceptor {
        words.push(text(&ROLE_INTERCEPTS));
    }
    words.join(", ")
}

/// Section 10.4: the detail line of a card after the kind's name: its role,
/// HP, damage, range, attacks per second, pack size and cost, before techs.
/// "A kind whose damage is 0, the Seeder and the Summoner, shows a dash, "-",
/// where its damage would stand" (A159), and the Summoner the line "Summons
/// 4 Thralls every 10 s" where its attacks per second would (R21.12).
pub(crate) fn detail(kind: UnitKind) -> String {
    let stats = unit_stats(kind);
    let row = pack(kind);
    let damage = if stats.damage == Fx::ZERO {
        text(&DETAIL_NO_DAMAGE).to_string()
    } else {
        fill(&DETAIL_DAMAGE, &[(NUMBER, &whole(stats.damage))])
    };
    // The Summoner attacks nothing: what it does stands there (R21.12).
    let attacks = if kind == UnitKind::Summoner {
        summons_words(0)
    } else {
        let rate = attack_rate(stats.attacks_per_second);
        fill(&DETAIL_ATTACKS, &[(NUMBER, &rate)])
    };
    [
        role(kind),
        fill(&DETAIL_HP, &[(NUMBER, &whole(stats.hp))]),
        damage,
        fill(&DETAIL_RANGE, &[(NUMBER, &whole(stats.range))]),
        attacks,
        fill(&DETAIL_PACK, &[(NUMBER, &row.size.to_string())]),
        fill(&DETAIL_COST, &[(NUMBER, &thousands(i64::from(row.cost)))]),
    ]
    .join("   ·   ")
}

/// The kinds in the order of the cards: section 12.2.
fn card_kinds() -> [UnitKind; UnitKind::COUNT] {
    packs().map(|row| row.kind)
}

/// The size of a card, in points.
const CARD_SIZE: Vec2 = egui::vec2(128.0, 104.0);

/// The cards of the longest row, tier 2's: the block that the cards, the
/// detail line and the footer share is as wide as they are.
const LONGEST_ROW: f32 = 9.0;

/// The size of a kind's shape on a card, in points.
const CARD_ICON_POINTS: f32 = 36.0;

/// Section 10.4: what a card shows besides the kind.
struct CardFacts<'v> {
    /// Banned: by the local player's pick, or, once revealed, by anyone.
    banned: bool,
    /// Once revealed: the players who banned it, in slot order.
    by: Vec<&'v RevealedBan>,
    /// Whether the card can be toggled.
    enabled: bool,
}

/// Shows the screen for one frame: draws it from the frame's input and
/// pushes what the player asks onto the frame's output.
pub fn show(context: &mut ScreenContext<'_, '_>, state: &mut State) {
    let view = context.input.view;
    let Place::Match(in_match) = &view.place else {
        return;
    };
    let PhaseView::Ban(ban) = &in_match.phase else {
        return;
    };
    top_centre_lines(
        context.ui,
        in_match,
        view.online.banner.as_ref(),
        &view.online.waiting_for,
        &[],
    );
    // Section 4.4 (A142): the bans per player of the match's settings.
    let most = in_match.state.rules.bans_per_player.to_string();
    let parts = Parts {
        in_match,
        looks: context.looks,
        weight: context.input.settings.interface.team_patterns,
    };
    let commands = &mut context.out.commands;
    // Section 10.4 (vs-8): the cards keep the outer margin of the other
    // screens, as the mockup draws them.
    let inset = context
        .ui
        .available_rect_before_wrap()
        .shrink2(egui::vec2(PANEL_MARGIN_POINTS, 0.0));
    context
        .ui
        .scope_builder(egui::UiBuilder::new().max_rect(inset), |ui| {
            egui::ScrollArea::vertical()
                .id_salt("draft_ban")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // The block: as wide as tier 2's row where the window
                    // has room for it, in the middle, also from top to
                    // bottom.
                    let gaps = ui.spacing().item_spacing.x * (LONGEST_ROW - 1.0);
                    let widest = CARD_SIZE.x * LONGEST_ROW + gaps;
                    let width = widest.min(ui.available_width());
                    let window = ui.ctx().content_rect();
                    let top =
                        window.center().y - height(ui, width, ban.timer_left_ms.is_some()) / 2.0;
                    // Not over the lines at the top centre.
                    let above = (top - inset.top()).floor().max(ITEM_SPACING_POINTS);
                    ui.add_space(above);
                    ui.vertical_centered(|ui| {
                        ui.heading(fill(&HEADING, &[("M", &most)]));
                        // Section 10.1, "Times" (Q300, A198): its warning for
                        // the last 15 seconds.
                        // R4.1: no timer when the build timer is No limit.
                        if let Some(left) = ban.timer_left_ms {
                            phase_timer(ui, u64::from(left), |time| {
                                time.heading().color(colour(COLOURS.accent))
                            });
                        }
                    });
                    let room = ui.available_rect_before_wrap();
                    let left = room.left() + ((room.width() - width) / 2.0).floor();
                    let block =
                        Rect::from_min_size(egui::pos2(left, room.top()), Vec2::new(width, 0.0));
                    let builder = UiBuilder::new()
                        .max_rect(block)
                        .layout(Layout::top_down(Align::Min));
                    ui.scope_builder(builder, |ui| {
                        let shown = cards(ui, parts, ban, state);
                        if let Some(kind) = state.pending.take() {
                            commands.push(Command::ToggleBan(kind));
                        }
                        ui.add_space(ITEM_SPACING_POINTS);
                        footer(ui, ban, shown, state, &most, commands);
                    });
                });
        });
    // Section 10.1, "The timer alert" (UI24): over the cards, painted so
    // that it takes no pointer; not once the bans are confirmed.
    let timer = ban.timer_left_ms.map(u64::from);
    let interface = context.input.settings.interface;
    let choosing = matches!(ban.stage, BanStage::Choosing);
    if let Some(left) = timer
        && timer_alert_shows(timer, interface.timer_alert, choosing)
    {
        timer_alert(context.ui, inset, left, interface.reduced_motion);
    }
}

/// Section 10.1 (Q194): on Draft/ban and Game over, which have no match top
/// bar, the lines at the top centre of the screen: the banner, when the view
/// has one, then `more` (Game over's "NAME wants a rematch", section 10.8),
/// one under the other. The strip is as high as the top bar of the other
/// match screens, also when it is empty, so the line keeps its place and
/// nothing moves when one appears. An alert carries the warning sign and
/// the warning colour (R11.4), as in the top bar.
pub(crate) fn top_centre_lines(
    ui: &mut Ui,
    in_match: &MatchView<'_>,
    banner: Option<&Banner>,
    waiting: &[bool; Slot::COUNT],
    more: &[String],
) {
    let mut lines: Vec<(String, Color32, bool)> = Vec::new();
    if let Some(banner) = banner {
        let alert = banner_is_alert(banner);
        let words = banner_text(banner, waiting, in_match.players.len(), |slot| {
            match_name(in_match, slot)
        });
        let tint = if alert {
            colour(COLOURS.warning)
        } else {
            colour(COLOURS.text)
        };
        lines.push((words, tint, alert));
    }
    lines.extend(
        more.iter()
            .map(|words| (words.clone(), colour(COLOURS.accent), false)),
    );
    let line_height = ui.text_style_height(&TextStyle::Body) + ITEM_SPACING_POINTS;
    let height = MATCH_BAR_HEIGHT_POINTS.max(line_height * lines.len() as f32);
    let (strip, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
    let mut top = strip.center().y - line_height * lines.len() as f32 / 2.0;
    for (words, tint, alert) in lines {
        let words_width = text_width(ui, &words, font(&TextStyle::Body));
        let sign = if alert {
            BODY_POINTS + ui.spacing().item_spacing.x
        } else {
            0.0
        };
        let width = (words_width + sign).min(strip.width());
        let left = (strip.center().x - width / 2.0).max(strip.left());
        let line = Rect::from_min_max(
            egui::pos2(left, top),
            egui::pos2(strip.right(), top + line_height),
        );
        ui.scope_builder(
            UiBuilder::new()
                .max_rect(line)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| {
                ui.set_clip_rect(line.intersect(strip));
                if alert {
                    warning_sign(ui);
                }
                ui.add(egui::Label::new(RichText::new(words).color(tint)).truncate());
            },
        );
        top += line_height;
    }
}

/// What the cards need from the context.
#[derive(Clone, Copy)]
struct Parts<'c, 'v> {
    in_match: &'c MatchView<'v>,
    looks: crate::base::pieces::Looks,
    weight: settings::TeamPatterns,
}

/// The cards that stand side by side in `width`; a tier that has more goes
/// on in the next line.
fn cards_in_a_line(ui: &Ui, width: f32) -> usize {
    let gap = ui.spacing().item_spacing.x;
    (((width + gap) / (CARD_SIZE.x + gap)).floor() as usize).max(1)
}

/// The height of what the screen shows in a block `width` wide, from the
/// heading to Confirm bans, with the detail line on one line. It is worked
/// out before the screen is drawn, as each frame is drawn once
/// (section 10.1, "The first frame").
fn height(ui: &Ui, width: f32, timer: bool) -> f32 {
    let gap = ui.spacing().item_spacing.y;
    let text = |style: TextStyle| ui.text_style_height(&style);
    let headings = if timer { 2.0 } else { 1.0 };
    let room = cards_in_a_line(ui, width);
    let kinds = card_kinds();
    let tiers: f32 = (1..=3u32)
        .map(|tier| {
            let count = kinds.iter().filter(|&&kind| pack(kind).tier == tier);
            let lines = count.count().div_ceil(room) as f32;
            ITEM_SPACING_POINTS + text(TextStyle::Small) + gap + lines * (CARD_SIZE.y + gap)
        })
        .sum();
    // A line of labels that wraps is as high as a control.
    let strip = ui.spacing().interact_size.y + 2.0 * ITEM_SPACING_POINTS + gap;
    headings * (text(TextStyle::Heading) + gap)
        + tiers
        + ITEM_SPACING_POINTS
        + strip
        + CONTROL_HEIGHT_POINTS
}

/// The cards in rows by tier. Returns the kind whose detail line shows:
/// the hovered card, else the current one.
fn cards(ui: &mut Ui, parts: Parts<'_, '_>, ban: &BanView<'_>, state: &mut State) -> UnitKind {
    let kinds = card_kinds();
    let choosing = matches!(ban.stage, BanStage::Choosing);
    let mut toggled = None;
    let mut hovered = None;
    let mut rects = vec![Rect::NOTHING; kinds.len()];
    let width = ui.available_width();
    let gap = ui.spacing().item_spacing.x;
    let room = cards_in_a_line(ui, width);
    for tier in 1..=3u32 {
        ui.add_space(ITEM_SPACING_POINTS);
        ui.vertical_centered(|ui| {
            ui.label(small_muted(fill(&TIER, &[(NUMBER, &tier.to_string())])));
        });
        let row: Vec<(usize, UnitKind)> = kinds
            .iter()
            .copied()
            .enumerate()
            .filter(|&(_, kind)| pack(kind).tier == tier)
            .collect();
        for line in row.chunks(room) {
            let cards = line.len() as f32;
            let taken = CARD_SIZE.x * cards + gap * (cards - 1.0);
            ui.horizontal(|ui| {
                ui.add_space(((width - taken) / 2.0).floor().max(0.0));
                for &(index, kind) in line {
                    let facts = card_facts(kind, ban, &parts.in_match.state.banned, choosing);
                    let response = if facts.enabled {
                        let response = state.cards.item(
                            ui,
                            index,
                            kinds.len(),
                            GroupAxis::Horizontal,
                            |ui, sense| card(ui, sense, kind, &facts, parts),
                        );
                        if state.focus_card == Some(index) {
                            response.request_focus();
                            state.focus_card = None;
                        }
                        if response.has_focus() {
                            rows_by_arrows(ui, &response, index, state);
                        }
                        response
                    } else {
                        let response = card(ui, Sense::hover(), kind, &facts, parts);
                        scroll_into_view(&response);
                        response
                    };
                    if response.clicked() {
                        toggled = Some(kind);
                    }
                    if response.hovered() {
                        hovered = Some(kind);
                    }
                    if let Some(rect) = rects.get_mut(index) {
                        *rect = response.rect;
                    }
                }
            });
        }
    }
    state.card_rects = rects;
    if let Some(kind) = toggled {
        state.toggle(kind, ban, parts.in_match.state.rules.bans_per_player);
    }
    let current = kinds
        .get(state.cards.current())
        .copied()
        .unwrap_or(kinds[0]);
    hovered.unwrap_or(current)
}

impl State {
    /// A press on a card while choosing: an un-ban always, a ban while fewer
    /// than 2 are picked; a third pick is refused with "You can ban 2"
    /// (section 10.4). The command goes out from the footer, which holds the
    /// frame's output.
    fn toggle(&mut self, kind: UnitKind, ban: &BanView<'_>, most: u32) {
        let limit = usize::try_from(most).unwrap_or(2);
        if ban.picks.contains(&kind) || ban.picks.len() < limit {
            self.refused = false;
            self.pending = Some(kind);
        } else {
            self.refused = true;
        }
    }
}

/// Up and Down inside the cards: to the nearest card above or below the
/// focused one, as the rows are laid out. Left and Right are the group's.
fn rows_by_arrows(ui: &Ui, response: &Response, index: usize, state: &mut State) {
    let ctx = ui.ctx();
    ctx.memory_mut(|memory| {
        memory.set_focus_lock_filter(
            response.id,
            EventFilter {
                horizontal_arrows: true,
                vertical_arrows: true,
                ..EventFilter::default()
            },
        );
    });
    let up = ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::ArrowUp));
    let down = ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::ArrowDown));
    let from = response.rect;
    let target = if up {
        nearest_card(&state.card_rects, from, -1.0)
    } else if down {
        nearest_card(&state.card_rects, from, 1.0)
    } else {
        None
    };
    if let Some(target) = target.filter(|target| *target != index) {
        state.cards.set_current(target);
        state.focus_card = Some(target);
        ui.ctx().request_repaint();
    }
}

/// The card nearest to `from` in the row above (`direction` -1) or below
/// (+1): the closest row first, then the closest across.
fn nearest_card(rects: &[Rect], from: Rect, direction: f32) -> Option<usize> {
    rects
        .iter()
        .enumerate()
        .filter(|(_, rect)| rect.is_positive())
        .filter(|(_, rect)| (rect.center().y - from.center().y) * direction > from.height() / 2.0)
        .min_by(|(_, a), (_, b)| {
            let key = |rect: &Rect| {
                (
                    (rect.center().y - from.center().y).abs(),
                    (rect.center().x - from.center().x).abs(),
                )
            };
            key(a)
                .partial_cmp(&key(b))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(index, _)| index)
}

/// What a card shows in the present stage. Once revealed a card is banned
/// when the match bans its kind (`banned`, the match state's): with more
/// than two players the vote bans at most 4 of the kinds named (R16.10),
/// and every player who named the kind is listed on its card all the same.
fn card_facts<'v>(
    kind: UnitKind,
    ban: &BanView<'v>,
    banned: &[UnitKind],
    choosing: bool,
) -> CardFacts<'v> {
    match ban.stage {
        BanStage::Revealed(revealed) => {
            let by: Vec<&RevealedBan> = revealed.iter().filter(|ban| ban.kind == kind).collect();
            CardFacts {
                banned: banned.contains(&kind),
                by,
                enabled: false,
            }
        }
        BanStage::Choosing | BanStage::Confirmed => CardFacts {
            banned: ban.picks.contains(&kind),
            by: Vec::new(),
            enabled: choosing,
        },
    }
}

/// One card: the kind's shape, its name, and its tier, or a cross and
/// BANNED; once revealed, the swatch and name of each player who banned it.
/// Its name for the accessibility checks is the name and the tier or BANNED.
fn card(
    ui: &mut Ui,
    sense: Sense,
    kind: UnitKind,
    facts: &CardFacts<'_>,
    parts: Parts<'_, '_>,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(CARD_SIZE, sense);
    let tier = fill(&TIER, &[(NUMBER, &pack(kind).tier.to_string())]);
    let status = if facts.banned {
        text(&BANNED).to_string()
    } else {
        tier
    };
    let label = format!("{}, {status}", kind_name(kind));
    let enabled = facts.enabled;
    let banned = facts.banned;
    response.widget_info(|| WidgetInfo::selected(Role::Button, enabled, banned, &label));
    if !ui.is_rect_visible(rect) {
        return response;
    }
    // Section 10.1: a locked card is a disabled control, drawn at 50%.
    let painter = faded_painter(ui, rect.expand(1.0), !enabled);
    let fill_colour = if response.hovered() && enabled {
        colour(COLOURS.raised).gamma_multiply(1.2)
    } else {
        colour(COLOURS.raised)
    };
    let outline = if banned {
        COLOURS.warning
    } else {
        CONTROL_OUTLINE
    };
    paint_control_box(&painter, rect, fill_colour, outline_stroke(outline));
    let icon = Rect::from_center_size(
        egui::pos2(rect.center().x, rect.top() + 8.0 + CARD_ICON_POINTS / 2.0),
        Vec2::splat(CARD_ICON_POINTS),
    );
    paint_kind_icon(
        &painter,
        icon,
        &(parts.looks.kind)(kind),
        colour(COLOURS.text),
    );
    let name_top = icon.bottom() + 4.0;
    painter.text(
        egui::pos2(rect.center().x, name_top),
        egui::Align2::CENTER_TOP,
        kind_name(kind),
        font(&egui::TextStyle::Body),
        colour(COLOURS.text),
    );
    let status_colour = if banned {
        colour(COLOURS.warning)
    } else {
        colour(COLOURS.muted_text)
    };
    painter.text(
        egui::pos2(rect.center().x, name_top + 20.0),
        egui::Align2::CENTER_TOP,
        &status,
        font(&egui::TextStyle::Small),
        status_colour,
    );
    if banned {
        paint_cross(&painter, icon.expand(4.0), colour(COLOURS.warning));
    }
    if !facts.by.is_empty() {
        let names: Vec<(u8, String)> = facts
            .by
            .iter()
            .map(|ban| {
                (
                    match_entry(parts.in_match, ban.slot),
                    match_name(parts.in_match, ban.slot),
                )
            })
            .collect();
        let line = Rect::from_min_max(
            egui::pos2(rect.left() + 4.0, rect.top() + 4.0),
            egui::pos2(
                rect.right() - 4.0,
                rect.top() + 4.0 + crate::base::pieces::SWATCH_POINTS,
            ),
        );
        let mut child = ui.new_child(
            UiBuilder::new()
                .max_rect(line)
                .layout(Layout::left_to_right(Align::Center)),
        );
        child.spacing_mut().item_spacing.x = 4.0;
        for (entry, name) in names {
            team_swatch(&mut child, &parts.looks, entry, parts.weight);
            child.label(RichText::new(name).small());
        }
    }
    response
}

/// The cross over a banned card (R11.4: a banned kind carries a cross and
/// the word BANNED).
fn paint_cross(painter: &egui::Painter, rect: Rect, ink: Color32) {
    let stroke = Stroke::new(3.0, ink);
    painter.line_segment([rect.left_top(), rect.right_bottom()], stroke);
    painter.line_segment([rect.right_top(), rect.left_bottom()], stroke);
}

/// The footer: the detail line of the shown card, "Your bans: n / 2", the
/// refusal when there is one, and Confirm bans.
fn footer(
    ui: &mut Ui,
    ban: &BanView<'_>,
    kind: UnitKind,
    state: &State,
    most: &str,
    commands: &mut Vec<Command>,
) {
    egui::Frame::new()
        .fill(colour(COLOURS.panel))
        .corner_radius(CORNER_RADIUS_POINTS)
        .inner_margin(ITEM_SPACING_POINTS)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(kind_name(kind)).strong());
                ui.add_space(ITEM_SPACING_POINTS);
                ui.label(detail(kind));
            });
        });
    let choosing = matches!(ban.stage, BanStage::Choosing);
    ui.horizontal(|ui| {
        ui.label(fill(
            &YOUR_BANS,
            &[(NUMBER, &ban.picks.len().to_string()), ("M", most)],
        ));
        if state.refused && choosing {
            ui.add_space(ITEM_SPACING_POINTS);
            let limit = fill(&BAN_LIMIT, &[("M", most)]);
            ui.label(RichText::new(limit).color(colour(COLOURS.warning)));
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let confirm = ui.add_enabled(choosing, egui::Button::new(text(&CONFIRM)));
            scroll_into_view(&confirm);
            if confirm.clicked() {
                commands.push(Command::ConfirmBans);
            }
        });
    });
    ui.add_space(ITEM_SPACING_POINTS);
}
