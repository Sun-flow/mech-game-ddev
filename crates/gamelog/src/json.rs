//! The JSON form of game events and mismatch reports (SPECS.md sections
//! 13.2 and 13.4). The types are plain data in `protocol`; their JSON form
//! lives here, in the crate that writes the files and may use the JSON
//! library (section 5.1).

use protocol::event::{
    ConnectionLostReason, DisplayModeName, DisplayOutcome, EventSeat, JoinFailure, LpChange,
    MatchEndReason, Os, PairingBoard, PhaseName, Placing, PlanInvalidReason, PlayerCount,
    PointsChange, SettingsResetReason,
};
use protocol::feedback::Severity;
use protocol::hash::{from_hex, to_hex};
use protocol::match_file::{AttemptStatus, MatchOutcome, OutReason};
use protocol::message::MAX_BOARD;
use protocol::message::{BattleSpeed, SeatKind};
use protocol::report::{EntityHash, ReportDigest, ReportTick};
use protocol::{
    EventContext, EventKind, GameEvent, MatchId, MismatchReport, PathKind, StateDigest,
};
use serde_json::{Map, Value, json};
use sim::{
    Fx, PlannedPack, PlannedTech, RoundOutcome, RoundPlan, Slot, TeamId, Tech, UnitId, UnitKind,
};

/// Section 13.2: the event as one JSON object without `t` and `instance`:
/// `ev`, then `match`, `round`, `attempt` and `tick` where the context has
/// them, then the event's own fields. A digest is 32 hexadecimal digits, a
/// commitment 64, a seed 16; a unit kind is its lower-case name and a tech
/// its identifier; positions are numbers in world units; a value that does
/// not apply is `null`.
pub fn event_to_json(event: &GameEvent) -> Map<String, Value> {
    let mut object = Map::new();
    object.insert("ev".into(), json!(event.kind.name()));
    insert_context(&mut object, &event.context);
    if let Value::Object(fields) = event_fields(&event.kind) {
        object.extend(fields);
    }
    object
}

/// The context fields that the context has.
fn insert_context(object: &mut Map<String, Value>, context: &EventContext) {
    if let Some(match_id) = &context.match_id {
        object.insert("match".into(), json!(to_hex(&match_id.0)));
    }
    if let Some(round) = context.round {
        object.insert("round".into(), json!(round));
    }
    if let Some(attempt) = context.attempt {
        object.insert("attempt".into(), json!(attempt));
    }
    if let Some(tick) = context.tick {
        object.insert("tick".into(), json!(tick));
    }
}

/// The event's own fields, as an object; an empty one for an event that has
/// none.
fn event_fields(kind: &EventKind) -> Value {
    match kind {
        EventKind::AppStarted {
            version,
            protocol,
            os,
        } => json!({"version": version, "protocol": protocol, "os": os_name(*os)}),
        EventKind::SettingsReset { reason } => json!({"reason": settings_reset_name(*reason)}),
        EventKind::DisplayChanged {
            mode,
            width,
            height,
            outcome,
        } => json!({
            "mode": display_mode_name(*mode),
            "width": width,
            "height": height,
            "outcome": display_outcome_name(*outcome),
        }),
        EventKind::SessionHosted | EventKind::JoinAttempt => json!({}),
        EventKind::JoinFailed { reason } => json!({"reason": join_failure_name(*reason)}),
        EventKind::ConnectionOpened { player, path }
        | EventKind::ConnectionPathChanged { player, path } => {
            json!({"player": optional_slot(*player), "path": path_name(*path)})
        }
        EventKind::ConnectionLost { player, reason } => json!({
            "player": optional_slot(*player),
            "reason": connection_lost_name(*reason),
        }),
        EventKind::PlayerLate {
            player,
            late,
            allowance_ms,
        } => json!({"player": player.0, "late": late, "allowance_ms": allowance_ms}),
        EventKind::ProtocolError { player, detail } => {
            json!({"player": optional_slot(*player), "detail": detail})
        }
        EventKind::MatchStarted {
            layout,
            walls,
            walls_in_use,
            draft_ban,
            seats,
        } => json!({
            "layout": layout,
            "walls": walls,
            "walls_in_use": walls_in_use,
            "draft_ban": draft_ban,
            "seats": seats.iter().map(seat_json).collect::<Vec<_>>(),
        }),
        EventKind::PhaseStarted { phase } => json!({"phase": phase_name(*phase)}),
        EventKind::PlanCommitted { player, commitment } => {
            json!({"player": player.0, "commitment": to_hex(&commitment.0)})
        }
        EventKind::PlanRevealed {
            player,
            plan,
            gold_after,
        } => plan_revealed_fields(*player, plan, *gold_after),
        EventKind::PlanInvalid {
            player,
            reason,
            index,
        } => json!({
            "player": player.0,
            "reason": plan_invalid_name(*reason),
            "index": index,
        }),
        EventKind::BansRevealed { banned } => json!({
            "banned": banned.iter().map(|kind| kind_name(*kind)).collect::<Vec<_>>(),
        }),
        EventKind::Pairings { boards } => json!({
            "boards": boards.iter().map(pairing_json).collect::<Vec<_>>(),
        }),
        EventKind::BattleStarted {
            board,
            seed,
            units,
            digest,
        } => json!({
            "board": board,
            "seed": seed_hex(*seed),
            "units": player_counts(units),
            "digest": digest_hex(digest),
        }),
        EventKind::DigestSent {
            board,
            last,
            digest,
        } => json!({"board": board, "last": last, "digest": digest_hex(digest)}),
        EventKind::DigestReceived {
            board,
            player,
            last,
            digest,
            same,
        } => json!({
            "board": board,
            "player": player.0,
            "last": last,
            "digest": digest_hex(digest),
            "same": same,
        }),
        EventKind::BattleEnded {
            board,
            survivors,
            digest,
        } => json!({
            "board": board,
            "survivors": player_counts(survivors),
            "digest": digest_hex(digest),
        }),
        EventKind::RoundResult {
            board,
            outcome,
            winner_team,
            lp,
            status,
            points,
        } => json!({
            "board": board,
            "outcome": round_outcome_name(*outcome),
            "winner_team": optional_team(*winner_team),
            "lp": lp.iter().map(lp_json).collect::<Vec<_>>(),
            "status": attempt_status_name(*status),
            "points": points
                .as_ref()
                .map(|points| points.iter().map(points_json).collect::<Vec<_>>()),
        }),
        EventKind::Mismatch { board, report } => json!({"board": board, "report": report}),
        EventKind::SpeedChanged {
            player,
            speed,
            in_use,
        } => json!({
            "player": player.0,
            "speed": speed_multiplier(*speed),
            "in_use": speed_multiplier(*in_use),
        }),
        EventKind::Surrender { player } => json!({"player": player.0}),
        EventKind::Forfeit { player, reason } => {
            json!({"player": player.0, "reason": out_reason_name(*reason)})
        }
        EventKind::Rematch { player, wanted } => json!({"player": player.0, "wanted": wanted}),
        EventKind::MatchEnded {
            outcome,
            winner_team,
            reason,
            rounds,
            placings,
        } => json!({
            "outcome": match_outcome_name(*outcome),
            "winner_team": optional_team(*winner_team),
            "reason": match_end_name(*reason),
            "rounds": rounds,
            "placings": placings.iter().map(placing_json).collect::<Vec<_>>(),
        }),
        EventKind::MatchFileSaved { file } => json!({"file": file}),
        EventKind::FeedbackSaved {
            file,
            kind,
            severity,
            screen,
            attachments,
        } => json!({
            "file": file,
            "kind": kind.code(),
            "severity": severity.map(Severity::code),
            "screen": screen.code(),
            "attachments": attachments,
        }),
        EventKind::UncleanExit { started } => json!({"started": started}),
        EventKind::UnitDied { unit, kind, killer } => json!({
            "unit": unit.0,
            "kind": kind_name(*kind),
            "killer": optional_unit(*killer),
        }),
        EventKind::UnitSpawned { unit, kind } => {
            json!({"unit": unit.0, "kind": kind_name(*kind)})
        }
        EventKind::BarrierBroken { unit } | EventKind::RocketIntercepted { unit } => {
            json!({"unit": unit.0})
        }
    }
}

fn plan_revealed_fields(player: Slot, plan: &RoundPlan, gold_after: u32) -> Value {
    json!({
        "player": player.0,
        "packs": plan.packs.iter().map(pack_json).collect::<Vec<_>>(),
        "techs": plan.techs.iter().map(tech_json).collect::<Vec<_>>(),
        "gold_after": gold_after,
    })
}

fn pack_json(pack: &PlannedPack) -> Value {
    json!({
        "kind": kind_number_name(pack.kind),
        "x": world_units(pack.centre.x),
        "y": world_units(pack.centre.y),
        "rotated": pack.rotated,
        "first_unit_id": pack.first_unit_id.0,
    })
}

fn tech_json(tech: &PlannedTech) -> Value {
    json!({
        "kind": kind_number_name(tech.kind),
        "tech": tech_identifier(tech.tech),
    })
}

fn seat_json(seat: &EventSeat) -> Value {
    json!({
        "player": seat.player.0,
        "team": seat.team.0,
        "kind": seat_kind_name(seat.kind),
    })
}

fn player_counts(counts: &[PlayerCount]) -> Vec<Value> {
    counts
        .iter()
        .map(|count| json!({"player": count.player.0, "count": count.count}))
        .collect()
}

fn lp_json(change: &LpChange) -> Value {
    json!({"player": change.player.0, "before": change.before, "after": change.after})
}

fn points_json(change: &PointsChange) -> Value {
    json!({"player": change.player.0, "before": change.before, "after": change.after})
}

fn pairing_json(board: &PairingBoard) -> Value {
    json!({
        "board": board.board,
        "seat0": board.seat0.0,
        "seat1": board.seat1.0,
        "copy": board.copy,
    })
}

fn placing_json(placing: &Placing) -> Value {
    json!({"player": placing.player.0, "place": placing.place})
}

/// A fixed-point value in world units: the raw value divided by 65,536,
/// which an `f64` holds exactly.
fn world_units(value: Fx) -> f64 {
    f64::from(value.raw()) / f64::from(Fx::ONE.raw())
}

fn digest_hex(digest: &StateDigest) -> String {
    to_hex(&digest.0)
}

/// A seed as 16 hexadecimal digits: the number, most significant digit
/// first, as text because a 64-bit number does not fit a JSON number.
fn seed_hex(seed: u64) -> String {
    format!("{seed:016x}")
}

fn optional_slot(slot: Option<Slot>) -> Value {
    slot.map_or(Value::Null, |slot| json!(slot.0))
}

fn optional_team(team: Option<TeamId>) -> Value {
    team.map_or(Value::Null, |team| json!(team.0))
}

/// A unit ID, or `null` for ID 0, "no unit" (R6.19).
fn optional_unit(unit: UnitId) -> Value {
    if unit == UnitId::NONE {
        Value::Null
    } else {
        json!(unit.0)
    }
}

fn kind_name(kind: UnitKind) -> Value {
    kind_number_name(kind as u8)
}

/// The name of the kind with a number, or `null` for a number that is no
/// kind.
fn kind_number_name(number: u8) -> Value {
    UnitKind::NAMES
        .get(usize::from(number))
        .map_or(Value::Null, |name| json!(name))
}

/// The identifier of the tech with a number (techs are numbered from 1), or
/// `null` for a number that is no tech.
fn tech_identifier(number: u8) -> Value {
    usize::from(number)
        .checked_sub(1)
        .and_then(|index| Tech::IDENTIFIERS.get(index))
        .map_or(Value::Null, |identifier| json!(identifier))
}

fn os_name(os: Os) -> &'static str {
    match os {
        Os::Windows => "windows",
        Os::Linux => "linux",
    }
}

fn settings_reset_name(reason: SettingsResetReason) -> &'static str {
    match reason {
        SettingsResetReason::Unreadable => "unreadable",
        SettingsResetReason::NewerVersion => "newer_version",
    }
}

fn display_mode_name(mode: DisplayModeName) -> &'static str {
    match mode {
        DisplayModeName::Windowed => "windowed",
        DisplayModeName::Borderless => "borderless",
        DisplayModeName::Exclusive => "exclusive",
    }
}

fn display_outcome_name(outcome: DisplayOutcome) -> &'static str {
    match outcome {
        DisplayOutcome::Applied => "applied",
        DisplayOutcome::Kept => "kept",
        DisplayOutcome::Reverted => "reverted",
    }
}

fn join_failure_name(reason: JoinFailure) -> &'static str {
    match reason {
        JoinFailure::InvalidInvite => "invalid_invite",
        JoinFailure::Unreachable => "unreachable",
        JoinFailure::Version => "version",
        JoinFailure::Full => "full",
        JoinFailure::Started => "started",
        JoinFailure::Closed => "closed",
        JoinFailure::Lost => "lost",
    }
}

fn path_name(path: PathKind) -> &'static str {
    match path {
        PathKind::Direct => "direct",
        PathKind::Relay => "relay",
    }
}

fn connection_lost_name(reason: ConnectionLostReason) -> &'static str {
    match reason {
        ConnectionLostReason::Left => "left",
        ConnectionLostReason::Closed => "closed",
        ConnectionLostReason::Silent => "silent",
        ConnectionLostReason::Overdue => "overdue",
        ConnectionLostReason::ProtocolError => "protocol_error",
        ConnectionLostReason::Version => "version",
    }
}

fn seat_kind_name(kind: SeatKind) -> &'static str {
    match kind {
        SeatKind::Person => "person",
        SeatKind::Ai => "ai",
        SeatKind::Empty => "empty",
    }
}

fn phase_name(phase: PhaseName) -> &'static str {
    match phase {
        PhaseName::Ban => "ban",
        PhaseName::Build => "build",
        PhaseName::Reveal => "reveal",
        PhaseName::Battle => "battle",
        PhaseName::Result => "result",
        PhaseName::GameOver => "game_over",
    }
}

fn plan_invalid_name(reason: PlanInvalidReason) -> &'static str {
    match reason {
        PlanInvalidReason::Commitment => "commitment",
        PlanInvalidReason::Decode => "decode",
        PlanInvalidReason::Leftover => "leftover",
        PlanInvalidReason::PackCount => "pack_count",
        PlanInvalidReason::Kind => "kind",
        PlanInvalidReason::UnitId => "unit_id",
        PlanInvalidReason::Placement => "placement",
        PlanInvalidReason::Tech => "tech",
        PlanInvalidReason::Gold => "gold",
        PlanInvalidReason::BanList => "ban_list",
    }
}

fn round_outcome_name(outcome: RoundOutcome) -> &'static str {
    match outcome {
        RoundOutcome::Win => "win",
        RoundOutcome::Draw => "draw",
        RoundOutcome::Timeout => "timeout",
    }
}

/// The status of a round result. Section 13.2 names the first three; a
/// result is never written for an attempt that is not finished, which would
/// read "not_finished".
fn attempt_status_name(status: AttemptStatus) -> &'static str {
    match status {
        AttemptStatus::Verified => "verified",
        AttemptStatus::NotVerified => "not_verified",
        AttemptStatus::NotConfirmed => "not_confirmed",
        AttemptStatus::NotFinished => "not_finished",
    }
}

/// The speed's multiplier: 1, 2 or 4.
fn speed_multiplier(speed: BattleSpeed) -> u8 {
    speed.number()
}

/// The reason of a forfeit; `null` for "none", which is no forfeit reason.
fn out_reason_name(reason: OutReason) -> Value {
    match reason {
        OutReason::None => Value::Null,
        OutReason::Left => json!("left"),
        OutReason::ConnectionLost => json!("connection_lost"),
        OutReason::Overdue => json!("overdue"),
        OutReason::ProtocolError => json!("protocol_error"),
        OutReason::InvalidPlan => json!("invalid_plan"),
    }
}

/// The outcome of a match. Section 13.2 names the last three; `match_ended`
/// is written at Game over, so "not_finished" does not occur.
fn match_outcome_name(outcome: MatchOutcome) -> &'static str {
    match outcome {
        MatchOutcome::NotFinished => "not_finished",
        MatchOutcome::Won => "win",
        MatchOutcome::Draw => "draw",
        MatchOutcome::NotVerified => "not_verified",
    }
}

fn match_end_name(reason: MatchEndReason) -> &'static str {
    match reason {
        MatchEndReason::Lp => "lp",
        MatchEndReason::Surrender => "surrender",
        MatchEndReason::Forfeit => "forfeit",
        MatchEndReason::BothOut => "both_out",
        MatchEndReason::BothInvalid => "both_invalid",
        MatchEndReason::NotVerified => "not_verified",
    }
}

/// Section 13.4: the report as its JSON object.
pub fn report_to_json(report: &MismatchReport) -> Value {
    json!({
        "match": to_hex(&report.match_id.0),
        "round": report.round,
        "attempt": report.attempt,
        "board": report.board,
        "player": report.player.0,
        "match_file": to_hex(&report.match_file),
        "first_bad_tick": report.first_bad_tick,
        "digests": report.digests.iter().map(report_digest_json).collect::<Vec<_>>(),
        "self_consistent": report.self_consistent,
        "window": report.window.iter().map(report_tick_json).collect::<Vec<_>>(),
    })
}

fn report_digest_json(digest: &ReportDigest) -> Value {
    json!({
        "player": digest.player.0,
        "tick": digest.tick,
        "last": digest.last,
        "digest": digest_hex(&digest.digest),
    })
}

fn report_tick_json(tick: &ReportTick) -> Value {
    json!({
        "tick": tick.tick,
        "digest": digest_hex(&tick.digest),
        "units": tick.units.iter().map(entity_hash_json).collect::<Vec<_>>(),
        "projectiles": tick.projectiles.iter().map(entity_hash_json).collect::<Vec<_>>(),
    })
}

fn entity_hash_json(entity: &EntityHash) -> Value {
    json!({"id": entity.id, "hash": to_hex(&entity.hash)})
}

/// Why a mismatch report could not be read.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ReportReadError {
    /// The text is not JSON.
    NotJson,
    /// The JSON is not a report: a field is missing, of the wrong type or
    /// out of range. `field` names it.
    Field {
        /// The field's name in the JSON object.
        field: &'static str,
    },
}

/// Reads a report from the JSON text of section 13.4. A report is a file,
/// so reading one never panics (R5.5).
pub fn report_from_json(text: &str) -> Result<MismatchReport, ReportReadError> {
    let value: Value = serde_json::from_str(text).map_err(|_| ReportReadError::NotJson)?;
    read_report(&value)
}

/// The readers of the report's fields. Each takes the object holding the
/// field and the field's name, and fails naming that field.
fn read_report(value: &Value) -> Result<MismatchReport, ReportReadError> {
    Ok(MismatchReport {
        match_id: MatchId(read_hex_array(value, "match")?),
        round: read_u32(value, "round")?,
        attempt: read_u8(value, "attempt")?,
        board: read_board(value, "board")?,
        player: read_slot(value, "player")?,
        match_file: read_hex(value, "match_file")?,
        first_bad_tick: read_u32(value, "first_bad_tick")?,
        digests: read_list(value, "digests", read_report_digest)?,
        self_consistent: read_bool(value, "self_consistent")?,
        window: read_list(value, "window", read_report_tick)?,
    })
}

fn read_report_digest(value: &Value) -> Result<ReportDigest, ReportReadError> {
    Ok(ReportDigest {
        player: read_slot(value, "player")?,
        tick: read_u32(value, "tick")?,
        last: read_bool(value, "last")?,
        digest: StateDigest(read_hex_array(value, "digest")?),
    })
}

fn read_report_tick(value: &Value) -> Result<ReportTick, ReportReadError> {
    Ok(ReportTick {
        tick: read_u32(value, "tick")?,
        digest: StateDigest(read_hex_array(value, "digest")?),
        units: read_list(value, "units", read_entity_hash)?,
        projectiles: read_list(value, "projectiles", read_entity_hash)?,
    })
}

fn read_entity_hash(value: &Value) -> Result<EntityHash, ReportReadError> {
    Ok(EntityHash {
        id: read_u32(value, "id")?,
        hash: read_hex_array(value, "hash")?,
    })
}

/// The value of a field; a value that is not an object has no fields.
fn field<'a>(object: &'a Value, name: &'static str) -> Result<&'a Value, ReportReadError> {
    object
        .as_object()
        .and_then(|fields| fields.get(name))
        .ok_or(ReportReadError::Field { field: name })
}

fn read_u64(object: &Value, name: &'static str) -> Result<u64, ReportReadError> {
    field(object, name)?
        .as_u64()
        .ok_or(ReportReadError::Field { field: name })
}

fn read_u32(object: &Value, name: &'static str) -> Result<u32, ReportReadError> {
    u32::try_from(read_u64(object, name)?).map_err(|_| ReportReadError::Field { field: name })
}

fn read_u8(object: &Value, name: &'static str) -> Result<u8, ReportReadError> {
    u8::try_from(read_u64(object, name)?).map_err(|_| ReportReadError::Field { field: name })
}

/// A slot: 0 to 7 (R6.17).
fn read_slot(object: &Value, name: &'static str) -> Result<Slot, ReportReadError> {
    let slot = read_u8(object, name)?;
    if usize::from(slot) < Slot::COUNT {
        Ok(Slot(slot))
    } else {
        Err(ReportReadError::Field { field: name })
    }
}

/// A board: 0 outside a round robin, 1 to 4 in one (section 16.9).
fn read_board(object: &Value, name: &'static str) -> Result<u8, ReportReadError> {
    let board = read_u8(object, name)?;
    if board <= MAX_BOARD {
        Ok(board)
    } else {
        Err(ReportReadError::Field { field: name })
    }
}

fn read_bool(object: &Value, name: &'static str) -> Result<bool, ReportReadError> {
    field(object, name)?
        .as_bool()
        .ok_or(ReportReadError::Field { field: name })
}

/// Bytes written as hexadecimal digits, of any even length.
fn read_hex(object: &Value, name: &'static str) -> Result<Vec<u8>, ReportReadError> {
    field(object, name)?
        .as_str()
        .and_then(from_hex)
        .ok_or(ReportReadError::Field { field: name })
}

/// Exactly `N` bytes written as hexadecimal digits.
fn read_hex_array<const N: usize>(
    object: &Value,
    name: &'static str,
) -> Result<[u8; N], ReportReadError> {
    <[u8; N]>::try_from(read_hex(object, name)?).map_err(|_| ReportReadError::Field { field: name })
}

/// A list whose items each read with `read_item`. An item that is not an
/// object fails naming the list.
fn read_list<T>(
    object: &Value,
    name: &'static str,
    read_item: fn(&Value) -> Result<T, ReportReadError>,
) -> Result<Vec<T>, ReportReadError> {
    let items = field(object, name)?
        .as_array()
        .ok_or(ReportReadError::Field { field: name })?;
    items
        .iter()
        .map(|item| {
            if item.is_object() {
                read_item(item)
            } else {
                Err(ReportReadError::Field { field: name })
            }
        })
        .collect()
}
