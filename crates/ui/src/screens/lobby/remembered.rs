//! The host's remembered match settings (SPECS.md sections 4.4 and 12.11,
//! A142): between the `[lobby.*]` tables of the settings file and the match
//! settings of `protocol`.

use protocol::message::{
    AiLevel, BANS_PER_PLAYER_CHOICES, BUILD_TIMERS_S, GOLD_PER_ROUND_CHOICES,
    LONGEST_BATTLE_CHOICES_S, MAX_STARTING_LP, MatchSettings, PACKS_PER_ROUND_CHOICES,
    POINTS_TO_WIN_CHOICES, STARTING_GOLD_CHOICES,
};
use session::RememberedSettings;
use settings::{LobbyMode, LobbyTable, LobbyTables};
use sim::LayoutId;

/// The highest `walls` value: wall layout 8 (R16.1).
const WALLS_MAX: u32 = 8;

/// The table of a lobby on `layout`; `None` for a layout no lobby offers.
pub fn lobby_mode(layout: LayoutId) -> Option<LobbyMode> {
    match layout {
        LayoutId::Duel => Some(LobbyMode::Duel),
        LayoutId::Ffa4 => Some(LobbyMode::Ffa),
        LayoutId::Rr8 => Some(LobbyMode::Rr),
        LayoutId::Test8 => None,
    }
}

/// The settings a lobby started a match with, as its table.
pub fn lobby_table(settings: &MatchSettings) -> LobbyTable {
    LobbyTable {
        walls: Some(u32::from(settings.walls)),
        draft_ban: Some(settings.draft_ban),
        build_timer_s: Some(u32::from(settings.build_timer_s)),
        last_player_timer: Some(settings.last_player_timer),
        starting_lp: Some(u32::from(settings.starting_lp)),
        points_to_win: Some(u32::from(settings.points_to_win)),
        bans_per_player: Some(u32::from(settings.bans_per_player)),
        gold_per_round: Some(u32::from(settings.gold_per_round)),
        packs_per_round: Some(u32::from(settings.packs_per_round)),
        longest_battle_s: Some(u32::from(settings.longest_battle_s)),
        starting_gold: Some(u32::from(settings.starting_gold)),
        cards: Some(settings.cards),
    }
}

/// A value of the table when it is one of `choices`, else `start`.
fn one_of<T: Copy + PartialEq + TryFrom<u32>>(value: Option<u32>, choices: &[T], start: T) -> T {
    value
        .and_then(|value| T::try_from(value).ok())
        .filter(|value| choices.contains(value))
        .unwrap_or(start)
}

/// Section 12.11: a table as match settings. A value that is not one of its
/// setting's values takes the value `start` gives it; a walls setting the
/// mode does not allow is made off by `session` when the lobby opens.
pub fn match_settings(table: &LobbyTable, start: MatchSettings) -> MatchSettings {
    let walls = table
        .walls
        .filter(|&walls| walls <= WALLS_MAX)
        .and_then(|walls| u8::try_from(walls).ok())
        .unwrap_or(start.walls);
    let starting_lp = table
        .starting_lp
        .filter(|lp| (1..=u32::from(MAX_STARTING_LP)).contains(lp))
        .and_then(|lp| u16::try_from(lp).ok())
        .unwrap_or(start.starting_lp);
    MatchSettings {
        walls,
        draft_ban: table.draft_ban.unwrap_or(start.draft_ban),
        build_timer_s: one_of(table.build_timer_s, &BUILD_TIMERS_S, start.build_timer_s),
        last_player_timer: table.last_player_timer.unwrap_or(start.last_player_timer),
        starting_lp,
        points_to_win: one_of(
            table.points_to_win,
            &POINTS_TO_WIN_CHOICES,
            start.points_to_win,
        ),
        bans_per_player: one_of(
            table.bans_per_player,
            &BANS_PER_PLAYER_CHOICES,
            start.bans_per_player,
        ),
        gold_per_round: one_of(
            table.gold_per_round,
            &GOLD_PER_ROUND_CHOICES,
            start.gold_per_round,
        ),
        packs_per_round: one_of(
            table.packs_per_round,
            &PACKS_PER_ROUND_CHOICES,
            start.packs_per_round,
        ),
        longest_battle_s: one_of(
            table.longest_battle_s,
            &LONGEST_BATTLE_CHOICES_S,
            start.longest_battle_s,
        ),
        starting_gold: one_of(
            table.starting_gold,
            &STARTING_GOLD_CHOICES,
            start.starting_gold,
        ),
        cards: table.cards.unwrap_or(start.cards),
        // R20.4: there is one way of drawing, which no table holds.
        card_ruleset: start.card_ruleset,
    }
}

/// Section 12.11 (R19.2): the settings file's `ai_level` as the level of a
/// seat.
pub fn seat_level(level: settings::AiLevel) -> AiLevel {
    match level {
        settings::AiLevel::Easy => AiLevel::Easy,
        settings::AiLevel::Medium => AiLevel::Medium,
        settings::AiLevel::Hard => AiLevel::Hard,
    }
}

/// A seat's level as the settings file's `ai_level`; `None` for the random
/// builder, which no lobby offers and the file never holds (R19.1).
pub fn file_level(level: AiLevel) -> Option<settings::AiLevel> {
    match level {
        AiLevel::Easy => Some(settings::AiLevel::Easy),
        AiLevel::Medium => Some(settings::AiLevel::Medium),
        AiLevel::Hard => Some(settings::AiLevel::Hard),
        AiLevel::Random => None,
    }
}

/// Every table of the settings file as the session's remembered settings,
/// with the level a new AI seat starts at.
pub fn remembered_settings(tables: &LobbyTables) -> RememberedSettings {
    let convert = |tables: &[Option<LobbyTable>; 3], start: MatchSettings| {
        tables
            .clone()
            .map(|table| table.map(|table| match_settings(&table, start)))
    };
    RememberedSettings {
        online: convert(&tables.online, MatchSettings::online_start()),
        against_ai: convert(&tables.against_ai, MatchSettings::against_ai_start()),
        ai_level: seat_level(tables.ai_level),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn section_12_11_a_table_gives_back_the_settings_it_was_made_from() {
        let settings = MatchSettings {
            walls: 7,
            draft_ban: true,
            build_timer_s: 0,
            last_player_timer: true,
            starting_lp: 4_321,
            points_to_win: 5_000,
            bans_per_player: 3,
            gold_per_round: 300,
            packs_per_round: 5,
            longest_battle_s: 360,
            starting_gold: 200,
            cards: false,
            card_ruleset: 0,
        };
        assert_eq!(
            match_settings(&lobby_table(&settings), MatchSettings::online_start()),
            settings
        );
    }

    #[test]
    fn section_12_11_a_value_outside_its_setting_takes_its_start() {
        let table = LobbyTable {
            walls: Some(9),
            build_timer_s: Some(45),
            starting_lp: Some(0),
            points_to_win: Some(4_000),
            bans_per_player: Some(4),
            gold_per_round: Some(70_000),
            packs_per_round: Some(1),
            longest_battle_s: Some(100),
            starting_gold: Some(50),
            ..LobbyTable::default()
        };
        assert_eq!(
            match_settings(&table, MatchSettings::against_ai_start()),
            MatchSettings::against_ai_start()
        );
        // R17.13: a table from before the setting has no starting gold, and
        // takes the 100 a lobby starts at; 0 is a value of the setting.
        assert_eq!(
            match_settings(&LobbyTable::default(), MatchSettings::online_start()).starting_gold,
            100
        );
        let none = LobbyTable {
            starting_gold: Some(0),
            ..LobbyTable::default()
        };
        assert_eq!(
            match_settings(&none, MatchSettings::online_start()).starting_gold,
            0
        );
        // R20.1: a table from before the cards has them on, as a lobby
        // starts; the card ruleset is never read from the file.
        let before_cards = match_settings(&LobbyTable::default(), MatchSettings::online_start());
        assert!(before_cards.cards);
        assert_eq!(before_cards.card_ruleset, 0);
        let custom = LobbyTable {
            starting_lp: Some(10_000),
            ..LobbyTable::default()
        };
        assert_eq!(
            match_settings(&custom, MatchSettings::online_start()).starting_lp,
            10_000
        );
    }
}
