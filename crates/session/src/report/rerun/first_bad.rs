//! The first bad tick (SPECS.md sections 7.5 and 13.4), from the digests
//! seen in the round: the local player's, as sent, and the others', as
//! received.

use protocol::report::ReportDigest;
use sim::Slot;

/// Section 13.4: "the lowest tick at which a received digest differed from
/// the local one", a digest with no counterpart counting at the tick section
/// 7.5 gives it. `None` when no received digest differs.
///
/// Each received digest is judged as section 7.5 has a client judge it:
///
/// - a `last` digest is the same when it is for the local final tick and
///   equals the local final digest; otherwise it counts at the lower of its
///   own tick and the local final tick;
/// - any other digest is compared with the local digest for its tick; one
///   for the local final tick or after it has no counterpart and counts at
///   the local final tick.
///
/// A digest that section 7.5 would not judge yet (the local battle has no
/// final digest, or a tick below the final one has no local digest) does
/// not count.
pub(super) fn first_bad_tick(digests: &[ReportDigest], local: Slot) -> Option<u32> {
    let own: Vec<&ReportDigest> = digests
        .iter()
        .filter(|digest| digest.player == local)
        .collect();
    let own_end = own.iter().find(|digest| digest.last).copied();
    digests
        .iter()
        .filter(|digest| digest.player != local)
        .filter_map(|received| bad_tick(&own, own_end, received))
        .min()
}

/// The tick of the local `last` digest: the tick the local battle ended on.
pub(super) fn local_final_tick(digests: &[ReportDigest], local: Slot) -> Option<u32> {
    digests
        .iter()
        .find(|digest| digest.player == local && digest.last)
        .map(|digest| digest.tick)
}

/// The tick at which `received` counts as differing, or `None` when it is
/// the same as the local digest or cannot be judged.
fn bad_tick(
    own: &[&ReportDigest],
    own_end: Option<&ReportDigest>,
    received: &ReportDigest,
) -> Option<u32> {
    if received.last {
        let end = own_end?;
        let same = received.tick == end.tick && received.digest == end.digest;
        return (!same).then_some(received.tick.min(end.tick));
    }
    let counterpart = own
        .iter()
        .find(|digest| digest.tick == received.tick && !digest.last);
    if let Some(counterpart) = counterpart {
        return (counterpart.digest != received.digest).then_some(received.tick);
    }
    let end = own_end?;
    (received.tick >= end.tick).then_some(end.tick)
}
