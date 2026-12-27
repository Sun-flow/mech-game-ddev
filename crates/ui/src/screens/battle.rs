//! The Battle screen (SPECS.md sections 10.6 and 7.5 to 7.7).
//!
//! `render` draws the world: units, bars, barriers, projectiles and marks
//! (package 28). This screen draws what is text or a control: the top bar
//! with the round and the battle clock, each player's count of living
//! units, the status row with the sync line (only while the debug tools are
//! on, section 10.1, Q203) and the speed control, the card
//! of a hovered or inspected unit, and the damage numbers, which it starts
//! from the simulation's `Hit` events. It reports the arena view, the space
//! between the top bar and the status row.
//!
//! The Round result screen shows the same top bar and unit counts around
//! its panel, through [`top_bar`], [`unit_counts`] and [`report_arena`].

use camera::{Camera, ScreenPoint, ViewRect, WorldPoint, screen_to_world, world_to_screen};
use egui::accesskit::Role;
use egui::{
    Align, Align2, Id, Layout, Order, Pos2, Rect, Response, RichText, Sense, TextStyle, Ui,
    UiBuilder, WidgetInfo,
};
use protocol::event::PairingBoard;
use protocol::message::{BattleSpeed, SeatKind};
use session::view::{BattleView, MatchView, PhaseView, Place, PlayMode, RoundBoard, SyncLine};
use session::{Command, PresentationEvent};
use settings::{Action, Bindings};
use sim::{BattleEvent, BattleState, Fx, Tech, Unit, UnitId, UnitKind};

use crate::base::context::{ScreenContext, text};
use crate::base::controls::paint_tick;
use crate::base::focus::{self, Group, GroupAxis};
use crate::base::pieces::coach;
use crate::base::pieces::{
    BoardTabs, NAME, NUMBER, alert_words, board_tabs, clock, closed_chat_top, copy_of, fill, hp,
    hud_order, kind_name, match_entry, match_name, match_top_bar, raw_sum, small_muted, standings,
    step_boards, team_swatch, text_width, thousands, world_units,
};
use crate::base::scale::{self, MATCH_BAR_HEIGHT_POINTS};
use crate::base::text::{TextEntry, entry, texts};
use crate::base::theme::{
    COLOURS, CONTROL_OUTLINE, CORNER_RADIUS_POINTS, ITEM_SPACING_POINTS, PANEL_MARGIN_POINTS,
    choice_outline, colour, font, outline_stroke, paint_control_box,
};
use crate::screens::build::key_or_unbound;

#[cfg(test)]
pub(crate) mod tests;

/// What the screen keeps from one frame to the next: the damage numbers
/// that are still shown, the unit whose card was asked for by key, and where
/// focus is in the speed control.
#[derive(Debug, Default)]
pub struct State {
    /// The speed buttons, one stop (section 10.1).
    speed: Group,
    /// The unit whose card `battle.inspect_next` or `inspect_previous`
    /// showed, with the camera as it was then.
    inspected: Option<Inspected>,
    /// The unit selected with a click: its card stays until another unit
    /// is clicked, a click lands away from any unit, Escape is pressed or
    /// the unit dies (section 10.6; A124).
    selected: Option<UnitId>,
    /// The damage numbers being shown.
    numbers: Vec<DamageNumber>,
    /// The round and attempt of the battle shown: a new battle starts with
    /// no numbers and no card.
    battle: Option<(u32, u8)>,
    /// A round robin's board tabs (section 16.8).
    tabs: BoardTabs,
    /// The board shown in a round robin: another board starts with no
    /// numbers and no card.
    board: Option<u8>,
}

impl State {
    /// Section 10.17, "Keyboard": the tutorial's coach panel went away
    /// while it had focus, and on this screen focus goes to the speed
    /// control, on the button of the player's own choice.
    pub(crate) fn focus_speed(&mut self) {
        self.speed.focus_current();
    }
}

/// A card asked for by key (section 10.6): it closes on Escape and on any
/// camera movement.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Inspected {
    unit: UnitId,
    camera: CameraMark,
}

/// The camera's targets: when one changes, the camera has moved.
#[derive(Clone, Copy, PartialEq, Debug)]
struct CameraMark {
    focus: (f32, f32),
    view_height: f32,
    rotation: f32,
}

impl CameraMark {
    fn of(camera: &Camera) -> CameraMark {
        CameraMark {
            focus: (camera.focus.target.x, camera.focus.target.y),
            view_height: camera.view_height.target,
            rotation: camera.rotation.target,
        }
    }
}

/// A damage number (section 10.6): the HP one hit removed, above the unit
/// for 0.6 s.
#[derive(Clone, PartialEq, Debug)]
struct DamageNumber {
    /// Where the victim stood, in world units.
    at: WorldPoint,
    /// The victim's radius, in world units: the number stands above it.
    radius: f32,
    /// The words: the HP removed.
    words: String,
    /// When it appeared, on `game`'s clock.
    since_ms: u64,
}

/// Section 10.6: how long a damage number is shown.
pub(crate) const DAMAGE_NUMBER_MS: u64 = 600;

/// How far a damage number rises while it is shown, in points; without
/// reduced motion only (R11.5).
const DAMAGE_NUMBER_RISE_POINTS: f32 = 16.0;

texts! {
    /// The screen's part of the text table.
    pub const TEXT;

    /// Section 10.6: the top bar's round.
    pub(crate) const ROUND: TextEntry = entry("battle.round", "Round N");

    /// Section 10.6: the name beside the battle clock (the mockup's label).
    pub(crate) const BATTLE_CLOCK: TextEntry = entry("battle.clock", "Battle clock");

    /// Section 10.6: a player's count of living units.
    pub(crate) const UNITS: TextEntry = entry("battle.units", "N units");

    /// The count when it is one.
    pub(crate) const ONE_UNIT: TextEntry = entry("battle.one_unit", "1 unit");

    /// Section 7.5: the sync line.
    pub(crate) const IN_SYNC: TextEntry = entry("battle.sync.in_sync", "In sync (tick N)");

    /// Section 7.5: the sync line while another player's digests lag.
    pub(crate) const WAITING_FOR_CHECK: TextEntry = entry(
        "battle.sync.waiting",
        "Waiting for the other player's check",
    );

    /// Section 7.5: the sync line from the first mismatch on.
    pub(crate) const RESULTS_DIFFER: TextEntry = entry("battle.sync.differ", "Results differ");

    /// R7.18: the speed control's name.
    pub(crate) const SPEED: TextEntry = entry("battle.speed", "Speed");

    /// R7.18: the speeds' names, in the order of [`SPEEDS`].
    pub(crate) const SPEED_NAMES: [TextEntry; 3] = [
        entry("battle.speed.x1", "1x"),
        entry("battle.speed.x2", "2x"),
        entry("battle.speed.x4", "4x"),
    ];

    /// R7.18: the player's own choice.
    pub(crate) const YOUR_CHOICE: TextEntry = entry("battle.speed.choice", "Your choice: SPEED.");

    /// R7.18: the speed in use.
    pub(crate) const IN_USE: TextEntry = entry("battle.speed.in_use", "In use: SPEED.");

    /// R7.18: who has chosen the slower speed.
    pub(crate) const CHOSE: TextEntry = entry("battle.speed.chose", "NAME chose SPEED.");

    /// Section 10.6 (Q301): every speed button's tooltip, the keys of
    /// `battle.speed_up` (UP) and `battle.speed_down` (DOWN) in the form of
    /// the Build toolbar's tooltips.
    pub(crate) const SPEED_KEYS: TextEntry =
        entry("battle.speed.keys", "Faster: UP · Slower: DOWN");

    /// Section 10.6: a unit's card, its HP.
    pub(crate) const CARD_HP: TextEntry = entry("battle.card.hp", "HP N of MAX");

    /// Section 10.6: a unit's card, its barrier HP.
    pub(crate) const CARD_BARRIER: TextEntry = entry("battle.card.barrier", "Barrier N of MAX");

    /// Section 10.6: a unit's card, the heading of its statistics.
    pub(crate) const CARD_THIS_ROUND: TextEntry = entry("battle.card.this_round", "This round");

    /// Section 10.6: a unit's card, its statistics this round.
    pub(crate) const CARD_STATISTICS: TextEntry = entry(
        "battle.card.statistics",
        "dealt DEALT · soaked SOAKED · kills KILLS",
    );

    /// Section 10.6: a unit's card, a poisoned unit's status, N its stacks
    /// (A152).
    pub(crate) const CARD_POISON: TextEntry = entry("battle.card.poison", "Poison xN");

    /// Section 10.6: a unit's card, a burning unit's status (A152).
    pub(crate) const CARD_BURNING: TextEntry = entry("battle.card.burning", "Burning");

    /// Section 10.6: a unit's card, a frozen unit's status (A159).
    pub(crate) const CARD_FROZEN: TextEntry = entry("battle.card.frozen", "Frozen");

    /// Section 10.6: a unit's card, the status of a unit on acid (R21.17).
    pub(crate) const CARD_ON_ACID: TextEntry = entry("battle.card.on_acid", "On acid");

    /// Section 10.6: a unit's card, the soul essence of a Summoner whose
    /// owner has Necromancy (R21.16).
    pub(crate) const CARD_ESSENCE: TextEntry =
        entry("battle.card.essence", "Soul essence N / MAX");

    /// Section 10.6: a unit's card, what Soul Link adds to a spawn's HP,
    /// armour and damage, N in percent (R21.19).
    pub(crate) const CARD_SOUL_LINK: TextEntry = entry("battle.card.soul_link", "Soul Link +N%");

    /// Section 10.6 (UI29): a unit's card, nothing can target or harm the
    /// unit (R21.1).
    pub(crate) const CARD_INTANGIBLE: TextEntry = entry("battle.card.intangible", "Intangible");

    /// Section 10.6 (UI29): a unit's card, the unit fell under Undying and
    /// is coming back (R21.6).
    pub(crate) const CARD_REVIVING: TextEntry = entry("battle.card.reviving", "Reviving");

    /// Section 10.6 (UI29): a unit's card, a Scout's stacks of Elusive, N
    /// their number (R21.7).
    pub(crate) const CARD_ELUSIVE: TextEntry = entry("battle.card.elusive", "Elusive xN");

    /// Section 10.6 (UI29): a unit's card, the unit dodges the next hit
    /// aimed at it (R21.7).
    pub(crate) const CARD_SHROUDED: TextEntry = entry("battle.card.shrouded", "Shrouded");

    /// Section 10.6 (UI29): a unit's card, Bulk Up is at work (R21.10).
    pub(crate) const CARD_BULKED_UP: TextEntry = entry("battle.card.bulked_up", "Bulked up");

    /// Section 10.6 (UI29): a unit's card, the unit moves at double speed
    /// after Undying (R21.6).
    pub(crate) const CARD_HASTE: TextEntry = entry("battle.card.haste", "Haste");

    /// Section 10.6 (UI29): a unit's card, its owner has Regeneration for
    /// its kind (R21.11).
    pub(crate) const CARD_REGENERATING: TextEntry =
        entry("battle.card.regenerating", "Regenerating");

    /// Section 10.6: a unit's card, an Interceptor's chance to shoot down
    /// the next rocket it shoots at (R8.7, A186).
    pub(crate) const CARD_INTERCEPTION: TextEntry =
        entry("battle.card.interception", "Interception N%");

    /// Section 10.6 (UI16): a unit's card, its pack's level beside its kind.
    pub(crate) const CARD_LEVEL: TextEntry = entry("battle.card.level", "Lv N");

    /// Section 10.6 (UI16): a unit's card, the line of its pack: the pack's
    /// damage dealt and kills this round so far, and in the match with
    /// this round.
    pub(crate) const CARD_PACK: TextEntry = entry(
        "battle.card.pack",
        "Pack · round: dealt DEALT, kills KILLS · match: dealt TOTAL, kills ALL",
    );
}

/// The placeholder of a speed in a text: "In use: SPEED.".
const SPEED_PLACEHOLDER: &str = "SPEED";

/// The placeholder of a unit's stacks: "Poison xN", "Elusive xN".
const STACKS: &str = "xN";

/// The placeholder of an Interceptor's chance, "Interception N%", and of
/// what Soul Link adds.
const CHANCE: &str = "N%";

/// The placeholder of a maximum: "HP N of MAX".
const MAX: &str = "MAX";

/// The speeds of the control, slowest first (R7.18).
pub(crate) const SPEEDS: [BattleSpeed; 3] = [BattleSpeed::X1, BattleSpeed::X2, BattleSpeed::X4];

// ---------------------------------------------------------------------------
// Numbers.
// ---------------------------------------------------------------------------

/// Section 10.6: the line of a unit's card "naming its statuses when it has
/// any, in this order and separated by " · ": "Poison xN" with N its
/// `poison_stacks` when that is above 0, "Burning" when its `burn_ticks` is
/// above 0, "Frozen" when its `frozen_ticks` is above 0" (A152, A159), "On
/// acid" when its `acid_ticks` is above 0 (R21.17), then the states of the new techs (UI29), "Regenerating" for a unit whose
/// owner has the tech (`regenerates`);
/// `None` for a unit with none of them, whose card has no such line.
pub(crate) fn statuses(unit: &Unit, regenerates: bool) -> Option<String> {
    // The N of "xN" touches a letter, so the whole word is replaced.
    let stacked = |entry, stacks: u8| fill(entry, &[(STACKS, &format!("x{stacks}"))]);
    let plain = |entry| text(entry).to_owned();
    // A reviving unit is intangible too: "Reviving" says both.
    let intangible = unit.is_intangible() && !unit.is_reviving();
    let states = [
        (
            unit.poison_stacks > 0,
            stacked(&CARD_POISON, unit.poison_stacks),
        ),
        (unit.burn_ticks > 0, plain(&CARD_BURNING)),
        (unit.frozen_ticks > 0, plain(&CARD_FROZEN)),
        (unit.is_on_acid(), plain(&CARD_ON_ACID)),
        (intangible, plain(&CARD_INTANGIBLE)),
        (unit.is_reviving(), plain(&CARD_REVIVING)),
        (unit.elusive > 0, stacked(&CARD_ELUSIVE, unit.elusive)),
        (unit.shrouded, plain(&CARD_SHROUDED)),
        (unit.is_bulked_up(), plain(&CARD_BULKED_UP)),
        (unit.haste_ticks > 0, plain(&CARD_HASTE)),
        (regenerates, plain(&CARD_REGENERATING)),
    ];
    let names: Vec<String> = states
        .into_iter()
        .filter_map(|(holds, name)| holds.then_some(name))
        .collect();
    (!names.is_empty()).then(|| names.join(" · "))
}

/// Section 10.6: ""Soul Link +N%" for a spawn whose owner has Soul Link, N
/// being 5 for each other living spawn of its owner and the words left out
/// while there is none" (R21.19).
pub(crate) fn soul_link(battle: &BattleState, unit: &Unit) -> Option<String> {
    let others = battle.soul_link_of(unit).filter(|others| *others > 0)?;
    let share = sim::data::rule_constants().soul_link_per_spawn;
    let percent = format!("{}%", i64::from(others) * 100 * share.n / share.d);
    Some(fill(&CARD_SOUL_LINK, &[(CHANCE, &percent)]))
}

/// Section 10.6: "for a Summoner whose owner has Necromancy the line "Soul
/// essence N / 15" with N its `essence` and 15 the essence of a copy"
/// (R21.16). `None` for any other unit, whose card has no such line.
pub(crate) fn soul_essence(battle: &BattleState, unit: &Unit) -> Option<String> {
    let owner = battle.player(unit.owner)?;
    let collects = unit.kind == UnitKind::Summoner
        && owner.techs[UnitKind::Summoner as usize].has(Tech::Necromancy);
    collects.then(|| {
        let most = sim::data::rule_constants().necromancy_essence;
        fill(
            &CARD_ESSENCE,
            &[
                (NUMBER, &unit.essence.to_string()),
                (MAX, &most.to_string()),
            ],
        )
    })
}

/// Section 10.6: "for an Interceptor the line "Interception N%" with N its
/// chance to shoot down the next rocket it shoots at" (R8.7, A186): 100 at
/// the start of a battle, 20 less for each rocket it has shot down, never
/// under 20. `None` for any other kind, whose card has no such line.
pub(crate) fn interception(unit: &Unit) -> Option<String> {
    (unit.kind == UnitKind::Interceptor).then(|| {
        // The N of "N%" touches the sign, so the whole word is replaced.
        let chance = format!("{}%", unit.interception_chance());
        fill(&CARD_INTERCEPTION, &[(CHANCE, &chance)])
    })
}

/// Section 10.6: the battle clock counts down from the match's longest
/// battle (3:00 to start; A142) in battle time: what is left of
/// `longest_ticks` after `tick` ticks, in milliseconds.
pub(crate) fn battle_clock_ms(tick: u32, longest_ticks: u32) -> u64 {
    let constants = sim::data::rule_constants();
    let left = u64::from(longest_ticks.saturating_sub(tick));
    left * 1000 / u64::from(constants.ticks_per_second.max(1))
}

/// The words of a speed: "2x".
pub(crate) fn speed_words(speed: BattleSpeed) -> String {
    let index = SPEEDS.iter().position(|each| *each == speed).unwrap_or(0);
    text(&SPEED_NAMES[index]).to_string()
}

/// R7.18: the speed one step faster or slower than `speed`, if there is one.
pub(crate) fn step_speed(speed: BattleSpeed, faster: bool) -> Option<BattleSpeed> {
    let index = SPEEDS.iter().position(|each| *each == speed)?;
    let next = if faster {
        index.checked_add(1)?
    } else {
        index.checked_sub(1)?
    };
    SPEEDS.get(next).copied()
}

/// R7.18: the sentence beside the speed buttons: the player's own choice,
/// the speed in use, and, when the two differ, who has chosen the slower
/// speed: "Your choice: 2x. In use: 1x. Halcyon chose 1x."
pub(crate) fn speed_sentence(in_match: &MatchView<'_>, in_use: BattleSpeed) -> String {
    let own = own_speed(in_match);
    let mut words = vec![
        fill(&YOUR_CHOICE, &[(SPEED_PLACEHOLDER, &speed_words(own))]),
        fill(&IN_USE, &[(SPEED_PLACEHOLDER, &speed_words(in_use))]),
    ];
    if own != in_use {
        for player in &in_match.players {
            let counts = player.slot != in_match.local_slot
                && player.kind == SeatKind::Person
                && !player.gone
                && !in_match.is_out(player.slot);
            if counts && player.speed == in_use {
                words.push(fill(
                    &CHOSE,
                    &[
                        (NAME, &match_name(in_match, player.slot)),
                        (SPEED_PLACEHOLDER, &speed_words(in_use)),
                    ],
                ));
            }
        }
    }
    words.join("  ")
}

/// Section 10.6 (Q301): the tooltip of every speed button, naming the keys
/// bound to `battle.speed_up` and `battle.speed_down` at that moment, or
/// "unbound" where one has none: "Faster: ] · Slower: [" with the default
/// keys. The keys step the speed up and down rather than choose one speed
/// each, so the three buttons share it.
pub(crate) fn speed_tooltip(bindings: &Bindings) -> String {
    fill(
        &SPEED_KEYS,
        &[
            ("UP", &key_or_unbound(bindings, Action::BattleSpeedUp)),
            ("DOWN", &key_or_unbound(bindings, Action::BattleSpeedDown)),
        ],
    )
}

/// The local player's chosen speed.
fn own_speed(in_match: &MatchView<'_>) -> BattleSpeed {
    in_match
        .local_player()
        .map_or(BattleSpeed::X1, |player| player.speed)
}

/// Section 7.5: the words of the sync line, and whether it is an alert.
pub(crate) fn sync_words(line: SyncLine) -> (String, bool) {
    match line {
        SyncLine::InSync { tick } => (
            fill(&IN_SYNC, &[(NUMBER, &thousands(i64::from(tick)))]),
            false,
        ),
        SyncLine::WaitingForCheck => (text(&WAITING_FOR_CHECK).to_string(), false),
        SyncLine::ResultsDiffer => (text(&RESULTS_DIFFER).to_string(), true),
    }
}

/// Section 10.6: a count of living units, "8 units".
pub(crate) fn units_words(count: usize) -> String {
    if count == 1 {
        text(&ONE_UNIT).to_string()
    } else {
        fill(&UNITS, &[(NUMBER, &count.to_string())])
    }
}

// ---------------------------------------------------------------------------
// Pieces the Round result screen shares.
// ---------------------------------------------------------------------------

/// The top bar of the Battle and Round result screens: "Round n" and the
/// battle clock at the left (section 10.6), then a round robin's board tabs
/// (section 16.8), the banner and the LP strip of the base. A tab shows its
/// board from the next frame on; [`shown_board`] says which.
pub fn top_bar(
    context: &mut ScreenContext<'_, '_>,
    round: u32,
    attempt: u8,
    tick: u32,
    tabs: &mut BoardTabs,
) {
    let view = context.input.view;
    let looks = context.looks;
    let weight = context.input.settings.interface.team_patterns;
    match_top_bar(context, |ui| {
        let longest = match &view.place {
            Place::Match(in_match) => in_match.state.rules.longest_battle_ticks,
            _ => sim::data::rule_constants().longest_battle_ticks,
        };
        let round_words = fill(&ROUND, &[(NUMBER, &round.to_string())]);
        let time = clock(battle_clock_ms(tick, longest));
        // Where the bar is narrow (the sandbox beside its controls, a large
        // interface scale) the caption gives way first, then "Round n", so
        // the clock itself always shows whole (vs-4).
        let width_of =
            |ui: &egui::Ui, words: &str, style: &TextStyle| text_width(ui, words, font(style));
        let gap = ui.spacing().item_spacing.x;
        let time_width = width_of(ui, &time, &TextStyle::Body);
        let round_width =
            width_of(ui, &round_words, &TextStyle::Body) + ITEM_SPACING_POINTS * 2.0 + gap;
        let caption_width = width_of(ui, text(&BATTLE_CLOCK), &TextStyle::Small) + gap;
        let room = ui.available_width();
        if room >= round_width + time_width {
            ui.add(egui::Label::new(round_words).extend());
            ui.add_space(ITEM_SPACING_POINTS * 2.0);
        }
        if room >= round_width + caption_width + time_width {
            ui.add(egui::Label::new(small_muted(text(&BATTLE_CLOCK))).extend());
        }
        ui.add(egui::Label::new(time).extend());
        if let Place::Match(in_match) = &view.place
            && in_match.round_robin.is_some()
        {
            ui.add_space(ITEM_SPACING_POINTS * 2.0);
            board_tabs(ui, &looks, weight, in_match, round, attempt, tabs);
        }
    });
}

/// The board the Battle or the Result screen shows (section 16.8): the
/// one the view gives ([`MatchView::board_shown`]) for the number a round
/// robin's tabs and `battle.next_board` and `battle.previous_board` chose;
/// in every other mode that is the one battle of the round, which is
/// `own`, the screen's own state read as a board. A round robin's board is
/// reported to `game`, which draws the same board from the same call.
pub fn shown_round_board<'v>(
    context: &mut ScreenContext<'_, '_>,
    in_match: &MatchView<'v>,
    round: u32,
    attempt: u8,
    own: RoundBoard<'v>,
) -> RoundBoard<'v> {
    let chosen = crate::base::pieces::shown_board(context.egui, in_match, round, attempt);
    let board = in_match.board_shown(chosen).unwrap_or(own);
    context.out.board_in_view = board.pair.map(|pair| pair.board);
    board
}

/// The battle the Battle screen shows: that of the board in view
/// ([`shown_round_board`]), with the pair of a round robin's board.
fn shown_battle<'v>(
    context: &mut ScreenContext<'_, '_>,
    in_match: &MatchView<'v>,
    battle: &BattleView<'v>,
) -> (Option<PairingBoard>, BattleView<'v>) {
    let board = shown_round_board(
        context,
        in_match,
        battle.round,
        battle.attempt,
        battle.into(),
    );
    let shown = BattleView {
        battle: board.battle,
        previous_positions: board.previous_positions,
        ..*battle
    };
    (board.pair, shown)
}

/// Reports the arena view, `arena` in points, as the frame's output wants
/// it: in logical pixels (section 10.13).
pub(crate) fn report_arena(context: &mut ScreenContext<'_, '_>, arena: Rect) -> ViewRect {
    let view = scale::view_rect(arena, context.egui.zoom_factor());
    context.out.arena_view = view;
    view
}

/// Section 10.6: at the lower left of the arena view, above the chat lines,
/// each player's swatch, name and count of living units, "8 units". On a
/// round robin's board, `pair`, only the players of that board, the local
/// player first when they are one of them, a copy as "copy of NAME"
/// (section 16.8).
pub fn unit_counts(
    context: &mut ScreenContext<'_, '_>,
    battle: &BattleState,
    arena: Rect,
    pair: Option<PairingBoard>,
) {
    let Place::Match(in_match) = &context.input.view.place else {
        return;
    };
    let lines: Vec<(u8, String, sim::Slot)> = match pair {
        None => hud_order(in_match)
            .into_iter()
            .map(|player| {
                (
                    player.colour,
                    match_name(in_match, player.slot),
                    player.slot,
                )
            })
            .collect(),
        Some(pair) => {
            let mut sides = vec![
                (pair.seat0, match_name(in_match, pair.seat0)),
                (
                    pair.seat1,
                    if pair.copy {
                        copy_of(in_match, pair.seat1)
                    } else {
                        match_name(in_match, pair.seat1)
                    },
                ),
            ];
            if pair.is_turned_for(in_match.local_slot) {
                sides.reverse();
            }
            sides
                .into_iter()
                .map(|(slot, name)| (match_entry(in_match, slot), name, slot))
                .collect()
        }
    };
    let ctx = context.egui.clone();
    // The closed chat lines, which the base draws at the lower left
    // (section 10.11).
    let chat_top = closed_chat_top(&ctx);
    let bottom =
        chat_top.map_or(arena.bottom(), |top| top.min(arena.bottom())) - ITEM_SPACING_POINTS;
    let looks = context.looks;
    let weight = context.input.settings.interface.team_patterns;
    egui::Area::new(Id::unique("battle_unit_counts"))
        .order(Order::Middle)
        .pivot(Align2::LEFT_BOTTOM)
        .fixed_pos(egui::pos2(arena.left() + PANEL_MARGIN_POINTS, bottom))
        .interactable(false)
        .show(&ctx, |ui| {
            egui::Frame::new()
                .fill(colour(COLOURS.panel))
                .inner_margin(egui::Margin::symmetric(8, 4))
                .corner_radius(CORNER_RADIUS_POINTS)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for (entry, name, slot) in &lines {
                            let living = battle
                                .units
                                .iter()
                                .filter(|unit| unit.alive && unit.owner == *slot)
                                .count();
                            team_swatch(ui, &looks, *entry, weight);
                            ui.label(name.as_str());
                            ui.label(
                                RichText::new(units_words(living))
                                    .color(colour(COLOURS.muted_text)),
                            );
                            ui.add_space(ITEM_SPACING_POINTS * 2.0);
                        }
                    });
                });
        });
}

// ---------------------------------------------------------------------------
// The screen.
// ---------------------------------------------------------------------------

/// Shows the screen for one frame: draws it from the frame's input and
/// pushes what the player asks onto the frame's output.
pub fn show(context: &mut ScreenContext<'_, '_>, state: &mut State) {
    let view = context.input.view;
    let Place::Match(in_match) = &view.place else {
        return;
    };
    let PhaseView::Battle(battle) = &in_match.phase else {
        return;
    };
    if context.opened {
        // Section 12.10: the Battle screen opens with no control focused.
        focus::start_on_nothing(context.egui);
    }
    if state.battle != Some((battle.round, battle.attempt)) {
        *state = State {
            speed: state.speed,
            tabs: std::mem::take(&mut state.tabs),
            battle: Some((battle.round, battle.attempt)),
            ..State::default()
        };
    }

    // Section 16.8: Page Down and Page Up step through a round robin's
    // boards, a tab shows its board.
    step_boards(context, in_match, battle.round, battle.attempt);
    top_bar(
        context,
        battle.round,
        battle.attempt,
        battle.battle.tick,
        &mut state.tabs,
    );
    let (pair, shown) = shown_battle(context, in_match, battle);
    let board = pair.map(|pair| pair.board);
    if state.board != board {
        state.board = board;
        state.selected = None;
        state.inspected = None;
        state.numbers.clear();
    }
    let battle = &shown;
    // The presentation events are those of the session's own board in view
    // (section 16.8): another board shows no damage numbers.
    let own_events = in_match.events_are_of(pair.as_ref());
    let area = context.ui.available_rect_before_wrap();
    let status_top = (area.bottom() - MATCH_BAR_HEIGHT_POINTS).max(area.top());
    let arena = Rect::from_min_max(area.min, egui::pos2(area.right(), status_top));
    let status = Rect::from_min_max(egui::pos2(area.left(), status_top), area.max);
    let arena_view = report_arena(context, arena);

    status_row(context, in_match, battle, status, state);
    unit_counts(context, battle.battle, arena, pair);
    let _ = standings(context, arena, false, None);
    let world = World {
        camera: context.input.camera,
        view: arena_view,
        zoom: context.egui.zoom_factor(),
        battle,
        pair,
    };
    select(context, &world, arena, state);
    inspect(context, &world, state);
    if own_events {
        damage_numbers(context, &world, arena, state);
    }
    let hovered = hovered_unit(context, &world, arena);
    let carded = hovered
        .or_else(|| state.inspected.map(|inspected| inspected.unit))
        .filter(|&id| Some(id) != state.selected);
    if let Some(unit) = state.selected.and_then(|id| battle.battle.unit(id)) {
        // Section 10.6 (A128): its range circle, which `render` draws.
        context.out.world.carded_units.push(unit.id);
        unit_card(
            context,
            in_match,
            &world,
            arena,
            unit,
            "battle_selected_card",
        );
    }
    if let Some(unit) = carded.and_then(|id| battle.battle.unit(id)) {
        context.out.world.carded_units.push(unit.id);
        unit_card(context, in_match, &world, arena, unit, "battle_unit_card");
    }
    context.ui.advance_cursor_after_rect(area);
}

/// The status row: the sync line at the left, the speed control at the
/// right (section 10.6), one line high (section 10.1).
fn status_row(
    context: &mut ScreenContext<'_, '_>,
    in_match: &MatchView<'_>,
    battle: &BattleView<'_>,
    rect: Rect,
    state: &mut State,
) {
    context
        .ui
        .painter()
        .rect_filled(rect, 0, colour(COLOURS.panel));
    // Section 7.5 with 10.1 (Q203): the sync line shows online, and only
    // while the debug tools are on.
    let sync = match in_match.mode {
        PlayMode::Online if context.input.app.debug_tools => context.input.view.online.sync,
        PlayMode::Online | PlayMode::AgainstAi | PlayMode::Replay | PlayMode::Sandbox => None,
    };
    let with_speed = in_match.mode != PlayMode::Sandbox;
    let own = own_speed(in_match);
    for action in context.input.actions {
        let faster = match action {
            Action::BattleSpeedUp => true,
            Action::BattleSpeedDown => false,
            _ => continue,
        };
        if let Some(speed) = step_speed(own, faster).filter(|_| with_speed) {
            context.out.commands.push(Command::SetSpeed(speed));
        }
    }
    let sentence = speed_sentence(in_match, battle.speed_in_use);
    let tooltip = speed_tooltip(&context.input.settings.controls.bindings);
    let commands = &mut context.out.commands;
    context.ui.scope_builder(
        UiBuilder::new()
            .max_rect(rect.shrink2(egui::vec2(PANEL_MARGIN_POINTS, 0.0)))
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.set_clip_rect(rect);
            if let Some(line) = sync {
                let (words, alert) = sync_words(line);
                if alert {
                    alert_words(ui, &words);
                } else {
                    ui.label(words);
                }
            }
            if !with_speed {
                return;
            }
            let label = text(&SPEED);
            let body = font(&TextStyle::Body);
            let width_of = |ui: &Ui, words: &str| text_width(ui, words, body.clone());
            let spacing = ui.spacing().item_spacing.x;
            let block = width_of(ui, label)
                + 3.0 * (SPEED_BUTTON.x + spacing)
                + width_of(ui, &sentence)
                + 2.0 * spacing;
            let room = ui.available_width() - block;
            if room > 0.0 {
                ui.add_space(room);
            }
            ui.label(label);
            if !ui.memory(|memory| {
                memory
                    .focused()
                    .is_some_and(|id| SPEEDS.iter().any(|s| id == speed_id(*s)))
            }) {
                let chosen = SPEEDS.iter().position(|speed| *speed == own).unwrap_or(0);
                state.speed.set_current(chosen);
            }
            for (index, speed) in SPEEDS.iter().enumerate() {
                let response = state.speed.item(
                    ui,
                    index,
                    SPEEDS.len(),
                    GroupAxis::Horizontal,
                    |ui, sense| speed_button(ui, sense, *speed, *speed == own),
                );
                // Section 10.6 (Q301): on hover, and while it has focus
                // (W7), the keys that step the speed.
                let response = focus::tooltip(response, &tooltip);
                if response.clicked() && *speed != own {
                    commands.push(Command::SetSpeed(*speed));
                }
            }
            ui.add(egui::Label::new(sentence.as_str()).truncate());
        },
    );
}

/// The size of a speed button, in points.
const SPEED_BUTTON: egui::Vec2 = egui::vec2(44.0, 28.0);

/// The id of a speed button.
fn speed_id(speed: BattleSpeed) -> Id {
    Id::unique(("battle_speed", speed as u8))
}

/// One speed button. The player's own choice has a heavier frame and a
/// tick (R11.4: not by colour alone).
fn speed_button(ui: &mut Ui, sense: Sense, speed: BattleSpeed, chosen: bool) -> Response {
    let (rect, _) = ui.allocate_exact_size(SPEED_BUTTON, Sense::hover());
    let response = ui.interact(rect, speed_id(speed), sense);
    let words = speed_words(speed);
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, chosen, &words));
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        paint_control_box(
            painter,
            rect,
            colour(COLOURS.raised),
            choice_outline(chosen, response.hovered()),
        );
        let centre = if chosen {
            rect.center() + egui::vec2(6.0, 0.0)
        } else {
            rect.center()
        };
        painter.text(
            centre,
            Align2::CENTER_CENTER,
            &words,
            font(&TextStyle::Body),
            colour(COLOURS.text),
        );
        if chosen {
            // The tick of section 10.1 (Q294), its ink 8 points wide.
            let mark = Rect::from_center_size(
                egui::pos2(rect.left() + 11.0, rect.center().y),
                egui::Vec2::splat(12.0),
            );
            paint_tick(painter, mark, colour(COLOURS.success));
        }
    }
    response
}

/// What a frame needs to place things in the world on the screen.
struct World<'w, 'v> {
    camera: &'w Camera,
    /// The arena view, in logical pixels.
    view: ViewRect,
    /// Logical pixels per point.
    zoom: f32,
    battle: &'w BattleView<'v>,
    /// The round robin's board shown, whose copy is named "copy of NAME"
    /// (section 16.8); `None` in every other mode.
    pair: Option<PairingBoard>,
}

impl World<'_, '_> {
    /// Where a unit is drawn this frame: between its place one tick before
    /// and its place now, by the fraction of the tick that has passed
    /// (section 6.8).
    fn unit_at(&self, unit: &Unit) -> WorldPoint {
        let now = (world_units(unit.pos.x), world_units(unit.pos.y));
        let before = self
            .battle
            .previous_positions
            .binary_search_by_key(&unit.id, |(id, _)| *id)
            .ok()
            .and_then(|index| self.battle.previous_positions.get(index))
            .map_or(now, |(_, pos)| (world_units(pos.x), world_units(pos.y)));
        let fraction = self.battle.tick_fraction;
        let t = if fraction.denominator == 0 {
            1.0
        } else {
            (fraction.numerator as f32 / fraction.denominator as f32).clamp(0.0, 1.0)
        };
        WorldPoint {
            x: before.0 + (now.0 - before.0) * t,
            y: before.1 + (now.1 - before.1) * t,
        }
    }

    /// A world point on the screen, in points.
    fn to_points(&self, at: WorldPoint) -> Pos2 {
        let screen = world_to_screen(self.camera, self.view, at);
        egui::pos2(screen.x / self.zoom, screen.y / self.zoom)
    }

    /// A screen point, in points, in the world.
    fn to_world(&self, at: Pos2) -> WorldPoint {
        screen_to_world(
            self.camera,
            self.view,
            ScreenPoint {
                x: at.x * self.zoom,
                y: at.y * self.zoom,
            },
        )
    }

    /// Points per world unit at the camera's current zoom.
    fn points_per_unit(&self) -> f32 {
        let height = self.camera.view_height.current;
        if height > 0.0 {
            self.view.height / height / self.zoom
        } else {
            0.0
        }
    }

    /// A unit's radius, in world units.
    fn radius(&self, unit: &Unit) -> f32 {
        world_units(self.battle.battle.radius_of(unit))
    }

    /// The living units, in ID order.
    fn living(&self) -> impl Iterator<Item = &Unit> {
        self.battle.battle.units.iter().filter(|unit| unit.alive)
    }
}

/// Section 10.6: the living unit under the pointer, when the pointer is over
/// the arena view and nothing drawn over it: the one whose centre is
/// nearest, the lower ID on a tie.
fn hovered_unit(
    context: &ScreenContext<'_, '_>,
    world: &World<'_, '_>,
    arena: Rect,
) -> Option<UnitId> {
    let pointer = context.egui.pointer_hover_pos()?;
    unit_under(context.egui, world, arena, pointer)
}

/// Section 10.6 (A124): a click on the arena view, where nothing is drawn
/// over it, selects the living unit under the pointer, or clears the
/// selection when there is none; Escape and the unit's death clear it too.
fn select(
    context: &mut ScreenContext<'_, '_>,
    world: &World<'_, '_>,
    arena: Rect,
    state: &mut State,
) {
    if state
        .selected
        .is_some_and(|id| !world.battle.battle.unit(id).is_some_and(|unit| unit.alive))
    {
        state.selected = None;
    }
    if state.selected.is_some() && focus::take_escape(context.egui) {
        state.selected = None;
    }
    let ctx = context.egui;
    let click = ctx.input(|input| {
        input
            .pointer
            .primary_clicked()
            .then(|| input.pointer.interact_pos())
            .flatten()
    });
    let Some(at) = click.filter(|at| arena.contains(*at)) else {
        return;
    };
    if ctx
        .layer_id_at(at)
        .is_some_and(|layer| layer.order != Order::Background)
        || coach::covers(ctx, at)
    {
        // The click is of what is drawn there: a card, the chat panel, or
        // the tutorial's coach panel (section 10.17).
        return;
    }
    state.selected = unit_under(ctx, world, arena, at);
}

/// The living unit under `pointer` on the arena view, when nothing is drawn
/// over that point: the one whose centre is nearest, the lower ID on a tie.
fn unit_under(
    ctx: &egui::Context,
    world: &World<'_, '_>,
    arena: Rect,
    pointer: Pos2,
) -> Option<UnitId> {
    if !arena.contains(pointer) {
        return None;
    }
    let on_top = ctx.layer_id_at(pointer);
    if on_top.is_some_and(|layer| layer.order != Order::Background) || coach::covers(ctx, pointer) {
        return None;
    }
    let at = world.to_world(pointer);
    world
        .living()
        .filter_map(|unit| {
            let pos = world.unit_at(unit);
            let distance = (pos.x - at.x).hypot(pos.y - at.y);
            (distance <= world.radius(unit)).then_some((distance, unit.id))
        })
        .min_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(_, id)| id)
}

/// Section 10.6: `battle.inspect_next` and `battle.inspect_previous`. The
/// first press shows the card of the living unit nearest the centre of the
/// view (the lower ID on a tie); further presses step through the living
/// units inside the view in the order of their IDs. Escape or any camera
/// movement closes the card, and so does the unit's death.
fn inspect(context: &mut ScreenContext<'_, '_>, world: &World<'_, '_>, state: &mut State) {
    let mark = CameraMark::of(world.camera);
    if let Some(inspected) = state.inspected {
        let alive = world
            .battle
            .battle
            .unit(inspected.unit)
            .is_some_and(|unit| unit.alive);
        if inspected.camera != mark || !alive {
            state.inspected = None;
        } else if focus::take_escape(context.egui) {
            state.inspected = None;
            return;
        }
    }
    for action in context.input.actions {
        let forward = match action {
            Action::BattleInspectNext => true,
            Action::BattleInspectPrevious => false,
            _ => continue,
        };
        let next = match state.inspected {
            None => nearest_to_centre(world),
            Some(inspected) => step_in_view(world, inspected.unit, forward),
        };
        state.inspected = next.map(|unit| Inspected { unit, camera: mark });
    }
}

/// The living unit nearest the centre of the view, the lower ID on a tie.
fn nearest_to_centre(world: &World<'_, '_>) -> Option<UnitId> {
    let centre = world.camera.focus.current;
    world
        .living()
        .map(|unit| {
            let pos = world.unit_at(unit);
            ((pos.x - centre.x).hypot(pos.y - centre.y), unit.id)
        })
        .min_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(_, id)| id)
}

/// The next (or previous) living unit inside the view after `from`, in ID
/// order, going round at the end.
fn step_in_view(world: &World<'_, '_>, from: UnitId, forward: bool) -> Option<UnitId> {
    let view = Rect::from_min_size(
        egui::pos2(world.view.x, world.view.y),
        egui::vec2(world.view.width, world.view.height),
    );
    let inside: Vec<UnitId> = world
        .living()
        .filter(|unit| {
            let screen = world_to_screen(world.camera, world.view, world.unit_at(unit));
            view.contains(egui::pos2(screen.x, screen.y))
        })
        .map(|unit| unit.id)
        .collect();
    if forward {
        inside
            .iter()
            .find(|id| **id > from)
            .or(inside.first())
            .copied()
    } else {
        inside
            .iter()
            .rev()
            .find(|id| **id < from)
            .or(inside.last())
            .copied()
    }
}

/// Section 10.6: with the Damage numbers setting on, the HP each hit removed
/// as a number above the unit for 0.6 s, from the simulation's `Hit` events;
/// with reduced motion they appear and disappear without moving or fading.
fn damage_numbers(
    context: &mut ScreenContext<'_, '_>,
    world: &World<'_, '_>,
    arena: Rect,
    state: &mut State,
) {
    let interface = &context.input.settings.interface;
    let now = context.input.now_ms;
    if !interface.damage_numbers {
        state.numbers.clear();
        return;
    }
    for event in context.input.events {
        let PresentationEvent::Battle(BattleEvent::Hit {
            victim,
            removed,
            pos,
            ..
        }) = event
        else {
            continue;
        };
        if *removed <= Fx::ZERO {
            continue;
        }
        let radius = world
            .battle
            .battle
            .unit(*victim)
            .map_or(0.0, |unit| world.radius(unit));
        state.numbers.push(DamageNumber {
            at: WorldPoint {
                x: world_units(pos.x),
                y: world_units(pos.y),
            },
            radius,
            words: hp(*removed),
            since_ms: now,
        });
    }
    state
        .numbers
        .retain(|number| now.saturating_sub(number.since_ms) < DAMAGE_NUMBER_MS);
    if state.numbers.is_empty() {
        return;
    }
    let reduced = interface.reduced_motion;
    let painter = context
        .egui
        .layer_painter(egui::LayerId::new(
            Order::Middle,
            Id::unique("battle_damage_numbers"),
        ))
        .with_clip_rect(arena);
    let scale = world.points_per_unit();
    for number in &state.numbers {
        let (rise, alpha) = number_motion(now.saturating_sub(number.since_ms), reduced);
        let at = world.to_points(number.at)
            - egui::vec2(
                0.0,
                number.radius * scale + ITEM_SPACING_POINTS / 2.0 + rise,
            );
        painter.text(
            at,
            Align2::CENTER_BOTTOM,
            &number.words,
            font(&TextStyle::Body),
            colour(COLOURS.text).gamma_multiply(alpha),
        );
    }
    if !reduced {
        context.egui.request_repaint();
    }
}

/// How far a damage number has risen, in points, and how opaque it is,
/// `age_ms` after it appeared. With reduced motion it neither moves nor
/// fades (section 10.6, R11.5).
pub(crate) fn number_motion(age_ms: u64, reduced_motion: bool) -> (f32, f32) {
    if reduced_motion {
        return (0.0, 1.0);
    }
    let age = (age_ms.min(DAMAGE_NUMBER_MS) as f32) / DAMAGE_NUMBER_MS as f32;
    (DAMAGE_NUMBER_RISE_POINTS * age, 1.0 - age)
}

/// Section 10.6 (UI16): the damage dealt (a raw `Fx` sum) and the kills of
/// the pack `pack` in `battle` so far, summed over its units, dead or
/// alive, and those a Scavenge or a Chaff Bay spawned for it.
pub(crate) fn pack_this_round(battle: &sim::BattleState, pack: sim::PackId) -> (i64, u32) {
    battle
        .units
        .iter()
        .filter(|unit| unit.pack_id == pack)
        .fold((0_i64, 0_u32), |(dealt, kills), unit| {
            (
                dealt.saturating_add(unit.damage_dealt),
                kills.saturating_add(unit.kills),
            )
        })
}

/// Section 10.6: the card of a unit: its kind, its pack's level, HP of
/// maximum, barrier HP if it has a barrier, the owner's swatch and name,
/// its damage dealt, soaked and kills this round, and a line with its
/// pack's damage and kills for this round and for the match (UI16). It
/// stands beside the unit, inside the arena view.
fn unit_card(
    context: &mut ScreenContext<'_, '_>,
    in_match: &MatchView<'_>,
    world: &World<'_, '_>,
    arena: Rect,
    unit: &Unit,
    salt: &'static str,
) {
    let battle = world.battle.battle;
    let (max_hp, whole_barrier_hp) = (battle.max_hp_of(unit), battle.barrier_hp_of(unit));
    let regenerates = (world.battle.battle.player(unit.owner))
        // Nobody owns a tech for the Thrall (R21.13).
        .and_then(|owner| owner.techs.get(unit.kind as usize))
        .is_some_and(|levels| levels.has(Tech::Regeneration));
    let at = world.to_points(world.unit_at(unit))
        + egui::vec2(
            world.radius(unit) * world.points_per_unit() + ITEM_SPACING_POINTS * 2.0,
            0.0,
        );
    let entry = match_entry(in_match, unit.owner);
    let owner = match world.pair {
        Some(pair) if pair.has_copy_of(unit.owner) => copy_of(in_match, unit.owner),
        _ => match_name(in_match, unit.owner),
    };
    // The pack's damage and kills: this round's battle so far, and the
    // match's, which the match state holds up to the round before.
    let (round_dealt, round_kills) = pack_this_round(world.battle.battle, unit.pack_id);
    let before = in_match
        .state
        .pack_totals
        .iter()
        .find(|totals| totals.pack == unit.pack_id)
        .map(|totals| totals.whole_match)
        .unwrap_or_default();
    let match_dealt = before.damage_dealt.saturating_add(round_dealt);
    let match_kills = before.kills.saturating_add(round_kills);
    let looks = context.looks;
    let weight = context.input.settings.interface.team_patterns;
    let ctx = context.egui.clone();
    egui::Area::new(Id::unique(salt))
        .order(Order::Foreground)
        .pivot(Align2::LEFT_CENTER)
        .fixed_pos(at)
        .constrain_to(arena)
        .interactable(false)
        .show(&ctx, |ui| {
            egui::Frame::new()
                .fill(colour(COLOURS.panel))
                .stroke(outline_stroke(CONTROL_OUTLINE))
                .inner_margin(egui::Margin::same(ITEM_SPACING_POINTS as i8))
                .corner_radius(CORNER_RADIUS_POINTS)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(kind_name(unit.kind)).strong());
                        ui.label(fill(&CARD_LEVEL, &[(NUMBER, &unit.level.to_string())]));
                        ui.add_space(ITEM_SPACING_POINTS);
                        team_swatch(ui, &looks, entry, weight);
                        ui.label(owner);
                    });
                    ui.horizontal(|ui| {
                        ui.label(fill(
                            &CARD_HP,
                            &[(NUMBER, &hp(unit.hp)), (MAX, &hp(max_hp))],
                        ));
                        if whole_barrier_hp > Fx::ZERO {
                            ui.add_space(ITEM_SPACING_POINTS);
                            ui.label(fill(
                                &CARD_BARRIER,
                                &[(NUMBER, &hp(unit.barrier_hp)), (MAX, &hp(whole_barrier_hp))],
                            ));
                        }
                    });
                    let link = soul_link(world.battle.battle, unit);
                    let states: Vec<String> = statuses(unit, regenerates)
                        .into_iter()
                        .chain(link)
                        .collect();
                    if !states.is_empty() {
                        ui.label(states.join(" · "));
                    }
                    if let Some(essence) = soul_essence(world.battle.battle, unit) {
                        ui.label(essence);
                    }
                    if let Some(interception) = interception(unit) {
                        ui.label(interception);
                    }
                    ui.label(small_muted(text(&CARD_THIS_ROUND)));
                    ui.label(fill(
                        &CARD_STATISTICS,
                        &[
                            ("DEALT", &raw_sum(unit.damage_dealt)),
                            ("SOAKED", &raw_sum(unit.damage_soaked)),
                            ("KILLS", &thousands(i64::from(unit.kills))),
                        ],
                    ));
                    // One line: the card grows wider instead of wrapping it.
                    ui.add(
                        egui::Label::new(fill(
                            &CARD_PACK,
                            &[
                                ("DEALT", &raw_sum(round_dealt)),
                                ("KILLS", &thousands(i64::from(round_kills))),
                                ("TOTAL", &raw_sum(match_dealt)),
                                ("ALL", &thousands(i64::from(match_kills))),
                            ],
                        ))
                        .wrap_mode(egui::TextWrapMode::Extend),
                    );
                });
        });
}
