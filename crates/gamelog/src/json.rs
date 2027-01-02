//! The JSON form of game events and mismatch reports (SPECS.md sections
//! 13.2 and 13.4). The types are plain data in `protocol`; their JSON form
//! lives here, in the crate that writes the files and may use the JSON
//! library (section 5.1).

use protocol::event::{EventSeat, LpChange, PairingBoard, Placing, PlayerCount, PointsChange};
use protocol::feedback::Severity;
use protocol::hash::{from_hex, to_hex};
use protocol::match_file::{AttemptStatus, MatchOutcome, OutReason};
use protocol::message::MAX_BOARD;
use protocol::message::{BattleSpeed, SeatKind};
use protocol::report::{EntityHash, ReportDigest, ReportTick};
use protocol::{EventContext, EventKind, GameEvent, MatchId, MismatchReport, StateDigest};
use serde_json::{Map, Value, json};
use sim::{Fx, PlannedPack, PlannedTech, RoundPlan, Slot, TeamId, Tech, UnitId, UnitKind};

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
        } => json!({"version": version, "protocol": protocol, "os": os.name()}),
        EventKind::SettingsReset { reason } => json!({"reason": reason.name()}),
        EventKind::DisplayChanged {
            mode,
            width,
            height,
            outcome,
        } => json!({
            "mode": mode.name(),
            "width": width,
            "height": height,
            "outcome": outcome.name(),
        }),
        EventKind::SessionHosted | EventKind::JoinAttempt => json!({}),
        EventKind::JoinFailed { reason } => json!({"reason": reason.name()}),
        EventKind::ConnectionOpened { player, path }
        | EventKind::ConnectionPathChanged { player, path } => {
            json!({"player": optional_slot(*player), "path": path.name()})
        }
        EventKind::ConnectionLost { player, reason } => json!({
            "player": optional_slot(*player),
            "reason": reason.name(),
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
            settings,
            seats,
        } => json!({
            "layout": layout,
            "walls": walls,
            "walls_in_use": walls_in_use,
            "draft_ban": draft_ban,
            "build_timer_s": settings.build_timer_s,
            "last_player_timer": settings.last_player_timer,
            "starting_lp": settings.starting_lp,
            "points_to_win": settings.points_to_win,
            "bans_per_player": settings.bans_per_player,
            "gold_per_round": settings.gold_per_round,
            "packs_per_round": settings.packs_per_round,
            "longest_battle_s": settings.longest_battle_s,
            "seats": list(seats, seat_json),
        }),
        EventKind::PhaseStarted { phase } => json!({"phase": phase.name()}),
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
            "reason": reason.name(),
            "index": index,
        }),
        EventKind::CardOffered { cards } => json!({
            "cards": list(cards, |offered| json!({
                "card": offered.card.number(),
                "kind": offered.kind.map(kind_name),
            })),
        }),
        EventKind::CardTaken { player, card, kind } => json!({
            "player": player.0,
            // Section 13.2: "its number of section 12.17, or 0 for a skip".
            "card": card.map_or(0, |card| card.number()),
            "kind": kind.map(kind_name),
        }),
        EventKind::BansRevealed { banned } => json!({
            "banned": list(banned, |kind| kind_name(*kind)),
        }),
        EventKind::Pairings { boards } => json!({
            "boards": list(boards, pairing_json),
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
            "outcome": outcome.name(),
            "winner_team": optional_team(*winner_team),
            "lp": list(lp, lp_json),
            "status": attempt_status_name(*status),
            "points": points.as_ref().map(|points| list(points, points_json)),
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
            "reason": reason.name(),
            "rounds": rounds,
            "placings": list(placings, placing_json),
        }),
        EventKind::MatchFileSaved { kept } => json!({"kept": kept}),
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
        EventKind::FeedbackSent { file, bytes, ok } => {
            json!({"file": file, "bytes": bytes, "ok": ok})
        }
        EventKind::MatchSent { bytes, ok } => json!({"bytes": bytes, "ok": ok}),
        EventKind::UncleanExit { started } => json!({"started": started}),
        EventKind::UnitDied { unit, kind, killer } => json!({
            "unit": unit.0,
            "kind": kind_name(*kind),
            "killer": optional_unit(*killer),
        }),
        EventKind::UnitSpawned { unit, kind } => {
            json!({"unit": unit.0, "kind": kind_name(*kind)})
        }
        EventKind::BarrierBroken { unit }
        | EventKind::RocketIntercepted { unit }
        | EventKind::InterceptionMissed { unit } => {
            json!({"unit": unit.0})
        }
    }
}

fn plan_revealed_fields(player: Slot, plan: &RoundPlan, gold_after: u32) -> Value {
    json!({
        "player": player.0,
        "packs": list(&plan.packs, pack_json),
        "techs": list(&plan.techs, tech_json),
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

/// A list as JSON: each item as `item_json` writes it, in order.
fn list<T>(items: &[T], item_json: fn(&T) -> Value) -> Vec<Value> {
    items.iter().map(item_json).collect()
}

fn player_counts(counts: &[PlayerCount]) -> Vec<Value> {
    list(
        counts,
        |count| json!({"player": count.player.0, "count": count.count}),
    )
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
    json!(kind.name())
}

/// The name of the kind with a number, or `null` for a number that is no
/// kind.
fn kind_number_name(number: u8) -> Value {
    UnitKind::from_number(number).map_or(Value::Null, kind_name)
}

/// The identifier of the tech with a number (techs are numbered from 1), or
/// `null` for a number that is no tech.
fn tech_identifier(number: u8) -> Value {
    Tech::from_number(number).map_or(Value::Null, |tech| json!(tech.identifier()))
}

fn seat_kind_name(kind: SeatKind) -> &'static str {
    match kind {
        SeatKind::Person => "person",
        SeatKind::Ai => "ai",
        SeatKind::Empty => "empty",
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
        "digests": list(&report.digests, report_digest_json),
        "self_consistent": report.self_consistent,
        "window": list(&report.window, report_tick_json),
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
        "units": list(&tick.units, entity_hash_json),
        "projectiles": list(&tick.projectiles, entity_hash_json),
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

/// The report's fields, each read with [`read`], which fails naming the
/// field.
fn read_report(value: &Value) -> Result<MismatchReport, ReportReadError> {
    Ok(MismatchReport {
        match_id: MatchId(read(value, "match", as_byte_array)?),
        round: read(value, "round", as_u32)?,
        attempt: read(value, "attempt", as_u8)?,
        board: read(value, "board", as_board)?,
        player: read(value, "player", as_slot)?,
        match_file: read(value, "match_file", as_bytes)?,
        first_bad_tick: read(value, "first_bad_tick", as_u32)?,
        digests: read_list(value, "digests", read_report_digest)?,
        self_consistent: read(value, "self_consistent", Value::as_bool)?,
        window: read_list(value, "window", read_report_tick)?,
    })
}

fn read_report_digest(value: &Value) -> Result<ReportDigest, ReportReadError> {
    Ok(ReportDigest {
        player: read(value, "player", as_slot)?,
        tick: read(value, "tick", as_u32)?,
        last: read(value, "last", Value::as_bool)?,
        digest: StateDigest(read(value, "digest", as_byte_array)?),
    })
}

fn read_report_tick(value: &Value) -> Result<ReportTick, ReportReadError> {
    Ok(ReportTick {
        tick: read(value, "tick", as_u32)?,
        digest: StateDigest(read(value, "digest", as_byte_array)?),
        units: read_list(value, "units", read_entity_hash)?,
        projectiles: read_list(value, "projectiles", read_entity_hash)?,
    })
}

fn read_entity_hash(value: &Value) -> Result<EntityHash, ReportReadError> {
    Ok(EntityHash {
        id: read(value, "id", as_u32)?,
        hash: read(value, "hash", as_byte_array)?,
    })
}

/// A field of an object, as `as_wanted` reads its value. Fails naming the
/// field when the value is not an object, the field is missing, or
/// `as_wanted` gives `None`: a wrong type or a value out of range. Every
/// reader of the report goes through here.
fn read<'a, T>(
    object: &'a Value,
    name: &'static str,
    as_wanted: impl FnOnce(&'a Value) -> Option<T>,
) -> Result<T, ReportReadError> {
    object
        .as_object()
        .and_then(|fields| fields.get(name))
        .and_then(as_wanted)
        .ok_or(ReportReadError::Field { field: name })
}

fn as_u32(value: &Value) -> Option<u32> {
    u32::try_from(value.as_u64()?).ok()
}

fn as_u8(value: &Value) -> Option<u8> {
    u8::try_from(value.as_u64()?).ok()
}

/// A slot: 0 to 7 (R6.17).
fn as_slot(value: &Value) -> Option<Slot> {
    as_u8(value)
        .filter(|slot| usize::from(*slot) < Slot::COUNT)
        .map(Slot)
}

/// A board: 0 outside a round robin, 1 to 4 in one (section 16.9).
fn as_board(value: &Value) -> Option<u8> {
    as_u8(value).filter(|board| *board <= MAX_BOARD)
}

/// Bytes written as hexadecimal digits, of any even length.
fn as_bytes(value: &Value) -> Option<Vec<u8>> {
    value.as_str().and_then(from_hex)
}

/// Exactly `N` bytes written as hexadecimal digits.
fn as_byte_array<const N: usize>(value: &Value) -> Option<[u8; N]> {
    as_bytes(value)?.try_into().ok()
}

/// A list whose items each read with `read_item`. An item that is not an
/// object fails naming the list.
fn read_list<T>(
    object: &Value,
    name: &'static str,
    read_item: fn(&Value) -> Result<T, ReportReadError>,
) -> Result<Vec<T>, ReportReadError> {
    read(object, name, Value::as_array)?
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
