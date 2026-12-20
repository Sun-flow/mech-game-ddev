//! Confirming the outcome between clients (SPECS.md section 7.5, rules
//! R7.12 and R7.13): comparing digests, telling the match flow how a
//! round's confirmation ended, and asking for a mismatch report.

use protocol::event::{EventKind, PairingBoard};
use protocol::match_file::AttemptStatus;
use protocol::report::{ReportDigest, report_file_name};
use protocol::{EventContext, MatchId};
use sim::Slot;

use super::post;
use crate::match_flow;
use crate::match_flow::{MatchSnap, snapshot};
use crate::online::state::{Battle, BoardDigests, Online};
use crate::report::ReportRequest;
use crate::session::Session;

/// How a received digest compares with the local battle on its board, once
/// that can be said: whether it is the same, and the tick the comparison is
/// about.
///
/// "A client compares each digest it receives with its own digest for the
/// same round, attempt and tick as soon as it has both." One that has no
/// counterpart on this client (a `last` digest for another tick than the
/// local final tick, or any digest for a tick after it) "counts as
/// differing at the lower of its own tick and the client's final tick, and
/// is judged once the client's own battle has ended". In a round robin
/// every board is checked this way by itself (R16.7).
fn compare(board: &BoardDigests, received: &ReportDigest) -> Option<(bool, u32)> {
    if received.last {
        let end = board.ended?;
        let same = received.tick == end.tick && received.digest == end.digest;
        return Some((same, received.tick.min(end.tick)));
    }
    let own = board
        .local
        .iter()
        .find(|own| own.tick == received.tick && !own.last);
    if let Some(own) = own {
        return Some((own.digest == received.digest, received.tick));
    }
    // The local battle ended on that tick or before it: no counterpart.
    let end = board.ended?;
    (received.tick >= end.tick).then_some((false, end.tick))
}

/// Section 13.2: the context of an event inside the battle of `round` and
/// `attempt` of the match, at `tick`.
fn context_at(match_id: MatchId, round: u32, attempt: u8, tick: u32) -> EventContext {
    EventContext {
        match_id: Some(match_id),
        round: Some(round),
        attempt: Some(attempt),
        tick: Some(tick),
    }
}

/// Compares every received digest that can be compared now, board by board
/// in the order they came, and writes `digest_received` for each (sections
/// 13.2 and 16.9).
fn compare_received(battle: &mut Battle, match_id: MatchId, session: &mut Session) {
    let (round, attempt) = (battle.round, battle.attempt);
    for board in &mut battle.boards {
        for index in 0..board.received.len() {
            let Some(received) = board.received.get(index) else {
                break;
            };
            if received.same.is_some() {
                continue;
            }
            let digest = received.digest;
            let Some((same, tick)) = compare(board, &digest) else {
                continue;
            };
            if let Some(received) = board.received.get_mut(index) {
                received.same = Some(same);
            }
            if !same {
                board.first_bad_tick = Some(board.first_bad_tick.map_or(tick, |bad| bad.min(tick)));
            }
            post::log_at(
                session,
                context_at(match_id, round, attempt, digest.tick),
                EventKind::DigestReceived {
                    board: board.board,
                    player: digest.player,
                    last: digest.last,
                    digest: digest.digest,
                    same,
                },
            );
        }
    }
}

/// Section 7.5: how the confirmation of the local battle ended, once that
/// is final: every other player still in the match either sent their
/// `last` digest or is gone.
///
/// - Verified: every digest of every other player equals the local one.
/// - Not verified (R7.12): a digest differed or had no counterpart.
/// - Not confirmed (R7.13): a player was gone before their `last` digest
///   arrived, "also ... if that player's earlier digests had differed
///   (there is nobody left to replay with)".
///
/// With more than two players a difference with a player who is still
/// there outweighs a player who is gone: that round can be replayed.
///
/// In a round robin the local battle is over when every board is, a
/// player's `last` digest is one per board, and "a round is verified only
/// when every board is verified; if any board is not verified, the round is
/// not verified" (R16.7, R16.8).
fn status(battle: &Battle, snap: &MatchSnap) -> Option<AttemptStatus> {
    battle.ended(&snap.boards)?;
    let mut gone_before_last = false;
    let mut differs = false;
    for player in snap.others_in() {
        if battle.has_last(player.slot, &snap.boards) {
            differs |= battle.differed(player.slot);
        } else if player.gone {
            gone_before_last = true;
        } else {
            // "Checking with the other player..."
            return None;
        }
    }
    Some(if differs {
        AttemptStatus::NotVerified
    } else if gone_before_last {
        AttemptStatus::NotConfirmed
    } else {
        AttemptStatus::Verified
    })
}

/// Compares what can be compared and, when the confirmation of the local
/// battle is final, tells the match flow (section 7.5). A round in which a
/// digest differed gets its mismatch report (section 13.4): in a round
/// robin "one report is written for each board that differs" (section
/// 16.9). `true` when the flow was told, so that what follows from it is
/// looked at again.
pub(super) fn step(online: &mut Online, session: &mut Session) -> bool {
    let Some(watch) = &mut online.watch else {
        return false;
    };
    let Some(snap) = snapshot(session) else {
        return false;
    };
    let match_id = watch.match_id;
    let battle = &mut watch.battle;
    if snap.current() != Some((battle.round, battle.attempt)) {
        return false;
    }
    compare_received(battle, match_id, session);
    if battle.settled {
        return false;
    }
    let Some(status) = status(battle, &snap) else {
        return false;
    };
    battle.settled = true;
    // Section 16.9: what a round robin's re-run is handed. Read before the
    // flow is told, which may begin the replay with other players out.
    let created_from = match_flow::boards_created_from(session);
    match_flow::settle_round(session, status);
    request_reports(battle, &snap, match_id, &created_from, session);
    true
}

/// Section 13.4: asks for the mismatch report of each board of `battle` on
/// which a digest of another player still in the match differed, in board
/// order, and writes its `mismatch` event: in a round robin "one report is
/// written for each board that differs" (section 16.9). R7.12 and R7.13:
/// "the mismatch report is still written" when a player whose digests had
/// differed is gone.
///
/// `created_from` is what a round robin's re-run is handed
/// ([`match_flow::boards_created_from`]), read before the flow was told
/// how the round ended.
fn request_reports(
    battle: &Battle,
    snap: &MatchSnap,
    match_id: MatchId,
    created_from: &(Vec<PairingBoard>, Vec<Slot>),
    session: &mut Session,
) {
    let (pairs, out) = created_from;
    let mut differing: Vec<&BoardDigests> = battle
        .boards
        .iter()
        .filter(|board| snap.others_in().any(|player| board.differed(player.slot)))
        .collect();
    differing.sort_by_key(|board| board.board);
    for board in differing {
        let Some(first_bad_tick) = board.first_bad_tick else {
            continue;
        };
        let digests = board
            .local
            .iter()
            .copied()
            .chain(board.received.iter().map(|received| received.digest))
            .collect();
        session.pending.report_requests.push(ReportRequest {
            match_file: match_flow::match_file(session),
            round: battle.round,
            attempt: battle.attempt,
            board: board.board,
            pairs: pairs.clone(),
            out: out.clone(),
            player: snap.local,
            digests,
            corrupt_tick: session.config.corrupt_tick,
        });
        post::log_at(
            session,
            context_at(match_id, battle.round, battle.attempt, first_bad_tick),
            EventKind::Mismatch {
                board: board.board,
                report: report_file_name(&match_id, battle.round, battle.attempt, board.board),
            },
        );
    }
}
