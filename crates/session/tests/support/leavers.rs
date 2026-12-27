//! Matches of the larger battles in which a person leaves mid-round and the
//! match goes on, played by sessions on the in-memory transport to Game
//! over (SPECS.md section 16.9, A134).
//!
//! The match file of such a match records each round's pairs and who was
//! out when each attempt's battle was created, so a replay of the file
//! matches the match. The tests of `session`, of the harness and of the
//! game's replay each play these matches and read what they need: the file
//! a client wrote, and what Game over showed.

use net::DelayModel;
use protocol::event::{EventKind, PhaseName};
use protocol::hash::plan_commitment;
use protocol::match_file::{AttemptStatus, FileRound};
use protocol::message::{self as wire, PhaseKind};
use protocol::{MatchFile, Message, Nonce};
use sim::data::{Asks, CardCategory, CardCost, card_row, techs_for};
use sim::rules::{MatchState, Offer, validate_plan};
use sim::{LayoutId, PackId, Slot, UnitKind};

use super::super::api::draft::DraftEdit;
use super::super::api::replay::{Stepper, stop_tick};
use super::super::api::view::{Confirmation, PhaseView};
use super::super::api::{Command, SessionConfig};
use super::{FRAME_MS, Seeded, Table, VERSION, Wire, config, first_that_gives, fixed_delay};

/// The tick at which client 3 of [`free_for_all_with_a_leaver`] corrupts
/// its battles (section 13.7): late enough that a battle of one army, over
/// at once, never reaches it.
pub const CORRUPT_TICK: u32 = 20;

/// What Game over of a live match showed on client 0, and the match file
/// that client wrote at the end.
pub struct LiveEnd {
    /// The file written at Game over.
    pub file: MatchFile,
    /// Every player's life points, in slot order.
    pub life_points: Vec<i32>,
    /// Every player's points, in slot order.
    pub points: Vec<u32>,
    /// The players who were out, in slot order.
    pub out: Vec<u8>,
    /// `match_ended`'s placings, as (player, place).
    pub placings: Vec<(u8, u8)>,
}

/// The players who are out as `client` holds the match, in slot order.
pub fn out_on(table: &Table, client: usize) -> Vec<u8> {
    table.in_match(client, |view| {
        let mut out: Vec<u8> = view
            .state
            .players
            .iter()
            .filter(|player| player.out)
            .map(|player| player.slot.0)
            .collect();
        out.sort_unstable();
        out
    })
}

/// What client 0 of a table whose match is over showed and wrote.
pub fn live_end(table: &Table) -> LiveEnd {
    let client = &table.clients[0];
    let file = client.files.last().expect("a file at Game over").clone();
    let placings = client
        .events
        .iter()
        .find_map(|event| match &event.kind {
            EventKind::MatchEnded { placings, .. } => Some(
                placings
                    .iter()
                    .map(|placing| (placing.player.0, placing.place))
                    .collect(),
            ),
            _ => None,
        })
        .expect("match_ended");
    let (life_points, points) = table.in_match(0, |view| {
        let mut players: Vec<(Slot, i32)> = view
            .state
            .players
            .iter()
            .map(|player| (player.slot, player.lp))
            .collect();
        players.sort_by_key(|(slot, _)| *slot);
        (
            players.iter().map(|(_, lp)| *lp).collect(),
            view.players.iter().map(|player| player.points).collect(),
        )
    });
    LiveEnd {
        file,
        life_points,
        points,
        out: out_on(table, 0),
        placings,
    }
}

/// A lobby on `layout` with a person in every seat, started: client n is in
/// slot n, in Build 1.
fn started(seed: u64, delay: DelayModel, layout: LayoutId, configs: Vec<SessionConfig>) -> Table {
    started_drawing_from(None, seed, delay, layout, configs)
}

/// As [`started`], with the host's random bytes from `source`, where one is
/// given: another match ID and other nonces, and so other offers (R20.4).
fn started_drawing_from(
    source: Option<Seeded>,
    seed: u64,
    delay: DelayModel,
    layout: LayoutId,
    configs: Vec<SessionConfig>,
) -> Table {
    let mut table = Table::new(seed);
    table.network.set_delay(delay);
    let mut configs = configs.into_iter();
    let config = configs.next().expect("a config for the host");
    let host = match source {
        Some(source) => table.add_drawing_from(config, source),
        None => table.add_with(config),
    };
    let invite = table.host(host, "Player 1");
    table.ok(host, Command::SetLayout(layout));
    for (n, config) in (2..).zip(configs) {
        let client = table.add_with(config);
        table.join(client, &invite, &format!("Player {n}"));
    }
    table.start();
    for client in 0..table.clients.len() {
        assert_eq!(table.phase(client), Some(PhaseName::Build));
        assert_eq!(
            table.in_match(client, |view| (view.state.layout, view.local_slot)),
            (layout, Slot(client as u8))
        );
    }
    table
}

/// Every player still in locks in, and the round is fought until every
/// client's Result screen is final.
fn fight(table: &mut Table) {
    table.lock_in_all();
    table.until_results_final(400_000);
}

/// The player of `client` surrenders, and every client is stepped until it
/// holds exactly `out` as out.
fn surrender(table: &mut Table, client: usize, out: &[u8]) {
    table.ok(client, Command::Surrender);
    let clients = table.clients.len();
    table.until(FRAME_MS, 5_000, "the surrender everywhere", |table| {
        (0..clients).all(|client| table.end(client).is_some() || out_on(table, client) == out)
    });
}

/// Steps until every client is on Game over.
fn until_game_over(table: &mut Table) {
    let clients = table.clients.len();
    table.until(FRAME_MS, 5_000, "game over everywhere", |table| {
        (0..clients).all(|client| table.end(client).is_some())
    });
    table.step(FRAME_MS);
}

/// The confirmation of the Result screen of every client, which all share.
fn confirmation(table: &Table) -> Confirmation {
    let shown = table.result(0).expect("a Result screen").0;
    for client in 0..table.clients.len() {
        assert_eq!(
            table.result(client).map(|(confirmation, _)| confirmation),
            Some(shown),
            "client {client}"
        );
    }
    shown
}

/// What a caller does at the start of a build phase of one of the matches
/// here, from Build 2 on: read what the clients hold, or have a client edit
/// its draft. Every client still in is in the build phase, and nobody has
/// locked in.
pub type AtBuild<'a> = &'a mut dyn FnMut(&mut Table);

/// What a caller needs of one of the matches here when Build 2 starts, such
/// as a certain card in its offer: the match is played with other random
/// bytes of the host until it is so ([`first_that_gives`]).
pub type Suits<'a> = &'a dyn Fn(&Table) -> bool;

/// Nothing is done at the start of a build phase.
fn nothing(_: &mut Table) {}

/// The offer of a build phase as the clients of a live match held it
/// (R20.4).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct LiveOffer {
    /// The round the build phase is of.
    pub round: u32,
    /// The players who were out, as client 0 holds the match.
    pub out: Vec<u8>,
    /// The offer in the match state of every client whose player is still
    /// in, with the client's number, which is its slot.
    pub held: Vec<(usize, Option<Offer>)>,
}

impl LiveOffer {
    /// The one offer every client still in holds: "Every player of the
    /// match is offered the same four (A203), and every client works the
    /// offer out itself".
    pub fn of_all(&self) -> Option<Offer> {
        let (_, first) = self.held.first().expect("a client still in");
        for (client, offer) in &self.held {
            assert_eq!(offer, first, "round {}, client {client}", self.round);
        }
        first.clone()
    }
}

/// The offer of the build phase the table is in, as each client still in
/// holds it.
pub fn live_offer(table: &Table) -> LiveOffer {
    let out = out_on(table, 0);
    let round = table.in_match(0, |view| view.state.round);
    let held = (0..table.clients.len())
        .filter(|client| !out.contains(&(*client as u8)))
        .map(|client| {
            assert_eq!(
                table.phase(client),
                Some(PhaseName::Build),
                "client {client}"
            );
            let (their_round, offer) =
                table.in_match(client, |view| (view.state.round, view.state.offer.clone()));
            assert_eq!(their_round, round, "client {client}");
            (client, offer)
        })
        .collect();
    LiveOffer { round, out, held }
}

/// The gold the client's draft leaves (R8.22 step 5), in a build phase.
pub fn gold_left(table: &Table, client: usize) -> u32 {
    table.in_match(client, |view| match &view.phase {
        PhaseView::Build(build) => {
            validate_plan(view.state, view.local_slot, build.plan).expect("a draft is valid")
        }
        other => panic!("client {client} is not in a build phase: {other:?}"),
    })
}

/// The offer of every round of `file` as `session`'s stepper works it out
/// (section 13.3: "a replay works each round's offer out again from the
/// match ID, the nonces and the attempts the file holds, and from the
/// round's `out_at_build`"), each with its round.
pub fn stepped_offers(file: &MatchFile) -> Vec<(u32, Option<Offer>)> {
    let mut offers = Vec::new();
    step_through(file, |round, state| {
        offers.push((round, state.offer.clone()))
    });
    offers
}

/// The match state of `session`'s stepper after the last round of `file`,
/// every attempt of which is run and counted on the way, as a replay does.
/// `begun` gets each round's number with the state its plans left.
pub fn step_through(file: &MatchFile, mut begun: impl FnMut(u32, &MatchState)) -> MatchState {
    let mut stepper = Stepper::start(file, None).expect("a known layout");
    for file_round in &file.rounds {
        let round = stepper.begin_round(file_round).expect("rounds in order");
        begun(file_round.round, stepper.state());
        for held in &file_round.attempts {
            let mut boards = stepper
                .attempt_boards(&round, held)
                .expect("a round with a battle");
            for board in &mut boards {
                board.run.run_to(stop_tick(held), |_| {});
            }
            if held.status != AttemptStatus::NotFinished {
                let fought: Vec<_> = boards
                    .iter()
                    .map(|board| (board.pair, board.run.battle()))
                    .collect();
                stepper.count_attempt(held.status, &fought);
            }
        }
    }
    stepper.state().clone()
}

/// The offer `session`'s stepper works out for the round after the last
/// one `file` holds, when that round's `out_at_build` is `out_at_build`:
/// what a replay makes of the file a client has written when a build phase
/// starts. The round has no plans, no attempts and no pairs, which is
/// enough to work its offer out in every mode.
pub fn next_offer(file: &MatchFile, out_at_build: &[u8]) -> Option<Offer> {
    next_build(file, out_at_build).offer
}

/// The stepper's match state when the build phase after the last round of
/// `file` starts, as [`next_offer`] reaches it.
pub fn next_build(file: &MatchFile, out_at_build: &[u8]) -> MatchState {
    let round = file.rounds.last().map_or(1, |last| last.round + 1);
    let mut with_next = file.clone();
    with_next.rounds.push(FileRound {
        round,
        plans: Vec::new(),
        pairs: Vec::new(),
        attempts: Vec::new(),
        out_at_build: out_at_build.to_vec(),
    });
    step_through(&with_next, |_, _| {})
}

/// A card of an offer that a test has a client take: its position (R20.8:
/// 1 to 4) and, for a card that asks for a pack, the pack named.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Take {
    /// The card's position in the offer.
    pub position: u8,
    /// The pack chosen, for a card that asks for one.
    pub pack: Option<PackId>,
}

/// In a build phase with an offer, a card with which the offer a replay
/// works out for the round decides whether the plan of `client` is valid:
/// one of [`takes_for_whole_hundreds`] in the offer the clients hold, where the
/// offer the file `tamper` makes of what client 0 has written so far holds
/// a card that costs more, and brings no drop to sell, or that asks for
/// something else; `None` when the two
/// offers have no such position. `out_at_build` is who was out when the
/// build phase started, and `tampered_out` who the tampered file says was.
///
/// When the client takes that card and spends all its gold
/// ([`take_card_and_spend_all`]), the plan is valid with the offer of the
/// match and paid for to the last piece of gold; with the other offer it
/// cannot be paid for (R8.22 step 5) or names a choice its card does not
/// ask for (step 0), and the player forfeits (R7.11). A replay that prints
/// nothing of an offer shows a wrong one that way.
pub fn card_only_the_right_offer_allows(
    table: &Table,
    client: usize,
    out_at_build: &[u8],
    tampered_out: &[u8],
    tamper: impl Fn(&mut MatchFile),
) -> Option<Take> {
    let live = live_offer(table).of_all().expect("a round with an offer");
    let so_far = table.clients[0]
        .files
        .last()
        .expect("the file of the round before")
        .clone();
    assert_eq!(next_offer(&so_far, out_at_build).as_ref(), Some(&live));
    let mut tampered = so_far;
    tamper(&mut tampered);
    let other = next_offer(&tampered, tampered_out).expect("a round with an offer");
    takes_for_whole_hundreds(table, client)
        .into_iter()
        .find(|take| {
            let (Some(ours), Some(theirs)) = (live.at(take.position), other.at(take.position))
            else {
                return false;
            };
            let (ours, theirs) = (card_row(ours.card), card_row(theirs.card));
            // A drop the plan does not hold was sold (R8.22), and its gold
            // would pay for a dearer drop card.
            let sells_a_drop = theirs.category == CardCategory::UnitDrop;
            let dearer = match (ours.cost, theirs.cost) {
                (CardCost::Gold(ours), CardCost::Gold(theirs)) => theirs > ours && !sells_a_drop,
                _ => false,
            };
            dearer || theirs.asks != ours.asks
        })
}

/// Turns one bit of the nonce `slot` revealed in the last round of `file`:
/// `bit` counts from the lowest bit of the first byte, and those past the
/// last start again. The round seed of that round, and so the offer of the
/// next (R20.4), is another.
pub fn turn_nonce_bit(file: &mut MatchFile, slot: u8, bit: u64) {
    let last = file.rounds.last_mut().expect("a round");
    let plan = last.plans.iter_mut().find(|plan| plan.slot == slot);
    let nonce = &mut plan.expect("the slot's plan").nonce.0;
    let byte = usize::try_from(bit / 8).expect("a small number") % nonce.len();
    nonce[byte] ^= 1 << (bit % 8);
}

/// A bit of the nonce of `slot` in the round before that makes the offer of
/// this build phase one with which a plan of `client` is not valid, and the
/// card the client then has to take ([`card_only_the_right_offer_allows`]);
/// `likely` is the bit tried first ([`first_that_gives`]). `out` is who was
/// out when the build phase started.
pub fn nonce_bit_that_matters(
    table: &Table,
    client: usize,
    out: &[u8],
    slot: u8,
    likely: u64,
) -> (u64, Take) {
    first_that_gives(likely, "a card the other offer does not allow", |bit| {
        let tamper = |file: &mut MatchFile| turn_nonce_bit(file, slot, bit);
        let take = card_only_the_right_offer_allows(table, client, out, out, tamper)?;
        Some((bit, take))
    })
}

/// The cards of the client's offer that a test can have it take and still
/// spend everything ([`spend_all`]), in the offer's order: those that cost
/// whole hundreds of gold or none and ask for nothing, or for a pack alone
/// when the client placed one in an earlier round, which is then the pack
/// named.
pub fn takes_for_whole_hundreds(table: &Table, client: usize) -> Vec<Take> {
    let (offer, placed) = table.in_match(client, |view| {
        let placed = view
            .state
            .player(view.local_slot)
            .and_then(|player| player.packs.first())
            .map(|pack| PackId(pack.first_unit_id.0));
        (view.state.offer.clone(), placed)
    });
    let offer = offer.expect("a round with an offer");
    (1..=4u8)
        .filter_map(|position| {
            let row = card_row(offer.at(position)?.card);
            if !matches!(row.cost, CardCost::Gold(gold) if gold % 100 == 0) {
                return None;
            }
            let pack = if row.asks == Asks::NONE {
                None
            } else if row.asks == Asks::PACK {
                Some(placed?)
            } else {
                return None;
            };
            Some(Take { position, pack })
        })
        .collect()
}

/// Of [`takes_for_whole_hundreds`], the card that fewest other cards could
/// stand in for at its position once the client has spent everything: one
/// that asks for a pack before one that asks for nothing, then the
/// cheapest, since another card passes there only if it asks for the same
/// and costs no more. A card at `avoid`, another client's position, comes
/// last, so that two clients check two positions of the offer where they
/// can. `None` when the offer holds no such card.
pub fn strictest_take(table: &Table, client: usize, avoid: Option<u8>) -> Option<Take> {
    let offer = table
        .in_match(client, |view| view.state.offer.clone())
        .expect("a round with an offer");
    takes_for_whole_hundreds(table, client)
        .into_iter()
        .min_by_key(|take| {
            let cost = match offer
                .at(take.position)
                .map(|dealt| card_row(dealt.card).cost)
            {
                Some(CardCost::Gold(gold)) => gold,
                _ => u32::MAX,
            };
            (Some(take.position) == avoid, take.pack.is_none(), cost)
        })
}

/// In a build phase with an offer, the client takes `take`, one of
/// [`takes_for_whole_hundreds`], then spends every piece of gold it has
/// ([`spend_all`]).
///
/// The plan is then valid only while the card at that position asks for
/// the same and costs no more: that is how a test makes a replayer's offer
/// matter to what it prints, which holds nothing of an offer.
pub fn take_card_and_spend_all(table: &mut Table, client: usize, take: Take) {
    assert!(takes_for_whole_hundreds(table, client).contains(&take));
    table.ok(
        client,
        Command::Draft(DraftEdit::TakeCard {
            position: take.position,
            kind: None,
            tech: None,
            pack: take.pack,
        }),
    );
    spend_all(table, client);
}

/// The client spends every piece of gold its draft leaves, which must be
/// whole hundreds, as [`spend_down`] does.
pub fn spend_all(table: &mut Table, client: usize) {
    spend_down(table, client);
    assert_eq!(gold_left(table, client), 0, "client {client} spent it all");
}

/// The client spends the gold its draft leaves until less than 100 is left:
/// on techs, of each kind in the order of section 12.1, while 200 or more is
/// left, then on Sniper packs.
pub fn spend_down(table: &mut Table, client: usize) {
    let round = table.in_match(client, |view| view.state.round);
    'techs: for kind in UnitKind::ALL {
        for &tech in techs_for(kind) {
            if gold_left(table, client) < 200 {
                break 'techs;
            }
            // Refused when it costs more than is left, or is owned.
            let _ = table.clients[client]
                .session
                .command(Command::Draft(DraftEdit::BuyTech { kind, tech }));
        }
    }
    let row = 80 + 30 * i32::try_from(round).expect("a low round");
    for column in 0..3 {
        if gold_left(table, client) < 100 {
            break;
        }
        table.buy(client, UnitKind::Sniper, 60 + 30 * column, row);
    }
}

/// A free-for-all of four people in which a player goes out before a round
/// is fought again, and the match goes on (section 16.9).
///
/// Round 1: slots 0 and 1 field a Sniper each. Slot 1 surrenders during
/// the battle. Client 3 corrupts its battle at [`CORRUPT_TICK`], so the
/// round is not verified and is fought again, as attempt 1, without slot
/// 1's Sniper (R8.14): slot 0's is alone, the battle is over at once, and
/// the round is verified with 100 points for slot 0 (R16.3). Round 2:
/// nobody buys, and slot 0 gains 100 more. In Build 3 slots 2 and 3
/// surrender, and slot 0 wins.
pub fn free_for_all_with_a_leaver() -> Table {
    free_for_all_with_a_leaver_and(&|_| true, &mut nothing)
}

/// [`free_for_all_with_a_leaver`] with a Build 2 that `suits`, and with
/// `at_build` done at the start of Build 2 and of Build 3. Round 2's offer
/// is worked out after a round of two attempts, and without slot 1, who is
/// out (R20.4).
pub fn free_for_all_with_a_leaver_and(suits: Suits<'_>, at_build: AtBuild<'_>) -> Table {
    let mut table = first_that_gives(3, "a Build 2 that suits", |source| {
        let table = to_build_2_with_a_leaver(source);
        suits(&table).then_some(table)
    });

    at_build(&mut table);
    fight(&mut table);
    assert_eq!(confirmation(&table), Confirmation::Verified);
    table.continue_all();
    for client in 0..4 {
        assert_eq!(table.end(client), None, "client {client}");
    }

    at_build(&mut table);
    surrender(&mut table, 2, &[1, 2]);
    table.ok(3, Command::Surrender);
    until_game_over(&mut table);
    table
}

/// Round 1 of [`free_for_all_with_a_leaver`], with the host's random
/// `source`: the match in Build 2.
fn to_build_2_with_a_leaver(source: u64) -> Table {
    let corrupting = SessionConfig {
        game_version: VERSION.to_string(),
        corrupt_tick: Some(CORRUPT_TICK),
    };
    let configs = vec![config(), config(), config(), corrupting];
    let (source, layout) = (Some(Seeded(source)), LayoutId::Ffa4);
    let mut table = started_drawing_from(source, 0xA134, fixed_delay(0), layout, configs);

    table.buy(0, UnitKind::Sniper, 100, 40);
    table.buy(1, UnitKind::Sniper, 100, 40);
    table.lock_in_all();
    assert_eq!(table.battle_of(1), Some((1, 0)));
    assert!(table.result(1).is_none(), "the battle is still running");
    surrender(&mut table, 1, &[1]);
    table.until_results_final(400_000);
    assert_eq!(confirmation(&table), Confirmation::NotVerified);
    for client in 0..4 {
        assert_eq!(table.battle_of(client), Some((1, 0)), "client {client}");
    }
    table.continue_all();
    table.until_results_final(400_000);
    for client in 0..4 {
        assert_eq!(table.battle_of(client), Some((1, 1)), "client {client}");
    }
    assert_eq!(confirmation(&table), Confirmation::Verified);
    table.continue_all();
    table
}

/// When the only owner of a kind leaves the free-for-all of
/// [`free_for_all_whose_only_owner_leaves`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OwnerLeaves {
    /// During the battle of round 1: they are out when Build 2 starts, so
    /// its offer is worked out without them (R20.4), and the match file
    /// names them in round 2's `out_at_build` (section 16.9).
    BeforeBuild2,
    /// During Build 2, after its offer was worked out with them in: the
    /// offer "stands for the round whoever goes out during it" (R20.4),
    /// and round 2's `out_at_build` is empty.
    DuringBuild2,
}

/// A free-for-all of four people in which the only owner of a kind leaves,
/// so that who is out when an offer is worked out decides its pool (R20.3,
/// R20.5): a kind is open to a template only while "at least one player who
/// is not out has placed a pack of it", and a template is in the pool only
/// while a kind is open to it.
///
/// Round 1: slot 1 fields the only ranged kind on the field.
/// With [`OwnerLeaves::BeforeBuild2`] it is Skirmishers, and slot 0 fields
/// Chaff, which fights them, and slot 1 surrenders during the battle:
/// Build 2's offer is worked out with Chaff the only kind open, so without
/// Extended, which is open to no melee kind (and, of the ranged kinds, not
/// to the Sniper: section 12.17). With [`OwnerLeaves::DuringBuild2`] it is
/// a Sniper, nobody else fields a pack, and slot 1 surrenders in Build 2:
/// its offer was worked out with the Sniper's kind open, and without slot
/// 1 no template would be in the pool.
///
/// The match has a Build 2 that `suits`. `at_build` is done at the start of
/// Build 2, before a surrender during it, and of Build 3. In Build 2 slot 0 buys a Sniper if `at_build` left
/// them the gold; round 2 is fought. In Build 3 slots 2 and 3 surrender,
/// and slot 0 wins.
pub fn free_for_all_whose_only_owner_leaves(
    leaves: OwnerLeaves,
    suits: Suits<'_>,
    at_build: AtBuild<'_>,
) -> Table {
    let mut table = first_that_gives(0, "a Build 2 that suits", |source| {
        let table = to_build_2_with_one_owner(leaves, source);
        suits(&table).then_some(table)
    });

    at_build(&mut table);
    if leaves == OwnerLeaves::DuringBuild2 {
        assert_eq!(out_on(&table, 0), [0u8; 0]);
        surrender(&mut table, 1, &[1]);
    }
    if gold_left(&table, 0) >= 100 {
        table.buy(0, UnitKind::Sniper, 100, 240);
    }
    fight(&mut table);
    assert_eq!(confirmation(&table), Confirmation::Verified);
    table.continue_all();
    for client in 0..4 {
        assert_eq!(table.end(client), None, "client {client}");
    }

    at_build(&mut table);
    surrender(&mut table, 2, &[1, 2]);
    table.ok(3, Command::Surrender);
    until_game_over(&mut table);
    table
}

/// Round 1 of [`free_for_all_whose_only_owner_leaves`], with the host's
/// random `source`: the match in Build 2.
fn to_build_2_with_one_owner(leaves: OwnerLeaves, source: u64) -> Table {
    let configs = (0..4).map(|_| config()).collect();
    let seed = match leaves {
        OwnerLeaves::BeforeBuild2 => 0x65_01,
        OwnerLeaves::DuringBuild2 => 0x65_02,
    };
    let (source, layout) = (Some(Seeded(source)), LayoutId::Ffa4);
    let mut table = started_drawing_from(source, seed, fixed_delay(0), layout, configs);

    match leaves {
        OwnerLeaves::BeforeBuild2 => table.buy(1, UnitKind::Skirmisher, 100, 40),
        OwnerLeaves::DuringBuild2 => table.buy(1, UnitKind::Sniper, 100, 40),
    }
    match leaves {
        OwnerLeaves::BeforeBuild2 => {
            table.buy(0, UnitKind::Chaff, 150, 100);
            table.lock_in_all();
            assert_eq!(table.battle_of(1), Some((1, 0)));
            assert!(table.result(1).is_none(), "the battle is still running");
            surrender(&mut table, 1, &[1]);
            table.until_results_final(400_000);
        }
        OwnerLeaves::DuringBuild2 => fight(&mut table),
    }
    assert_eq!(confirmation(&table), Confirmation::Verified);
    table.continue_all();
    table
}

/// A round robin of eight people in which players go out mid-round and the
/// match goes on (section 16.9).
///
/// Round 1: the even slots field a Sniper each. Build 2: slot 5 surrenders
/// after the round's pairs were worked out, which stand (R16.6); the slots
/// whose number leaves 0 or 1 when divided by 4 buy a second Sniper. Round
/// 3: everyone still in buys Scouts, and slot 2 surrenders during the
/// battle. Round 4 is fought with what stands. In Build 5 slots 7, 6, 4, 3
/// and 1 surrender in turn, and slot 0 wins.
pub fn round_robin_with_leavers() -> Table {
    round_robin_with_leavers_and(&mut nothing)
}

/// [`round_robin_with_leavers`], with `at_build` done at the start of
/// Builds 2 to 5, before anybody surrenders in them. Slot 5 is in when
/// Build 2's offer is worked out and out from Build 3's on; slot 2 is out
/// from Build 4's on.
pub fn round_robin_with_leavers_and(at_build: AtBuild<'_>) -> Table {
    let configs = (0..8).map(|_| config()).collect();
    let mut table = started(0xA135, fixed_delay(0), LayoutId::Rr8, configs);

    for client in [0, 2, 4, 6] {
        table.buy(client, UnitKind::Sniper, 380, 800);
    }
    fight(&mut table);
    assert_eq!(confirmation(&table), Confirmation::Verified);
    table.continue_all();

    at_build(&mut table);
    surrender(&mut table, 5, &[5]);
    for client in [0, 1, 4] {
        table.buy(client, UnitKind::Sniper, 380, 880);
    }
    fight(&mut table);
    assert_eq!(confirmation(&table), Confirmation::Verified);
    table.continue_all();

    at_build(&mut table);
    for client in [0, 1, 2, 3, 4, 6, 7] {
        table.buy(client, UnitKind::Scout, 440, 840);
    }
    table.lock_in_all();
    assert_eq!(table.battle_of(2), Some((3, 0)));
    assert!(table.result(2).is_none(), "the battle is still running");
    surrender(&mut table, 2, &[2, 5]);
    table.until_results_final(400_000);
    assert_eq!(confirmation(&table), Confirmation::Verified);
    table.continue_all();

    at_build(&mut table);
    fight(&mut table);
    assert_eq!(confirmation(&table), Confirmation::Verified);
    table.continue_all();
    for client in 0..8 {
        assert_eq!(table.end(client), None, "client {client}");
    }

    at_build(&mut table);
    let mut out = vec![2, 5];
    for leaver in [7u8, 6, 4, 3] {
        out.push(leaver);
        out.sort_unstable();
        surrender(&mut table, usize::from(leaver), &out);
    }
    table.ok(1, Command::Surrender);
    until_game_over(&mut table);
    table
}

/// The bytes the offender of [`round_robin_with_an_offender`] reveals as its
/// plan of round 1: no plan decodes from them (R7.11).
pub const NO_PLAN: [u8; 3] = [0xFF; 3];

/// A round robin of eight in which a player reveals a plan that breaks the
/// rules, and the round is fought without them (R7.11, A176): seven
/// sessions in slots 0 to 6, and in slot 7 a bare client, which says what
/// a session never would.
///
/// Round 1: the even slots field a Sniper each, and slot 7 commits to
/// [`NO_PLAN`] and reveals it. Slot 7 is out; the round's pairs stand
/// (R16.6), so the board of slot 7 is fought with no unit of theirs, and
/// the round is verified by the seven who are left. Round 2: slots 0, 1
/// and 4 buy a second Sniper, and of seven players one fights a copy
/// (R16.5). In Build 3 slots 6 to 1 surrender in turn, and slot 0 wins.
///
/// The plan matches its commitment, so that a replay of the file, which
/// holds no commitment, reaches the verdict the match reached.
pub fn round_robin_with_an_offender() -> Table {
    let offender = 7u8;
    let mut table = Table::new(0xA176);
    table.network.set_delay(fixed_delay(0));
    let host = table.add();
    let invite = table.host(host, "Player 1");
    table.ok(host, Command::SetLayout(LayoutId::Rr8));
    for n in 2..=7 {
        let client = table.add();
        table.join(client, &invite, &format!("Player {n}"));
    }
    let mut bare = Wire::joiner(&table.network, &invite);
    table.step(FRAME_MS);
    bare.hello("Player 8");
    table.step(FRAME_MS);
    bare.say(Message::SetReady(wire::SetReady {
        from: offender,
        ready: true,
    }));
    table.start();
    let match_id = table.match_id(0);

    let nonce = Nonce([0xA7; 32]);
    let plan = NO_PLAN.to_vec();
    bare.say(Message::Commit(wire::Commit {
        from: offender,
        round: 1,
        attempt: 0,
        phase: PhaseKind::Build,
        commitment: plan_commitment(&match_id, 1, 0, PhaseKind::Build, offender, &nonce, &plan),
    }));
    // The `Reveal` comes before every `Commit` is in, and is kept (R7.19).
    bare.say(Message::Reveal(wire::Reveal {
        from: offender,
        round: 1,
        attempt: 0,
        phase: PhaseKind::Build,
        nonce,
        plan,
    }));
    for client in [0, 2, 4, 6] {
        table.buy(client, UnitKind::Sniper, 380, 800);
    }
    fight(&mut table);
    assert_eq!(confirmation(&table), Confirmation::Verified);
    for client in 0..7 {
        assert_eq!(table.battle_of(client), Some((1, 0)), "client {client}");
        assert_eq!(out_on(&table, client), [offender], "client {client}");
    }
    table.continue_all();

    for client in [0, 1, 4] {
        table.buy(client, UnitKind::Sniper, 380, 880);
    }
    fight(&mut table);
    assert_eq!(confirmation(&table), Confirmation::Verified);
    table.continue_all();
    for client in 0..7 {
        assert_eq!(table.end(client), None, "client {client}");
    }

    let mut out = vec![offender];
    for leaver in [6u8, 5, 4, 3, 2] {
        out.push(leaver);
        out.sort_unstable();
        surrender(&mut table, usize::from(leaver), &out);
    }
    table.ok(1, Command::Surrender);
    until_game_over(&mut table);
    table
}

/// The statuses of every attempt of `file`, round by round.
pub fn statuses(file: &MatchFile) -> Vec<Vec<AttemptStatus>> {
    file.rounds
        .iter()
        .map(|round| {
            round
                .attempts
                .iter()
                .map(|attempt| attempt.status)
                .collect()
        })
        .collect()
}
