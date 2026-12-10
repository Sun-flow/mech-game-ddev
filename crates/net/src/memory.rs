//! The in-memory transport, with the delay model of the tests (SPECS.md
//! section 7.8).
//!
//! Owned by package 9, which fills in every body in this file and chooses
//! the private fields of its types.
//!
//! Every transport made from one [`MemoryNetwork`] lives in one process and
//! reaches the others through it. Time is a fake clock that the test moves,
//! and delays come from a seeded generator, so a run is the same every time
//! (CQ5).

#![expect(
    unused_variables,
    reason = "the bodies are placeholders until package 9 fills them"
)]

use protocol::{CloseCode, Invite};

use crate::transport::{
    ConnectError, ConnectionId, HostError, SendError, Transport, TransportEvent,
};

/// The delay of each message, one way (section 7.8). Order is kept: a
/// delayed message delays those behind it on its connection. All zero means
/// no delay.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct DelayModel {
    /// The shortest delay of a message, in milliseconds.
    pub min_ms: u32,
    /// The longest delay of a message; each delay is drawn evenly from
    /// `min_ms` to `max_ms`. Equal to `min_ms` for a fixed delay.
    pub max_ms: u32,
    /// How many messages in a hundred are delayed further: a lost and resent
    /// packet.
    pub extra_percent: u32,
    /// The shortest further delay.
    pub extra_min_ms: u32,
    /// The longest further delay.
    pub extra_max_ms: u32,
}

/// The network that in-memory transports share: its fake clock, its delay
/// model and its seeded generator. A handle: clones share the one network.
#[derive(Clone, Debug)]
pub struct MemoryNetwork {
    _private: (),
}

impl MemoryNetwork {
    /// A network at time 0 with no delay, whose delays will be drawn from a
    /// generator seeded with `seed`.
    pub fn new(seed: u64) -> MemoryNetwork {
        todo!()
    }

    /// Sets the delay of every message sent from now on.
    pub fn set_delay(&self, delay: DelayModel) {
        todo!()
    }

    /// Moves the fake clock to `now_ms`, the time since the test started, in
    /// milliseconds. Messages whose delay has passed become events of their
    /// receiver. The clock never goes back.
    pub fn advance_to(&self, now_ms: u64) {
        todo!()
    }

    /// A new transport on this network: one client.
    pub fn transport(&self) -> MemoryTransport {
        todo!()
    }
}

/// One client's transport on a [`MemoryNetwork`].
#[derive(Debug)]
pub struct MemoryTransport {
    _private: (),
}

impl MemoryTransport {
    /// The bytes this transport has sent so far, whole messages counted in
    /// full: the counter of budget 8 (section 9.3).
    pub fn bytes_sent(&self) -> u64 {
        todo!()
    }
}

impl Transport for MemoryTransport {
    fn start_hosting(&mut self) -> Result<Invite, HostError> {
        todo!()
    }

    fn connect(&mut self, invite: &Invite) -> Result<ConnectionId, ConnectError> {
        todo!()
    }

    fn send(&mut self, connection: ConnectionId, message: &[u8]) -> Result<(), SendError> {
        todo!()
    }

    fn close(&mut self, connection: ConnectionId, code: CloseCode) {
        todo!()
    }

    fn poll(&mut self) -> Option<TransportEvent> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use protocol::{CloseCode, Invite, PathKind};

    use super::{DelayModel, MemoryNetwork, MemoryTransport};
    use crate::transport::{CloseReason, ConnectionId, SendError, Transport, TransportEvent};

    /// The longest whole message of section 5.2.
    const LONGEST_MESSAGE: usize = 65_548;

    /// A host (player 0) and a joiner (player 1), connected, with both
    /// `Connected` events already polled.
    struct Pair {
        host: MemoryTransport,
        joiner: MemoryTransport,
        host_side: ConnectionId,
        joiner_side: ConnectionId,
    }

    fn fixed(delay_ms: u32) -> DelayModel {
        DelayModel {
            min_ms: delay_ms,
            max_ms: delay_ms,
            ..DelayModel::default()
        }
    }

    fn connected_id(event: Option<TransportEvent>) -> ConnectionId {
        match event {
            Some(TransportEvent::Connected {
                connection,
                path: PathKind::Direct,
            }) => connection,
            other => panic!("expected a direct Connected event, got {other:?}"),
        }
    }

    fn connect_pair(network: &MemoryNetwork) -> Pair {
        let mut host = network.transport();
        let mut joiner = network.transport();
        let invite = host.start_hosting().unwrap();
        let joiner_side = joiner.connect(&invite).unwrap();
        assert_eq!(connected_id(joiner.poll()), joiner_side);
        let host_side = connected_id(host.poll());
        Pair {
            host,
            joiner,
            host_side,
            joiner_side,
        }
    }

    fn message(connection: ConnectionId, bytes: &[u8]) -> Option<TransportEvent> {
        Some(TransportEvent::Message {
            connection,
            bytes: bytes.to_vec(),
        })
    }

    fn closed(connection: ConnectionId, reason: CloseReason) -> Option<TransportEvent> {
        Some(TransportEvent::Closed { connection, reason })
    }

    /// Sends one message from the joiner at time `now_ms`, then steps the
    /// clock one millisecond at a time until the host has it, and returns
    /// how long it took. The previous message has always arrived by then,
    /// so the order rule adds nothing.
    fn measure_one_delay(network: &MemoryNetwork, pair: &mut Pair, now_ms: &mut u64) -> u64 {
        let sent_at = *now_ms;
        pair.joiner.send(pair.joiner_side, b"probe").unwrap();
        loop {
            network.advance_to(*now_ms);
            if let Some(event) = pair.host.poll() {
                assert_eq!(event, message(pair.host_side, b"probe").unwrap());
                return *now_ms - sent_at;
            }
            *now_ms += 1;
            assert!(*now_ms - sent_at <= 100_000, "a message never arrived");
        }
    }

    fn measure_delays(seed: u64, model: DelayModel, count: usize) -> Vec<u64> {
        let network = MemoryNetwork::new(seed);
        let mut pair = connect_pair(&network);
        network.set_delay(model);
        let mut now_ms = 0;
        (0..count)
            .map(|_| measure_one_delay(&network, &mut pair, &mut now_ms))
            .collect()
    }

    #[test]
    fn a_joiner_and_its_host_both_get_a_direct_connected_event() {
        let network = MemoryNetwork::new(1);
        let mut host = network.transport();
        let mut joiner = network.transport();
        let invite = host.start_hosting().unwrap();
        assert_eq!(invite.relay, None);
        let joiner_side = joiner.connect(&invite).unwrap();
        assert_eq!(connected_id(joiner.poll()), joiner_side);
        connected_id(host.poll());
        assert_eq!(joiner.poll(), None);
        assert_eq!(host.poll(), None);
    }

    #[test]
    fn hosting_twice_gives_the_same_invite_and_two_hosts_differ() {
        let network = MemoryNetwork::new(1);
        let mut first_host = network.transport();
        let mut second_host = network.transport();
        let first_invite = first_host.start_hosting().unwrap();
        assert_eq!(first_host.start_hosting().unwrap(), first_invite);
        assert_ne!(second_host.start_hosting().unwrap(), first_invite);
    }

    #[test]
    fn connecting_to_an_invite_nobody_hosts_fails() {
        let network = MemoryNetwork::new(1);
        let mut joiner = network.transport();
        let invite = Invite {
            endpoint_id: [0xAB; 32],
            relay: None,
        };
        let joiner_side = joiner.connect(&invite).unwrap();
        assert_eq!(joiner.poll(), closed(joiner_side, CloseReason::Failed));
        assert_eq!(joiner.poll(), None);
        assert_eq!(
            joiner.send(joiner_side, b"hello"),
            Err(SendError::NotConnected)
        );
    }

    #[test]
    fn an_invite_is_reached_only_from_its_own_network() {
        let network = MemoryNetwork::new(1);
        let mut host = network.transport();
        let mut joiner = network.transport();
        let invite = host.start_hosting().unwrap();
        let mut other_network_joiner = MemoryNetwork::new(1).transport();
        let joiner_side = other_network_joiner.connect(&invite).unwrap();
        assert_eq!(
            other_network_joiner.poll(),
            closed(joiner_side, CloseReason::Failed)
        );
        assert_eq!(host.poll(), None);
        // The same network reaches it.
        let joiner_side = joiner.connect(&invite).unwrap();
        assert_eq!(connected_id(joiner.poll()), joiner_side);
    }

    #[test]
    fn two_joiners_get_distinct_connections_on_the_host() {
        let network = MemoryNetwork::new(1);
        let mut host = network.transport();
        let mut player_1 = network.transport();
        let mut player_2 = network.transport();
        let invite = host.start_hosting().unwrap();
        player_1.connect(&invite).unwrap();
        player_2.connect(&invite).unwrap();
        let first = connected_id(host.poll());
        let second = connected_id(host.poll());
        assert_ne!(first, second);
        assert_eq!(host.poll(), None);
    }

    #[test]
    fn connection_ids_are_never_reused() {
        let network = MemoryNetwork::new(1);
        let mut joiner = network.transport();
        let nobody = Invite {
            endpoint_id: [7; 32],
            relay: None,
        };
        let first = joiner.connect(&nobody).unwrap();
        joiner.poll();
        let second = joiner.connect(&nobody).unwrap();
        assert_ne!(first, second);
    }

    #[test]
    fn without_delay_messages_arrive_in_order_both_ways_at_once() {
        let network = MemoryNetwork::new(1);
        let mut pair = connect_pair(&network);
        assert_eq!(pair.host.poll(), None);
        for text in [&b"one"[..], b"two", b"three"] {
            pair.joiner.send(pair.joiner_side, text).unwrap();
        }
        pair.host.send(pair.host_side, b"reply").unwrap();
        assert_eq!(pair.host.poll(), message(pair.host_side, b"one"));
        assert_eq!(pair.host.poll(), message(pair.host_side, b"two"));
        assert_eq!(pair.host.poll(), message(pair.host_side, b"three"));
        assert_eq!(pair.host.poll(), None);
        assert_eq!(pair.joiner.poll(), message(pair.joiner_side, b"reply"));
        assert_eq!(pair.joiner.poll(), None);
    }

    #[test]
    fn a_fixed_delay_of_500_ms_arrives_at_500_and_not_before() {
        let network = MemoryNetwork::new(1);
        let mut pair = connect_pair(&network);
        network.set_delay(fixed(500));
        pair.joiner.send(pair.joiner_side, b"late").unwrap();
        assert_eq!(pair.host.poll(), None);
        network.advance_to(499);
        assert_eq!(pair.host.poll(), None);
        network.advance_to(500);
        assert_eq!(pair.host.poll(), message(pair.host_side, b"late"));
        assert_eq!(pair.host.poll(), None);
    }

    #[test]
    fn a_delayed_message_delays_the_ones_behind_it() {
        let network = MemoryNetwork::new(1);
        let mut pair = connect_pair(&network);
        network.set_delay(fixed(500));
        pair.joiner.send(pair.joiner_side, b"first").unwrap();
        network.set_delay(DelayModel::default());
        pair.joiner.send(pair.joiner_side, b"second").unwrap();
        network.advance_to(499);
        assert_eq!(pair.host.poll(), None);
        network.advance_to(500);
        assert_eq!(pair.host.poll(), message(pair.host_side, b"first"));
        assert_eq!(pair.host.poll(), message(pair.host_side, b"second"));
    }

    #[test]
    fn the_order_rule_is_per_direction() {
        let network = MemoryNetwork::new(1);
        let mut pair = connect_pair(&network);
        network.set_delay(fixed(500));
        pair.joiner.send(pair.joiner_side, b"slow").unwrap();
        network.set_delay(DelayModel::default());
        pair.host.send(pair.host_side, b"fast").unwrap();
        assert_eq!(pair.joiner.poll(), message(pair.joiner_side, b"fast"));
    }

    #[test]
    fn events_of_different_connections_come_in_order_of_arrival() {
        let network = MemoryNetwork::new(1);
        let mut host = network.transport();
        let mut player_1 = network.transport();
        let mut player_2 = network.transport();
        let invite = host.start_hosting().unwrap();
        let player_1_side = player_1.connect(&invite).unwrap();
        let player_2_side = player_2.connect(&invite).unwrap();
        let host_to_player_1 = connected_id(host.poll());
        let host_to_player_2 = connected_id(host.poll());
        network.set_delay(fixed(300));
        player_1.send(player_1_side, b"from 1, at 300").unwrap();
        network.set_delay(fixed(100));
        player_2.send(player_2_side, b"from 2, at 100").unwrap();
        player_1.send(player_1_side, b"from 1, at 300 too").unwrap();
        network.advance_to(1_000);
        assert_eq!(host.poll(), message(host_to_player_2, b"from 2, at 100"));
        // A tie comes out in the order the messages were sent.
        assert_eq!(host.poll(), message(host_to_player_1, b"from 1, at 300"));
        assert_eq!(
            host.poll(),
            message(host_to_player_1, b"from 1, at 300 too")
        );
        assert_eq!(host.poll(), None);
    }

    /// Section 7.8: 20 to 150 ms, evenly. 4,000 draws over 131 values give
    /// about 30.5 of each, so the chance that a given value (such as 20 or
    /// 150) never comes up is (130/131)^4000, about e^-30.5: far below one
    /// in a billion. The 66 values 20..=85 should take 4000 * 66/131, about
    /// 2,015 draws, with a standard deviation of sqrt(4000 * 0.504 * 0.496),
    /// about 32; the bound of 1,865..=2,165 is more than four deviations.
    #[test]
    fn delays_drawn_from_20_to_150_ms_cover_the_range_evenly() {
        let model = DelayModel {
            min_ms: 20,
            max_ms: 150,
            extra_percent: 0,
            extra_min_ms: 5_000,
            extra_max_ms: 9_000,
        };
        let delays = measure_delays(42, model, 4_000);
        assert!(delays.iter().all(|delay| (20..=150).contains(delay)));
        assert!(delays.contains(&20));
        assert!(delays.contains(&150));
        let lower_half = delays.iter().filter(|delay| **delay <= 85).count();
        assert!(
            (1_865..=2_165).contains(&lower_half),
            "{lower_half} of 4000 delays at or below 85 ms"
        );
    }

    #[test]
    fn a_model_with_its_longest_below_its_shortest_is_fixed_at_the_shortest() {
        let model = DelayModel {
            min_ms: 70,
            max_ms: 10,
            ..DelayModel::default()
        };
        assert_eq!(measure_delays(3, model, 20), vec![70; 20]);
    }

    #[test]
    fn an_extra_percent_of_100_always_adds_the_further_delay() {
        let model = DelayModel {
            min_ms: 0,
            max_ms: 0,
            extra_percent: 100,
            extra_min_ms: 200,
            extra_max_ms: 1_000,
        };
        let delays = measure_delays(9, model, 200);
        assert!(delays.iter().all(|delay| (200..=1_000).contains(delay)));
        // 200 draws over 801 values: some below the middle, some above.
        assert!(delays.iter().any(|delay| *delay < 600));
        assert!(delays.iter().any(|delay| *delay > 600));
    }

    #[test]
    fn the_further_delay_adds_to_the_base_delay() {
        let model = DelayModel {
            min_ms: 20,
            max_ms: 150,
            extra_percent: 100,
            extra_min_ms: 200,
            extra_max_ms: 1_000,
        };
        let delays = measure_delays(10, model, 50);
        assert!(delays.iter().all(|delay| (220..=1_150).contains(delay)));
    }

    /// With no base delay and a further delay of exactly 1,000 ms, a message
    /// either arrives at once or 1,000 ms later; this counts the late ones.
    fn count_further_delays(extra_percent: u32, count: usize) -> usize {
        let network = MemoryNetwork::new(2026);
        let mut pair = connect_pair(&network);
        network.set_delay(DelayModel {
            min_ms: 0,
            max_ms: 0,
            extra_percent,
            extra_min_ms: 1_000,
            extra_max_ms: 1_000,
        });
        let mut now_ms = 0;
        let mut late = 0;
        for _ in 0..count {
            pair.joiner.send(pair.joiner_side, b"x").unwrap();
            if pair.host.poll().is_none() {
                late += 1;
                network.advance_to(now_ms + 999);
                assert_eq!(pair.host.poll(), None);
                now_ms += 1_000;
                network.advance_to(now_ms);
                assert_eq!(pair.host.poll(), message(pair.host_side, b"x"));
            }
        }
        late
    }

    #[test]
    fn an_extra_percent_of_0_never_adds_the_further_delay() {
        assert_eq!(count_further_delays(0, 2_000), 0);
    }

    /// 10,000 messages at 2%: the count is binomial with mean 200 and
    /// standard deviation sqrt(10000 * 0.02 * 0.98), about 14. The bound
    /// 130..=270 is five deviations either way.
    #[test]
    fn about_2_percent_of_messages_get_the_further_delay() {
        let late = count_further_delays(2, 10_000);
        assert!((130..=270).contains(&late), "{late} of 10000 delayed");
    }

    #[test]
    fn the_same_seed_gives_the_same_delays_and_another_seed_others() {
        let model = DelayModel {
            min_ms: 20,
            max_ms: 150,
            extra_percent: 2,
            extra_min_ms: 200,
            extra_max_ms: 1_000,
        };
        let first = measure_delays(77, model, 300);
        assert_eq!(measure_delays(77, model, 300), first);
        assert_ne!(measure_delays(78, model, 300), first);
    }

    #[test]
    fn the_longest_message_is_sent_and_one_byte_more_is_refused() {
        let network = MemoryNetwork::new(1);
        let mut pair = connect_pair(&network);
        let longest = vec![0x5A; LONGEST_MESSAGE];
        let too_long = vec![0x5A; LONGEST_MESSAGE + 1];
        assert_eq!(pair.joiner.send(pair.joiner_side, &longest), Ok(()));
        assert_eq!(
            pair.joiner.send(pair.joiner_side, &too_long),
            Err(SendError::TooLong)
        );
        assert_eq!(pair.joiner.send(pair.joiner_side, b""), Ok(()));
        assert_eq!(pair.host.poll(), message(pair.host_side, &longest));
        assert_eq!(pair.host.poll(), message(pair.host_side, b""));
        assert_eq!(pair.host.poll(), None);
    }

    #[test]
    fn bytes_sent_counts_every_accepted_message_and_nothing_else() {
        let network = MemoryNetwork::new(1);
        let mut pair = connect_pair(&network);
        assert_eq!(pair.joiner.bytes_sent(), 0);
        pair.joiner.send(pair.joiner_side, b"12345").unwrap();
        pair.joiner
            .send(pair.joiner_side, &vec![1; LONGEST_MESSAGE])
            .unwrap();
        let _ = pair
            .joiner
            .send(pair.joiner_side, &vec![1; LONGEST_MESSAGE + 1]);
        let _ = pair.joiner.send(ConnectionId(999), b"nobody");
        pair.joiner.send(pair.joiner_side, b"").unwrap();
        assert_eq!(pair.joiner.bytes_sent(), 5 + 65_548);
        assert_eq!(pair.host.bytes_sent(), 0);
    }

    #[test]
    fn sending_on_a_connection_never_opened_fails() {
        let network = MemoryNetwork::new(1);
        let mut transport = network.transport();
        assert_eq!(
            transport.send(ConnectionId(0), b"hi"),
            Err(SendError::NotConnected)
        );
        assert_eq!(transport.bytes_sent(), 0);
    }

    fn check_close_with(code: CloseCode, number: u32) {
        let network = MemoryNetwork::new(1);
        let mut pair = connect_pair(&network);
        network.set_delay(fixed(100));
        pair.host.send(pair.host_side, b"on its way").unwrap();
        pair.joiner.send(pair.joiner_side, b"m1").unwrap();
        pair.joiner.send(pair.joiner_side, b"m2").unwrap();
        pair.joiner.close(pair.joiner_side, code);
        assert_eq!(
            pair.joiner.send(pair.joiner_side, b"after"),
            Err(SendError::NotConnected)
        );
        // The host has not heard of the close yet: its send is accepted.
        assert_eq!(pair.host.send(pair.host_side, b"too late"), Ok(()));
        network.advance_to(99);
        assert_eq!(pair.host.poll(), None);
        // The close draws no delay of its own: it comes with the last message.
        network.advance_to(100);
        assert_eq!(pair.host.poll(), message(pair.host_side, b"m1"));
        assert_eq!(pair.host.poll(), message(pair.host_side, b"m2"));
        assert_eq!(
            pair.host.poll(),
            closed(pair.host_side, CloseReason::Peer { code: number })
        );
        assert_eq!(
            pair.host.send(pair.host_side, b"after"),
            Err(SendError::NotConnected)
        );
        network.advance_to(10_000);
        assert_eq!(pair.host.poll(), None);
        assert_eq!(pair.joiner.poll(), None);
    }

    #[test]
    fn a_normal_close_reaches_the_peer_with_code_0() {
        check_close_with(CloseCode::Normal, 0);
    }

    #[test]
    fn a_protocol_error_close_reaches_the_peer_with_code_1() {
        check_close_with(CloseCode::ProtocolError, 1);
    }

    #[test]
    fn a_version_close_reaches_the_peer_with_code_2() {
        check_close_with(CloseCode::Version, 2);
    }

    #[test]
    fn a_close_with_nothing_in_flight_arrives_at_once() {
        let network = MemoryNetwork::new(1);
        let mut pair = connect_pair(&network);
        network.set_delay(fixed(100));
        pair.host.close(pair.host_side, CloseCode::Normal);
        assert_eq!(
            pair.joiner.poll(),
            closed(pair.joiner_side, CloseReason::Peer { code: 0 })
        );
    }

    #[test]
    fn closing_twice_or_an_unknown_connection_is_harmless() {
        let network = MemoryNetwork::new(1);
        let mut pair = connect_pair(&network);
        pair.joiner.close(ConnectionId(999), CloseCode::Normal);
        pair.joiner.close(pair.joiner_side, CloseCode::Normal);
        pair.joiner.close(pair.joiner_side, CloseCode::Version);
        assert_eq!(
            pair.host.poll(),
            closed(pair.host_side, CloseReason::Peer { code: 0 })
        );
        assert_eq!(pair.host.poll(), None);
        assert_eq!(pair.joiner.poll(), None);
    }

    #[test]
    fn when_both_sides_close_neither_gets_an_event() {
        let network = MemoryNetwork::new(1);
        let mut pair = connect_pair(&network);
        network.set_delay(fixed(100));
        pair.joiner.send(pair.joiner_side, b"m1").unwrap();
        pair.joiner.close(pair.joiner_side, CloseCode::Normal);
        pair.host.close(pair.host_side, CloseCode::ProtocolError);
        network.advance_to(1_000);
        assert_eq!(pair.host.poll(), None);
        assert_eq!(pair.joiner.poll(), None);
    }

    #[test]
    fn dropping_a_transport_fails_its_connections_after_pending_messages() {
        let network = MemoryNetwork::new(1);
        let Pair {
            mut host,
            mut joiner,
            host_side,
            joiner_side,
        } = connect_pair(&network);
        let invite = host.start_hosting().unwrap();
        network.set_delay(fixed(100));
        host.send(host_side, b"last words").unwrap();
        drop(host);
        // The joiner has not heard yet: its send is accepted and lost.
        assert_eq!(joiner.send(joiner_side, b"anyone?"), Ok(()));
        network.advance_to(99);
        assert_eq!(joiner.poll(), None);
        network.advance_to(100);
        assert_eq!(joiner.poll(), message(joiner_side, b"last words"));
        assert_eq!(joiner.poll(), closed(joiner_side, CloseReason::Failed));
        assert_eq!(joiner.poll(), None);
        assert_eq!(
            joiner.send(joiner_side, b"after"),
            Err(SendError::NotConnected)
        );

        let mut late_joiner = network.transport();
        let late_side = late_joiner.connect(&invite).unwrap();
        assert_eq!(late_joiner.poll(), closed(late_side, CloseReason::Failed));
    }

    #[test]
    fn the_clock_never_goes_back() {
        let network = MemoryNetwork::new(1);
        let mut pair = connect_pair(&network);
        network.advance_to(1_000);
        network.advance_to(500);
        network.set_delay(fixed(500));
        pair.joiner.send(pair.joiner_side, b"tick").unwrap();
        network.advance_to(1_499);
        assert_eq!(pair.host.poll(), None);
        network.advance_to(1_500);
        assert_eq!(pair.host.poll(), message(pair.host_side, b"tick"));
    }

    #[test]
    fn clones_of_a_network_share_its_clock_and_transports() {
        let network = MemoryNetwork::new(1);
        let handle = network.clone();
        let mut host = network.transport();
        let mut joiner = handle.transport();
        let invite = host.start_hosting().unwrap();
        let joiner_side = joiner.connect(&invite).unwrap();
        connected_id(joiner.poll());
        let host_side = connected_id(host.poll());
        handle.set_delay(fixed(50));
        joiner.send(joiner_side, b"via a clone").unwrap();
        handle.advance_to(50);
        assert_eq!(host.poll(), message(host_side, b"via a clone"));
    }

    #[test]
    fn a_memory_transport_can_move_between_threads() {
        fn is_send<T: Send>() {}
        is_send::<MemoryTransport>();
        is_send::<MemoryNetwork>();
    }
}
