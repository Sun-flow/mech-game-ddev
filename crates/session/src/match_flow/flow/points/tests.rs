//! Tests of the points of a free-for-all (SPECS.md rule R16.3): the two pure
//! functions, and the match flow of one client of four.
//!
//! Expected points are worked by hand from the unit values of section 12.2:
//! Chaff 5, Sniper 100, Striker 66, Artillery 150. The local client is the
//! joiner in slot 1 of a lobby of four people, as in the tests of the
//! parent module: the other three are messages. Battles have units on one
//! side only, so each is over after one tick (R8.15) with every unit alive.

use protocol::event::{EventKind, MatchEndReason, PhaseName, Placing, PointsChange};
use protocol::hash::plan_commitment;
use protocol::match_file::{AttemptStatus, FileEndReason, MatchOutcome, OutReason};
use protocol::message::{
    AiBuilder, Commit, LobbyState, MatchSettings, Phase, PhaseKind, Reveal, Seat, SeatKind, Start,
    Surrender, Welcome,
};
use protocol::plan::encode_round_plan;
use protocol::{GameEvent, MatchId, Message, Nonce};
use sim::data::layout;
use sim::rules::{MatchDecision, apply_plan, begin_round, new_match};
use sim::state::create_battle;
use sim::{
    BattleState, Fx, LayoutId, PlannedPack, RoundPlan, Slot, TeamId, UnitId, UnitKind, Vec2,
    WallLayoutId,
};

use super::super::{Stage, is_decided, receive, settle_round};
use super::{PointsGain, points_decision, points_gained};
use crate::command::Command;
use crate::constants::FLOW_CONSTANTS;
use crate::random::RandomSource;
use crate::session::{Session, SessionConfig};
use crate::view::{MatchEnd, MatchView, OutHow, PhaseView, Place, WentOut};

// ---------------------------------------------------------------------------
// The pure functions.
// ---------------------------------------------------------------------------

/// A pack of `kind` for the player in `slot` of `ffa-4`, the `place`-th of
/// its plan, with its first unit's counter at `counter`: packs stand 60
/// apart down the zone's corner, read from the layout data (section 16.1).
fn pack_at(slot: u8, kind: UnitKind, place: i32, counter: u32) -> PlannedPack {
    let corner = layout(LayoutId::Ffa4).seats[usize::from(slot)]
        .deploy_zone
        .min;
    PlannedPack {
        kind: kind as u8,
        centre: Vec2 {
            x: corner.x + Fx::from_int(100),
            y: corner.y + Fx::from_int(60 + 60 * place),
        },
        rotated: false,
        first_unit_id: UnitId::from_parts(Slot(slot), counter),
    }
}

/// A plan of the packs of `kinds`, in order, for the player in `slot`, who
/// has bought nothing before.
fn plan_of(slot: u8, kinds: &[UnitKind]) -> RoundPlan {
    let mut counter = 1;
    let mut packs = Vec::new();
    for (place, kind) in (0..).zip(kinds) {
        packs.push(pack_at(slot, *kind, place, counter));
        counter += sim::data::pack(*kind).size;
    }
    RoundPlan {
        packs,
        techs: Vec::new(),
        levels: Vec::new(),
    }
}

/// A free-for-all battle at tick 0: slot 0 has a pack of Chaff (18 units)
/// and a Sniper, slot 1 a pack of Strikers (3 units), slot 2 a pack of
/// Artillery (2 units), and slot 3 nothing.
fn battle_of_four() -> BattleState {
    let mut state = new_match(LayoutId::Ffa4, WallLayoutId::NONE);
    begin_round(&mut state);
    for player in &mut state.players {
        player.gold = 300;
    }
    let plans = [
        plan_of(0, &[UnitKind::Chaff, UnitKind::Sniper]),
        plan_of(1, &[UnitKind::Striker]),
        plan_of(2, &[UnitKind::Artillery]),
    ];
    for (slot, plan) in (0..).zip(&plans) {
        apply_plan(&mut state, Slot(slot), plan).expect("a valid plan");
    }
    create_battle(&state, 40)
}

/// The gains as (slot, points) pairs.
fn pairs(gains: &[PointsGain]) -> Vec<(u8, u32)> {
    gains
        .iter()
        .map(|gain| (gain.player.0, gain.points))
        .collect()
}

/// "Every player who was in the battle gains the sum of the unit values
/// (section 12.2) of their own units alive in the final state ... whether
/// one team, none or several were left": 18 x 5 + 100 = 190, 3 x 66 = 198,
/// 2 x 150 = 300, and 0 for the player with no units.
#[test]
fn r16_3_every_player_of_the_battle_gains_the_unit_values_of_their_living_units() {
    let battle = battle_of_four();
    assert_eq!(battle.units.len(), 24);
    assert_eq!(
        pairs(&points_gained(&battle)),
        [(0, 190), (1, 198), (2, 300), (3, 0)]
    );
}

/// "Alive in the final state": a dead unit gives nothing. With 5 Chaff and
/// the Sniper dead, slot 0 has 13 x 5 = 65; with one Striker dead, slot 1
/// has 2 x 66 = 132; with both Artillery dead, slot 2 has 0.
#[test]
fn r16_3_dead_units_give_no_points() {
    let mut battle = battle_of_four();
    let mut chaff_killed = 0;
    let mut striker_killed = false;
    for unit in &mut battle.units {
        let dies = match unit.kind {
            UnitKind::Chaff if chaff_killed < 5 => {
                chaff_killed += 1;
                true
            }
            UnitKind::Striker if !striker_killed => {
                striker_killed = true;
                true
            }
            UnitKind::Sniper | UnitKind::Artillery => true,
            _ => false,
        };
        if dies {
            unit.alive = false;
        }
    }
    assert_eq!(
        pairs(&points_gained(&battle)),
        [(0, 65), (1, 132), (2, 0), (3, 0)]
    );
    for unit in &mut battle.units {
        unit.alive = false;
    }
    assert_eq!(
        pairs(&points_gained(&battle)),
        [(0, 0), (1, 0), (2, 0), (3, 0)]
    );
}

/// "Units spawned by Scavenge counting as Chaff": a spawned unit is worth 5
/// to its owner, whatever its kind field says.
#[test]
fn r16_3_a_spawned_unit_counts_as_chaff() {
    let mut battle = battle_of_four();
    let mut spawned = battle
        .units
        .iter()
        .find(|unit| unit.kind == UnitKind::Artillery)
        .expect("an Artillery unit of slot 2")
        .clone();
    spawned.id = UnitId::spawned(Slot(2), 1);
    assert!(spawned.id.is_spawned());
    battle.units.push(spawned);
    assert_eq!(
        pairs(&points_gained(&battle)),
        [(0, 190), (1, 198), (2, 305), (3, 0)]
    );
}

/// "Every player who was in the battle": a player who is out is not in a
/// later battle (R8.14), and has no item.
#[test]
fn r16_3_a_player_who_was_not_in_the_battle_gains_nothing() {
    let mut state = new_match(LayoutId::Ffa4, WallLayoutId::NONE);
    begin_round(&mut state);
    apply_plan(&mut state, Slot(2), &plan_of(2, &[UnitKind::Sniper])).expect("a valid plan");
    sim::rules::put_out(&mut state, Slot(2));
    let battle = create_battle(&state, 40);
    assert_eq!(pairs(&points_gained(&battle)), [(0, 0), (1, 0), (3, 0)]);
}

/// Four players, each a team of their own, with these points.
fn standing(points: [u32; 4]) -> Vec<(TeamId, u32)> {
    (0..)
        .zip(points)
        .map(|(team, p)| (TeamId(team), p))
        .collect()
}

/// "Then, if any player has 3,000 points or more ...": below 3,000 the
/// match goes on, a shared lead included.
#[test]
fn r16_3_below_3000_points_the_match_goes_on() {
    assert_eq!(points_decision(&[], 3_000), MatchDecision::Undecided);
    assert_eq!(
        points_decision(&standing([0, 0, 0, 0]), 3_000),
        MatchDecision::Undecided
    );
    assert_eq!(
        points_decision(&standing([2_999, 100, 2_999, 0]), 3_000),
        MatchDecision::Undecided
    );
}

/// "... the player with the most points wins the match": at exactly 3,000,
/// and with two players past it, the one with more.
#[test]
fn r16_3_at_3000_points_the_player_with_the_most_wins() {
    assert_eq!(
        points_decision(&standing([10, 3_000, 2_999, 0]), 3_000),
        MatchDecision::Won(TeamId(1))
    );
    assert_eq!(
        points_decision(&standing([3_000, 0, 3_001, 2_000]), 3_000),
        MatchDecision::Won(TeamId(2))
    );
    // A tie below the lead changes nothing.
    assert_eq!(
        points_decision(&standing([500, 500, 500, 3_400]), 3_000),
        MatchDecision::Won(TeamId(3))
    );
}

/// "If two or more share the most, the match is a draw with no winner."
#[test]
fn r16_3_a_shared_lead_at_3000_or_more_is_a_draw() {
    assert_eq!(
        points_decision(&standing([3_000, 3_000, 0, 0]), 3_000),
        MatchDecision::Draw
    );
    assert_eq!(
        points_decision(&standing([3_120, 2_000, 3_120, 3_120]), 3_000),
        MatchDecision::Draw
    );
}

// ---------------------------------------------------------------------------
// The match flow of one client of four.
// ---------------------------------------------------------------------------

/// The match ID of the host's `Start`.
const ID: MatchId = MatchId([0x40; 16]);

/// The Result screen's 10 s, in the unit of the clock.
const RESULT_MS: u64 = FLOW_CONSTANTS.result_screen_ms as u64;

/// The nonce the player in `slot` reveals with, in these tests.
fn nonce_of(slot: u8) -> Nonce {
    Nonce([slot + 0x10; 32])
}

/// A random source that counts up from 0 (R5.3).
struct CountingSource(u8);

impl RandomSource for CountingSource {
    fn fill(&mut self, bytes: &mut [u8]) {
        for byte in bytes {
            *byte = self.0;
            self.0 = self.0.wrapping_add(1);
        }
    }
}

/// A free-for-all lobby of four people, all ready.
fn lobby_of_four() -> LobbyState {
    LobbyState {
        layout: LayoutId::Ffa4 as u8,
        settings: MatchSettings {
            walls: 0,
            draft_ban: false,
            ai_builder: AiBuilder::Random,
            ..MatchSettings::online_start()
        },
        seats: (0..4)
            .map(|slot| Seat {
                slot,
                kind: SeatKind::Person,
                name: format!("Player {}", slot + 1),
                colour: slot + 1,
                ready: true,
            })
            .collect(),
    }
}

/// The session of the joiner in slot 1, with its fake clock and every game
/// event its updates returned.
struct Client {
    session: Session,
    now_ms: u64,
    events: Vec<GameEvent>,
}

impl Client {
    /// The joiner in Build 1 of a free-for-all without walls or draft/ban.
    fn in_build_1() -> Client {
        let config = SessionConfig {
            game_version: "0.3.0".to_string(),
            corrupt_tick: None,
        };
        let mut client = Client {
            session: Session::new(config, Box::new(CountingSource(0))),
            now_ms: 1_000,
            events: Vec::new(),
        };
        client.hear(Message::Welcome(Welcome {
            from: 0,
            your_slot: 1,
            lobby: lobby_of_four(),
        }));
        client.hear(Message::Start(Start {
            from: 0,
            match_id: ID,
            lobby: lobby_of_four(),
        }));
        client.hear_phase(1, PhaseKind::Build);
        client.step(0);
        assert_eq!(client.phase(), PhaseName::Build);
        client
    }

    /// A message arrives.
    fn hear(&mut self, message: Message) {
        receive(&mut self.session, &message);
    }

    /// The host's `Phase` for attempt 0 of `round` arrives.
    fn hear_phase(&mut self, round: u32, phase: PhaseKind) {
        self.hear(Message::Phase(Phase {
            from: 0,
            round,
            attempt: 0,
            phase,
        }));
    }

    /// Lets `dt_ms` pass and updates once.
    fn step(&mut self, dt_ms: u64) {
        self.now_ms += dt_ms;
        let output = self.session.update(self.now_ms, Vec::new());
        self.events.extend(output.game_events);
    }

    /// What the match view shows, through `read`.
    fn in_match<R>(&self, read: impl FnOnce(&MatchView<'_>) -> R) -> R {
        match self.session.view().place {
            Place::Match(view) => read(&view),
            other => panic!("the session is not in a match: {other:?}"),
        }
    }

    fn phase(&self) -> PhaseName {
        self.in_match(|view| view.phase.name())
    }

    /// Every player's points, in slot order, as the view shows them.
    fn points(&self) -> Vec<u32> {
        self.in_match(|view| view.players.iter().map(|player| player.points).collect())
    }

    /// The points of the Result screen: (before, after) in slot order.
    fn result_points(&self) -> Vec<(u32, u32)> {
        self.in_match(|view| match &view.phase {
            PhaseView::Result(result) => result
                .points
                .expect("a free-for-all shows points")
                .iter()
                .map(|change| (change.before, change.after))
                .collect(),
            other => panic!("not on the Result screen: {other:?}"),
        })
    }

    /// The slots of the players who are out.
    fn out(&self) -> Vec<u8> {
        self.in_match(|view| {
            view.state
                .players
                .iter()
                .filter(|player| player.out)
                .map(|player| player.slot.0)
                .collect()
        })
    }

    /// How the match ended.
    fn game_over(&self) -> MatchEnd {
        self.in_match(|view| match &view.phase {
            PhaseView::GameOver(over) => over.end,
            other => panic!("not on Game over: {other:?}"),
        })
    }

    /// Sets every player's points by hand, as if earlier rounds had given
    /// them.
    fn set_points(&mut self, points: [u32; 4]) {
        let Stage::Match(game) = &mut self.session.flow.stage else {
            panic!("the session is not in a match");
        };
        for (player, points) in game.players.iter_mut().zip(points) {
            player.points = points;
        }
    }

    /// Plays the plan exchange of `round`: the local player locks in an
    /// empty plan, and each of `others` commits to their plan and then
    /// reveals it. The battle begins with the last reveal (R7.9), at tick 0.
    fn exchange(&mut self, round: u32, others: &[(u8, RoundPlan)]) {
        assert_eq!(self.session.command(Command::LockIn), Ok(()));
        for (slot, plan) in others {
            let bytes = encode_round_plan(plan);
            let commitment = plan_commitment(
                &ID,
                round,
                0,
                PhaseKind::Build,
                *slot,
                &nonce_of(*slot),
                &bytes,
            );
            self.hear(Message::Commit(Commit {
                from: *slot,
                round,
                attempt: 0,
                phase: PhaseKind::Build,
                commitment,
            }));
        }
        for (slot, plan) in others {
            self.hear(Message::Reveal(Reveal {
                from: *slot,
                round,
                attempt: 0,
                phase: PhaseKind::Build,
                nonce: nonce_of(*slot),
                plan: encode_round_plan(plan),
            }));
        }
        assert_eq!(self.phase(), PhaseName::Battle);
    }

    /// Runs the battle, which is over after one tick, to its Result screen.
    fn fight(&mut self) {
        self.step(34);
        assert_eq!(self.phase(), PhaseName::Result);
    }

    /// The round on the Result screen is confirmed with `status` (section
    /// 7.5), and the events of it are collected.
    fn settle(&mut self, status: AttemptStatus) {
        settle_round(&mut self.session, status);
        self.step(0);
    }

    /// The `points` and `lp` of the last `round_result` written.
    fn last_round_result(&self) -> (Option<Vec<PointsChange>>, usize) {
        self.events
            .iter()
            .rev()
            .find_map(|event| match &event.kind {
                EventKind::RoundResult { points, lp, .. } => Some((points.clone(), lp.len())),
                _ => None,
            })
            .expect("a round_result")
    }

    /// The placings of `match_ended`, as (player, place) pairs. Game
    /// over's view holds the same list, for its placings table (section
    /// 16.7).
    fn placings(&self) -> Vec<(u8, u8)> {
        let logged = self
            .events
            .iter()
            .find_map(|event| match &event.kind {
                EventKind::MatchEnded { placings, .. } => Some(placings.clone()),
                _ => None,
            })
            .expect("a match_ended");
        let shown = self.in_match(|view| match &view.phase {
            PhaseView::GameOver(over) => over.placings.to_vec(),
            other => panic!("not on Game over: {other:?}"),
        });
        assert_eq!(shown, logged, "Game over's view shows the placings logged");
        logged
            .iter()
            .map(|Placing { player, place }| (player.0, *place))
            .collect()
    }

    /// How each player went out, as the view shows it, in slot order.
    fn went_out(&self) -> Vec<Option<WentOut>> {
        self.in_match(|view| view.players.iter().map(|player| player.went_out).collect())
    }
}

/// The other three players' plans of a round in which the player in `slot`
/// buys the packs of `kinds` and the others nothing.
fn only(slot: u8, kinds: &[UnitKind]) -> Vec<(u8, RoundPlan)> {
    [0, 2, 3]
        .into_iter()
        .map(|other| {
            let plan = if other == slot {
                plan_of(other, kinds)
            } else {
                RoundPlan::default()
            };
            (other, plan)
        })
        .collect()
}

/// One `points` item of `round_result`.
fn change(player: u8, before: u32, after: u32) -> PointsChange {
    PointsChange {
        player: Slot(player),
        before,
        after,
    }
}

/// R16.3: "Every player starts with 0 points. After each round that counts
/// (R7.12), every player who was in the battle gains the sum of the unit
/// values ... of their own units alive in the final state." Slot 0 fields a
/// pack of Chaff and a Sniper against nobody: 18 x 5 + 100 = 190.
///
/// "In a free-for-all no player has LP, R8.16's LP losses and R8.30's rule
/// on 0 LP do not apply": the result holds no losses, `round_result` has an
/// empty `lp` list (section 16.9), and nobody is out.
#[test]
fn r16_3_a_round_that_counts_gives_points_and_takes_no_life_points() {
    let mut client = Client::in_build_1();
    assert_eq!(client.points(), [0, 0, 0, 0]);
    client.exchange(1, &only(0, &[UnitKind::Chaff, UnitKind::Sniper]));
    client.fight();

    // Until the round is verified nothing is gained.
    assert_eq!(client.points(), [0, 0, 0, 0]);
    assert_eq!(client.result_points(), [(0, 0); 4]);
    client.in_match(|view| match &view.phase {
        PhaseView::Result(result) => {
            assert_eq!(result.result.winner_team, Some(TeamId(0)));
            assert!(result.result.lp_losses.is_empty());
            assert!(result.lp.is_empty());
        }
        other => panic!("not on the Result screen: {other:?}"),
    });

    client.settle(AttemptStatus::Verified);
    assert_eq!(client.points(), [190, 0, 0, 0]);
    assert_eq!(client.result_points(), [(0, 190), (0, 0), (0, 0), (0, 0)]);
    let (points, lp_items) = client.last_round_result();
    assert_eq!(
        points,
        Some(vec![
            change(0, 0, 190),
            change(1, 0, 0),
            change(2, 0, 0),
            change(3, 0, 0),
        ])
    );
    assert_eq!(lp_items, 0);
    assert!(client.out().is_empty());
    client.in_match(|view| {
        assert!(view.state.players.iter().all(|player| player.lp == 3_000));
    });
    assert!(!is_decided(&client.session));

    // Nobody has 3,000 points: the next round begins.
    client.step(RESULT_MS);
    client.hear_phase(2, PhaseKind::Build);
    assert_eq!(client.phase(), PhaseName::Build);
    assert_eq!(client.points(), [190, 0, 0, 0]);
}

/// "After each round that counts (R7.12)": a round that is not verified or
/// not confirmed gives no points, and `round_result` says so with `after`
/// equal to `before`.
#[test]
fn r16_3_a_round_that_does_not_count_gives_no_points() {
    for status in [AttemptStatus::NotVerified, AttemptStatus::NotConfirmed] {
        let mut client = Client::in_build_1();
        client.set_points([40, 30, 20, 10]);
        client.exchange(1, &only(0, &[UnitKind::Sniper]));
        client.fight();
        client.settle(status);
        assert_eq!(client.points(), [40, 30, 20, 10], "{status:?}");
        assert_eq!(
            client.result_points(),
            [(40, 40), (30, 30), (20, 20), (10, 10)],
            "{status:?}"
        );
        let (points, _) = client.last_round_result();
        assert_eq!(
            points,
            Some(vec![
                change(0, 40, 40),
                change(1, 30, 30),
                change(2, 20, 20),
                change(3, 10, 10),
            ]),
            "{status:?}"
        );
    }
}

/// "A player who surrenders or forfeits is out at once and keeps their
/// points." "A player who surrenders ... while a battle runs was in that
/// battle and still gains its points when the round counts": slot 0
/// surrenders at tick 0 with a Sniper on the field (100). In the next round
/// they are not in the battle (R8.14) and gain nothing more, and their item
/// stays in the `points` list.
#[test]
fn r16_3_a_player_who_surrenders_during_a_battle_still_gains_its_points_and_keeps_them() {
    let mut client = Client::in_build_1();
    client.exchange(1, &only(0, &[UnitKind::Sniper]));
    client.hear(Message::Surrender(Surrender { from: 0 }));
    assert_eq!(client.out(), [0]);
    // Three players are left: the match goes on.
    assert_eq!(client.phase(), PhaseName::Battle);
    client.fight();
    client.settle(AttemptStatus::Verified);
    assert_eq!(client.points(), [100, 0, 0, 0]);

    client.step(RESULT_MS);
    client.hear_phase(2, PhaseKind::Build);
    assert_eq!(client.phase(), PhaseName::Build);
    let others = [
        (2, plan_of(2, &[UnitKind::Striker])),
        (3, RoundPlan::default()),
    ];
    client.exchange(2, &others);
    client.fight();
    client.settle(AttemptStatus::Verified);
    // 3 x 66 = 198 for slot 2; slot 0's Sniper is not in this battle.
    assert_eq!(client.points(), [100, 0, 198, 0]);
    let (points, _) = client.last_round_result();
    assert_eq!(
        points,
        Some(vec![
            change(0, 100, 100),
            change(1, 0, 0),
            change(2, 0, 198),
            change(3, 0, 0),
        ])
    );
    assert_eq!(client.out(), [0]);
}

/// "Then, if any player has 3,000 points or more, the player with the most
/// points wins the match." Slot 0 stands at 2,950 and gains a Sniper's 100;
/// slot 2 stands at 2,990 and gains nothing. The match ends when the Result
/// screen is done, with the reason `lp` and nobody named as out; R16.11
/// places the players by points.
#[test]
fn r16_3_the_first_player_to_reach_3000_points_wins() {
    let mut client = Client::in_build_1();
    client.set_points([2_950, 0, 2_990, 10]);
    client.exchange(1, &only(0, &[UnitKind::Sniper]));
    client.fight();
    assert!(!is_decided(&client.session));
    client.settle(AttemptStatus::Verified);
    assert_eq!(client.points(), [3_050, 0, 2_990, 10]);
    // The Result screen is still up, and the match is decided: no next
    // build phase follows from it (R7.7).
    assert_eq!(client.phase(), PhaseName::Result);
    assert!(is_decided(&client.session));

    client.step(RESULT_MS);
    client.step(0);
    assert_eq!(
        client.game_over(),
        MatchEnd {
            outcome: MatchOutcome::Won,
            winner_team: Some(TeamId(0)),
            reason: FileEndReason::LifePoints,
            out_slot: None,
            out_reason: OutReason::None,
            round: 1,
        }
    );
    assert_eq!(client.placings(), [(0, 1), (2, 2), (3, 3), (1, 4)]);
    assert!(client.events.iter().any(|event| matches!(
        event.kind,
        EventKind::MatchEnded {
            reason: MatchEndReason::Lp,
            ..
        }
    )));
    assert!(client.out().is_empty());
}

/// "If two or more share the most, the match is a draw with no winner."
/// Slot 0 reaches 3,000 with a Sniper's 100; slot 2's points are set by
/// hand to the same 3,000, as if it had gained them in this round too.
/// R16.11: they share first place.
#[test]
fn r16_3_a_shared_lead_at_3000_is_a_draw_with_no_winner() {
    let mut client = Client::in_build_1();
    client.exchange(1, &only(0, &[UnitKind::Sniper]));
    client.fight();
    client.set_points([2_900, 700, 3_000, 0]);
    client.settle(AttemptStatus::Verified);
    assert_eq!(client.points(), [3_000, 700, 3_000, 0]);

    client.step(RESULT_MS);
    client.step(0);
    assert_eq!(
        client.game_over(),
        MatchEnd {
            outcome: MatchOutcome::Draw,
            winner_team: None,
            reason: FileEndReason::LifePoints,
            out_slot: None,
            out_reason: OutReason::None,
            round: 1,
        }
    );
    assert_eq!(client.placings(), [(0, 1), (2, 1), (1, 3), (3, 4)]);
}

/// "The test of 3,000 and of the most points is made over every player,
/// whoever is out": slot 0 surrenders during the battle that takes them
/// from 2,950 to 3,050, and wins the match on points all the same, on
/// whichever side of the round's end the surrender reached this client.
#[test]
fn r16_3_a_player_who_is_out_counts_in_the_test_of_3000() {
    let mut client = Client::in_build_1();
    client.set_points([2_950, 0, 0, 0]);
    client.exchange(1, &only(0, &[UnitKind::Sniper]));
    client.hear(Message::Surrender(Surrender { from: 0 }));
    client.fight();
    client.settle(AttemptStatus::Verified);
    assert_eq!(client.points(), [3_050, 0, 0, 0]);
    client.step(RESULT_MS);
    client.step(0);
    let end = client.game_over();
    assert_eq!(end.outcome, MatchOutcome::Won);
    assert_eq!(end.winner_team, Some(TeamId(0)));
    assert_eq!(end.reason, FileEndReason::LifePoints);
    assert_eq!(client.placings(), [(0, 1), (1, 2), (2, 2), (3, 2)]);
}

/// The same surrender as above, reaching this client after the round's
/// end: the points and the winner are the same.
#[test]
fn r16_3_a_surrender_heard_after_the_round_gives_the_same_points_and_winner() {
    let mut client = Client::in_build_1();
    client.set_points([2_950, 0, 0, 0]);
    client.exchange(1, &only(0, &[UnitKind::Sniper]));
    client.fight();
    client.settle(AttemptStatus::Verified);
    client.hear(Message::Surrender(Surrender { from: 0 }));
    assert_eq!(client.points(), [3_050, 0, 0, 0]);
    client.step(RESULT_MS);
    client.step(0);
    let end = client.game_over();
    assert_eq!(end.outcome, MatchOutcome::Won);
    assert_eq!(end.winner_team, Some(TeamId(0)));
    assert_eq!(end.reason, FileEndReason::LifePoints);
    assert_eq!(client.placings(), [(0, 1), (1, 2), (2, 2), (3, 2)]);
}

/// "When one player is left in the match, that player wins": the other
/// three surrender one after another. R16.11: "the winner is always alone
/// in first place", whatever the points of those who went out.
#[test]
fn r16_3_the_last_player_left_wins_whatever_the_points() {
    let mut client = Client::in_build_1();
    client.set_points([500, 20, 900, 20]);
    client.hear(Message::Surrender(Surrender { from: 2 }));
    client.hear(Message::Surrender(Surrender { from: 0 }));
    assert_eq!(client.phase(), PhaseName::Build);
    assert_eq!(client.out(), [0, 2]);
    client.hear(Message::Surrender(Surrender { from: 3 }));
    client.step(0);
    assert_eq!(
        client.game_over(),
        MatchEnd {
            outcome: MatchOutcome::Won,
            winner_team: Some(TeamId(1)),
            reason: FileEndReason::Surrender,
            out_slot: Some(Slot(3)),
            out_reason: OutReason::None,
            round: 1,
        }
    );
    // They keep their points, and are placed by them below the winner.
    assert_eq!(client.points(), [500, 20, 900, 20]);
    assert_eq!(client.placings(), [(1, 1), (2, 2), (0, 3), (3, 4)]);
    // Section 16.7: Game over says how each went out, "surrendered in
    // round n"; the winner never went out.
    let surrendered = Some(WentOut {
        round: 1,
        how: OutHow::Surrender,
    });
    assert_eq!(
        client.went_out(),
        [surrendered, None, surrendered, surrendered]
    );
}

// ---------------------------------------------------------------------------
// Plans of a player who goes out during the exchange (R7.9, Q316).
// ---------------------------------------------------------------------------

impl Client {
    /// The local player locks in an empty plan and every other player
    /// commits to an empty plan: the Reveal state begins.
    fn all_committed(&mut self, round: u32) {
        assert_eq!(self.session.command(Command::LockIn), Ok(()));
        for slot in [0, 2, 3] {
            let commitment = plan_commitment(
                &ID,
                round,
                0,
                PhaseKind::Build,
                slot,
                &nonce_of(slot),
                &encode_round_plan(&RoundPlan::default()),
            );
            self.hear(Message::Commit(Commit {
                from: slot,
                round,
                attempt: 0,
                phase: PhaseKind::Build,
                commitment,
            }));
        }
        assert_eq!(self.phase(), PhaseName::Reveal);
    }

    /// The `Reveal` of the player in `slot`, with an empty plan.
    fn hear_empty_reveal(&mut self, round: u32, slot: u8) {
        self.hear(Message::Reveal(Reveal {
            from: slot,
            round,
            attempt: 0,
            phase: PhaseKind::Build,
            nonce: nonce_of(slot),
            plan: encode_round_plan(&RoundPlan::default()),
        }));
    }

    /// The players whose plans were gone through, from `plan_revealed`.
    fn revealed(&mut self) -> Vec<u8> {
        self.step(0);
        self.events
            .iter()
            .filter_map(|event| match &event.kind {
                EventKind::PlanRevealed { player, .. } => Some(player.0),
                _ => None,
            })
            .collect()
    }
}

/// R7.9 (Q316): "A `Commit` or `Reveal` that arrives from a player who is
/// out by then is ignored." Slot 3 surrenders, and its `Reveal` comes after
/// the surrender: it is not gone through, so this client resolves the round
/// as a client that resolved before that `Reveal` arrived does.
#[test]
fn r7_9_a_reveal_heard_after_its_sender_is_out_is_ignored() {
    let mut client = Client::in_build_1();
    client.all_committed(1);
    client.hear_empty_reveal(1, 0);
    client.hear(Message::Surrender(Surrender { from: 3 }));
    client.hear_empty_reveal(1, 3);
    assert_eq!(client.phase(), PhaseName::Reveal);
    client.hear_empty_reveal(1, 2);
    assert_eq!(client.phase(), PhaseName::Battle);
    assert_eq!(client.revealed(), [0, 1, 2]);
}

/// R7.9 (Q316): "A plan revealed before its player went out stays and is
/// applied with the others." treemom: "the board should still arrive to
/// everyone, and then the surrender."
#[test]
fn r7_9_a_plan_revealed_before_its_player_went_out_stays() {
    let mut client = Client::in_build_1();
    client.all_committed(1);
    client.hear_empty_reveal(1, 0);
    client.hear_empty_reveal(1, 3);
    client.hear(Message::Surrender(Surrender { from: 3 }));
    client.hear_empty_reveal(1, 2);
    assert_eq!(client.phase(), PhaseName::Battle);
    assert_eq!(client.revealed(), [0, 1, 2, 3]);
}
