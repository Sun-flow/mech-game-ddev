//! The Draft/ban screen (SPECS.md sections 10.4 and 7.5).
//!
//! Owned by package 27, which fills in this file: the fields of [`State`],
//! the body of [`show`] and the entries of [`TEXT`].
//!
//! The screen shows the 13 kinds as cards in the order of section 12.2,
//! grouped by tier, and sends `Command::ToggleBan` and
//! `Command::ConfirmBans`. A third pick is refused here, before it is sent,
//! with "You can ban 2": the view says how many picks there are, so the
//! refusal can be told beforehand (`UiOutput::commands`).
//!
//! The names of the kinds live here, with the role a card's detail line
//! puts together from the data: the other match screens of package 27 name
//! kinds through [`kind_name`].
//!
//! Draft/ban has no match top bar, as its mockup draws it (section 10.1,
//! Q194). The banner line keeps its place at the top centre of the screen,
//! through [`top_centre_lines`], which Game over shares.

use egui::accesskit::Role;
use egui::{
    Align, Color32, EventFilter, Key, Layout, Modifiers, Rect, Response, RichText, Sense, Stroke,
    StrokeKind, TextStyle, Ui, UiBuilder, Vec2, WidgetInfo,
};
use session::Command;
use session::view::{BanStage, BanView, Banner, MatchView, PhaseView, Place, RevealedBan};
use sim::data::{Category, ProjectileKind, UnitKind, category, pack, packs, unit_stats};
use sim::{Fx, Slot};

use super::battle::warning_sign;
use crate::base::context::{ScreenContext, text};
use crate::base::focus::{Group, GroupAxis, scroll_into_view};
use crate::base::pieces::{
    NUMBER, banner_is_alert, banner_text, clock, fill, match_name, paint_kind_icon, team_swatch,
    thousands,
};
use crate::base::scale::MATCH_BAR_HEIGHT_POINTS;
use crate::base::text::TextEntry;
use crate::base::theme::{
    BODY_POINTS, COLOURS, CONTROL_OUTLINE, CORNER_RADIUS_POINTS, ITEM_SPACING_POINTS,
    PANEL_MARGIN_POINTS, colour, font,
};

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

/// Section 10.4: the heading.
pub const HEADING: TextEntry = TextEntry {
    key: "draft_ban.heading",
    english: "Choose up to 2 kinds to ban",
};

/// A card's tier, and the heading of a row of cards.
pub const TIER: TextEntry = TextEntry {
    key: "draft_ban.tier",
    english: "Tier N",
};

/// Section 10.4, "Choosing": a banned card carries a cross and this word.
pub const BANNED: TextEntry = TextEntry {
    key: "draft_ban.banned",
    english: "BANNED",
};

/// Section 10.4: the count of the local player's picks.
pub const YOUR_BANS: TextEntry = TextEntry {
    key: "draft_ban.your_bans",
    english: "Your bans: N / 2",
};

/// Section 10.4, "Choosing": a third pick is refused with this.
pub const BAN_LIMIT: TextEntry = TextEntry {
    key: "draft_ban.ban_limit",
    english: "You can ban 2",
};

/// Section 10.4: the button that confirms the picks.
pub const CONFIRM: TextEntry = TextEntry {
    key: "draft_ban.confirm",
    english: "Confirm bans",
};

/// The detail line: hit points.
pub const DETAIL_HP: TextEntry = TextEntry {
    key: "draft_ban.detail.hp",
    english: "HP N",
};

/// The detail line: the damage of one attack.
pub const DETAIL_DAMAGE: TextEntry = TextEntry {
    key: "draft_ban.detail.damage",
    english: "Damage N",
};

/// The detail line: the attack range.
pub const DETAIL_RANGE: TextEntry = TextEntry {
    key: "draft_ban.detail.range",
    english: "Range N",
};

/// The detail line: attacks per second.
pub const DETAIL_ATTACKS: TextEntry = TextEntry {
    key: "draft_ban.detail.attacks",
    english: "N attacks per second",
};

/// The detail line: the pack size.
pub const DETAIL_PACK: TextEntry = TextEntry {
    key: "draft_ban.detail.pack",
    english: "Pack of N",
};

/// The detail line: the pack's cost.
pub const DETAIL_COST: TextEntry = TextEntry {
    key: "draft_ban.detail.cost",
    english: "N gold",
};

/// The role: the categories of R8.33, in the order of [`Category`].
pub const CATEGORY_NAMES: [TextEntry; 4] = [
    TextEntry {
        key: "draft_ban.role.frontline",
        english: "Frontline",
    },
    TextEntry {
        key: "draft_ban.role.ranged",
        english: "Ranged",
    },
    TextEntry {
        key: "draft_ban.role.support",
        english: "Support",
    },
    TextEntry {
        key: "draft_ban.role.swarm",
        english: "Swarm",
    },
];

/// The role: a kind whose projectile is "none".
pub const ROLE_MELEE: TextEntry = TextEntry {
    key: "draft_ban.role.melee",
    english: "melee",
};

/// The role: the projectiles' names, in the order bullet, laser, rocket
/// (section 12.1).
pub const PROJECTILE_NAMES: [TextEntry; 3] = [
    TextEntry {
        key: "draft_ban.role.bullet",
        english: "bullet",
    },
    TextEntry {
        key: "draft_ban.role.laser",
        english: "laser",
    },
    TextEntry {
        key: "draft_ban.role.rocket",
        english: "rocket",
    },
];

/// The role: a kind with a splash radius.
pub const ROLE_SPLASH: TextEntry = TextEntry {
    key: "draft_ban.role.splash",
    english: "splash",
};

/// The role: a kind with a barrier.
pub const ROLE_BARRIER: TextEntry = TextEntry {
    key: "draft_ban.role.barrier",
    english: "barrier",
};

/// The role: the Interceptor (R8.7).
pub const ROLE_INTERCEPTS: TextEntry = TextEntry {
    key: "draft_ban.role.intercepts",
    english: "shoots down rockets",
};

/// The names of the kinds of section 12.1, in its order: `KIND_NAMES[n]`
/// names kind n. The other match screens of package 27 use them through
/// [`kind_name`].
pub const KIND_NAMES: [TextEntry; UnitKind::COUNT] = [
    TextEntry {
        key: "draft_ban.kind.striker",
        english: "Striker",
    },
    TextEntry {
        key: "draft_ban.kind.sentinel",
        english: "Sentinel",
    },
    TextEntry {
        key: "draft_ban.kind.ranger",
        english: "Ranger",
    },
    TextEntry {
        key: "draft_ban.kind.scout",
        english: "Scout",
    },
    TextEntry {
        key: "draft_ban.kind.bruiser",
        english: "Bruiser",
    },
    TextEntry {
        key: "draft_ban.kind.artillery",
        english: "Artillery",
    },
    TextEntry {
        key: "draft_ban.kind.chaff",
        english: "Chaff",
    },
    TextEntry {
        key: "draft_ban.kind.sniper",
        english: "Sniper",
    },
    TextEntry {
        key: "draft_ban.kind.skirmisher",
        english: "Skirmisher",
    },
    TextEntry {
        key: "draft_ban.kind.dragoon",
        english: "Dragoon",
    },
    TextEntry {
        key: "draft_ban.kind.berserker",
        english: "Berserker",
    },
    TextEntry {
        key: "draft_ban.kind.shield",
        english: "Shield",
    },
    TextEntry {
        key: "draft_ban.kind.interceptor",
        english: "Interceptor",
    },
];

/// The screen's part of the text table.
pub const TEXT: &[TextEntry] = &[
    HEADING,
    TIER,
    BANNED,
    YOUR_BANS,
    BAN_LIMIT,
    CONFIRM,
    DETAIL_HP,
    DETAIL_DAMAGE,
    DETAIL_RANGE,
    DETAIL_ATTACKS,
    DETAIL_PACK,
    DETAIL_COST,
    CATEGORY_NAMES[0],
    CATEGORY_NAMES[1],
    CATEGORY_NAMES[2],
    CATEGORY_NAMES[3],
    ROLE_MELEE,
    PROJECTILE_NAMES[0],
    PROJECTILE_NAMES[1],
    PROJECTILE_NAMES[2],
    ROLE_SPLASH,
    ROLE_BARRIER,
    ROLE_INTERCEPTS,
    KIND_NAMES[0],
    KIND_NAMES[1],
    KIND_NAMES[2],
    KIND_NAMES[3],
    KIND_NAMES[4],
    KIND_NAMES[5],
    KIND_NAMES[6],
    KIND_NAMES[7],
    KIND_NAMES[8],
    KIND_NAMES[9],
    KIND_NAMES[10],
    KIND_NAMES[11],
    KIND_NAMES[12],
];

/// The name of a kind, as the interface shows it: "Striker".
pub fn kind_name(kind: UnitKind) -> &'static str {
    text(&KIND_NAMES[kind as usize])
}

/// A whole number of the data, as the interface writes it: "2,200". The
/// tables hold whole numbers where the interface shows them; a fraction is
/// cut off.
pub(crate) fn whole(value: Fx) -> String {
    thousands(i64::from(value.raw() >> Fx::FRACTION_BITS))
}

/// A number with a fraction, such as attacks per second: two decimals at
/// most and one at least, "1.0", "1.5", "0.75".
pub(crate) fn decimal(value: Fx) -> String {
    let shown = format!("{:.2}", f64::from(value.raw()) / f64::from(Fx::ONE.raw()));
    match shown.strip_suffix('0') {
        Some(cut) if !cut.ends_with('.') => cut.to_string(),
        _ => shown,
    }
}

/// Section 10.4: the role of a kind, put together from data: its category
/// (R8.33), then "melee" or its projectile's name, then "splash" if it has a
/// splash radius, "barrier" if it has one, and "shoots down rockets" for the
/// Interceptor. "Swarm, melee, splash".
pub fn role(kind: UnitKind) -> String {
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
pub fn detail(kind: UnitKind) -> String {
    let stats = unit_stats(kind);
    let row = pack(kind);
    [
        role(kind),
        fill(&DETAIL_HP, &[(NUMBER, &whole(stats.hp))]),
        fill(&DETAIL_DAMAGE, &[(NUMBER, &whole(stats.damage))]),
        fill(&DETAIL_RANGE, &[(NUMBER, &whole(stats.range))]),
        fill(
            &DETAIL_ATTACKS,
            &[(NUMBER, &decimal(stats.attacks_per_second))],
        ),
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
const CARD_SIZE: Vec2 = egui::vec2(128.0, 96.0);

/// The size of a kind's shape on a card, in points.
const CARD_ICON_POINTS: f32 = 28.0;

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
    top_centre_lines(context.ui, in_match, view.online.banner.as_ref(), &[]);
    let parts = Parts {
        in_match,
        looks: context.looks,
        weight: context.input.settings.interface.team_patterns,
    };
    let commands = &mut context.out.commands;
    egui::ScrollArea::vertical()
        .id_salt("draft_ban")
        .auto_shrink([false, false])
        .show(context.ui, |ui| {
            ui.add_space(ITEM_SPACING_POINTS);
            let shown = ui
                .vertical_centered(|ui| {
                    ui.label(RichText::new(text(&HEADING)).heading());
                    ui.label(
                        RichText::new(clock(u64::from(ban.timer_left_ms)))
                            .heading()
                            .color(colour(COLOURS.accent)),
                    );
                    cards(ui, parts, ban, state)
                })
                .inner;
            if let Some(kind) = state.pending.take() {
                commands.push(Command::ToggleBan(kind));
            }
            ui.add_space(ITEM_SPACING_POINTS);
            ui.scope(|ui| {
                ui.set_max_width(ui.available_width() - PANEL_MARGIN_POINTS);
                footer(ui, ban, shown, state, commands);
            });
        });
}

/// Section 10.1 (Q194): on Draft/ban and Game over, which have no match top
/// bar, the lines at the top centre of the screen: the banner, when the view
/// has one, then `more` (Game over's "NAME wants a rematch", section 10.8),
/// one under the other. The strip is as high as the top bar of the other
/// match screens, also when it is empty, so the line keeps its place and
/// nothing moves when one appears. An alert carries the warning sign and
/// the warning colour (R11.4), as in the top bar.
pub fn top_centre_lines(
    ui: &mut Ui,
    in_match: &MatchView<'_>,
    banner: Option<&Banner>,
    more: &[String],
) {
    let mut lines: Vec<(String, Color32, bool)> = Vec::new();
    if let Some(banner) = banner {
        let alert = banner_is_alert(banner);
        let words = banner_text(banner, |slot| match_name(in_match, slot));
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
        let text_width = ui
            .painter()
            .layout_no_wrap(words.clone(), font(&TextStyle::Body), tint)
            .size()
            .x;
        let sign = if alert {
            BODY_POINTS + ui.spacing().item_spacing.x
        } else {
            0.0
        };
        let width = (text_width + sign).min(strip.width());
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

/// The heading, the timer and the cards in rows by tier, in a list that
/// scrolls where it does not fit. Returns the kind whose detail line shows:
/// the hovered card, else the current one.
fn cards(ui: &mut Ui, parts: Parts<'_, '_>, ban: &BanView<'_>, state: &mut State) -> UnitKind {
    let kinds = card_kinds();
    let choosing = matches!(ban.stage, BanStage::Choosing);
    let mut toggled = None;
    let mut hovered = None;
    let mut rects = vec![Rect::NOTHING; kinds.len()];
    {
        {
            for tier in 1..=3u32 {
                ui.add_space(ITEM_SPACING_POINTS);
                ui.label(
                    RichText::new(fill(&TIER, &[(NUMBER, &tier.to_string())]))
                        .color(colour(COLOURS.muted_text)),
                );
                ui.horizontal_wrapped(|ui| {
                    for (index, kind) in kinds.iter().enumerate() {
                        if pack(*kind).tier != tier {
                            continue;
                        }
                        let facts = card_facts(*kind, ban, choosing);
                        let response = if facts.enabled {
                            let response = state.cards.item(
                                ui,
                                index,
                                kinds.len(),
                                GroupAxis::Horizontal,
                                |ui, sense| card(ui, sense, *kind, &facts, parts),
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
                            let response = card(ui, Sense::hover(), *kind, &facts, parts);
                            scroll_into_view(&response);
                            response
                        };
                        if response.clicked() {
                            toggled = Some(*kind);
                        }
                        if response.hovered() {
                            hovered = Some(*kind);
                        }
                        if let Some(rect) = rects.get_mut(index) {
                            *rect = response.rect;
                        }
                    }
                });
            }
        }
    }
    state.card_rects = rects;
    if let Some(kind) = toggled {
        state.toggle(kind, ban);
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
    fn toggle(&mut self, kind: UnitKind, ban: &BanView<'_>) {
        let limit = usize::try_from(sim::data::rule_constants().bans_per_player).unwrap_or(2);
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

/// What a card shows in the present stage.
fn card_facts<'v>(kind: UnitKind, ban: &BanView<'v>, choosing: bool) -> CardFacts<'v> {
    match ban.stage {
        BanStage::Revealed(revealed) => {
            let by: Vec<&RevealedBan> = revealed.iter().filter(|ban| ban.kind == kind).collect();
            CardFacts {
                banned: !by.is_empty(),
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
    let painter = ui.painter_at(rect.expand(1.0));
    let fill_colour = if response.hovered() && enabled {
        colour(COLOURS.raised).gamma_multiply(1.2)
    } else {
        colour(COLOURS.raised)
    };
    painter.rect_filled(rect, CORNER_RADIUS_POINTS, fill_colour);
    let outline = if banned {
        colour(COLOURS.warning)
    } else {
        colour(CONTROL_OUTLINE)
    };
    painter.rect_stroke(
        rect,
        CORNER_RADIUS_POINTS,
        Stroke::new(1.0, outline),
        StrokeKind::Inside,
    );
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
                    entry_of(parts.in_match, ban.slot),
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

/// The team entry of the player in `slot`.
fn entry_of(in_match: &MatchView<'_>, slot: Slot) -> u8 {
    in_match
        .players
        .iter()
        .find(|player| player.slot == slot)
        .map_or(0, |player| player.colour)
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
    commands: &mut Vec<Command>,
) {
    ui.horizontal_wrapped(|ui| {
        ui.add_space(PANEL_MARGIN_POINTS);
        ui.label(RichText::new(kind_name(kind)).strong());
        ui.label(detail(kind));
    });
    let choosing = matches!(ban.stage, BanStage::Choosing);
    ui.horizontal(|ui| {
        ui.add_space(PANEL_MARGIN_POINTS);
        ui.label(fill(&YOUR_BANS, &[(NUMBER, &ban.picks.len().to_string())]));
        if state.refused && choosing {
            ui.add_space(ITEM_SPACING_POINTS);
            ui.label(RichText::new(text(&BAN_LIMIT)).color(colour(COLOURS.warning)));
        }
    });
    ui.horizontal(|ui| {
        ui.add_space(PANEL_MARGIN_POINTS);
        let confirm = ui.add_enabled(choosing, egui::Button::new(text(&CONFIRM)));
        scroll_into_view(&confirm);
        if confirm.clicked() {
            commands.push(Command::ConfirmBans);
        }
    });
    ui.add_space(ITEM_SPACING_POINTS);
}
