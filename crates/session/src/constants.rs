//! The timers and limits of the match flow and the network (SPECS.md section
//! 12.4, from "Ban phase" on).
//!
//! The simulation never reads these, so they are not in the data tables of
//! `sim`; they live once, here, and the rules and the interface alike read
//! them from this table (CQ12, section 5.5). A test compares the table with
//! section 12.4.

use protocol::hash::{StateDigest, state_digest};
use protocol::message::BattleSpeed;
use sim::BattleState;
use sim::state::write_state_bytes;

/// One table: the rows of section 12.4 from "Ban phase" to "Placement step
/// by keyboard". Times are in milliseconds, the unit of the clock a session
/// is handed (R5.3).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FlowConstants {
    /// Ban phase: 30 s (section 4.2).
    pub ban_phase_ms: u32,
    /// Showing the revealed bans: 2 s (R7.9).
    pub show_bans_ms: u32,
    /// Build phase: 60 s (section 4.2).
    pub build_phase_ms: u32,
    /// Result screen: 4 s, counted from the moment the status is final
    /// (R7.22).
    pub result_screen_ms: u32,
    /// Waiting allowance per player per match: 60 s (R7.14).
    pub waiting_allowance_ms: u32,
    /// Grace before a player counts as late: 5 s (R7.14).
    pub late_grace_ms: u32,
    /// Keep-alive interval: 2 s (section 7.6).
    pub keep_alive_ms: u32,
    /// Joining gives up after: 20 s (section 7.3).
    pub join_timeout_ms: u32,
    /// A new connection must send `Hello` within: 10 s (R7.6).
    pub hello_timeout_ms: u32,
    /// Silence that closes a connection outside a match: 30 s (section 7.6).
    pub silence_timeout_ms: u32,
    /// "Leave match" waits this long for its surrender to come back: 2 s
    /// (R7.21).
    pub leave_surrender_wait_ms: u32,
    /// Battle speeds: 1, 2, 4 (R7.18), slowest first.
    pub battle_speeds: [BattleSpeed; 3],
    /// Chat message length: 200 characters (R7.15).
    pub chat_max_chars: u32,
    /// Chat rate limit: 5 messages per sender (R7.15) ...
    pub chat_rate_messages: u32,
    /// ... in any 10 s.
    pub chat_rate_window_ms: u32,
    /// Display name length: 24 characters (R7.6).
    pub display_name_max_chars: u32,
    /// Placement step by keyboard: 10 world units (section 10.5).
    pub placement_step: u32,
    /// Placement step by keyboard with Shift held: 1 world unit.
    pub placement_step_fine: u32,
}

/// The table of section 12.4, from "Ban phase" on.
pub const FLOW_CONSTANTS: FlowConstants = FlowConstants {
    ban_phase_ms: 30_000,
    show_bans_ms: 2_000,
    build_phase_ms: 60_000,
    result_screen_ms: 4_000,
    waiting_allowance_ms: 60_000,
    late_grace_ms: 5_000,
    keep_alive_ms: 2_000,
    join_timeout_ms: 20_000,
    hello_timeout_ms: 10_000,
    silence_timeout_ms: 30_000,
    leave_surrender_wait_ms: 2_000,
    battle_speeds: [BattleSpeed::X1, BattleSpeed::X2, BattleSpeed::X4],
    chat_max_chars: 200,
    chat_rate_messages: 5,
    chat_rate_window_ms: 10_000,
    display_name_max_chars: 24,
    placement_step: 10,
    placement_step_fine: 1,
};

/// R7.6, sections 7.2 and 10.1: a display name as it is sent and shown:
/// control characters removed, trimmed, cut to 24 characters. An empty name
/// stays empty: the view says how the interface shows it.
pub(crate) fn clean_name(text: &str) -> String {
    let most = usize::try_from(FLOW_CONSTANTS.display_name_max_chars).unwrap_or(usize::MAX);
    let stripped: String = text.chars().filter(|c| !c.is_control()).collect();
    let cut: String = stripped.trim().chars().take(most).collect();
    cut.trim_end().to_string()
}

/// R6.28: a digest is taken after every tick whose new tick count is a
/// multiple of this.
pub(crate) const DIGEST_EVERY_TICKS: u32 = 30;

/// R6.27: the digest of a battle state.
pub(crate) fn digest_of(battle: &BattleState) -> StateDigest {
    let mut bytes = Vec::new();
    write_state_bytes(battle, &mut bytes);
    state_digest(&bytes)
}
