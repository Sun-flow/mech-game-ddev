//! Matches that start from a situation (SPECS.md 13.11): "A situation gives
//! the same battles as playing to it would", in every mode; and the
//! situation files of `play` and `cards` (section 13.5).

mod common;

use std::collections::VecDeque;

use common::{
    VERSION, fresh_path, harness, lines_of, stdout_of, usage_of, verify, write_match_file,
    write_temp,
};
use protocol::MatchFile;
use protocol::match_file::{MatchOutcome, decode_match_file};
use protocol::message::{AiLevel, MatchSettings, WALLS_RANDOM};
use protocol::situation::FileSituation;
use session::match_flow::{Fought, PairingHistory, seed_for_next_offer};
use session::replay::Stepper;
use session::{RandomSource, Session, SessionConfig};
use sim::rules::begin_round;
use sim::rules::situation::{Situation, StartingOffer};
use sim::{LayoutId, MatchState, Rng, Slot, WallLayoutId};

/// The random bytes of a match (R5.3): `said`, then those of a generator.
struct Source {
    said: VecDeque<u8>,
    then: Rng,
}

impl Source {
    fn seeded(seed: u64) -> Source {
        Source {
            said: VecDeque::new(),
            then: Rng::from_seed(seed),
        }
    }

    /// The bytes `file` was played with, from its round `round` on: the
    /// match ID, then in each round the nonces in slot order (section 13.5).
    fn of(file: &MatchFile, round: u32) -> Source {
        let later = file.rounds.iter().filter(|held| held.round >= round);
        let nonces = later.flat_map(|held| held.plans.iter().flat_map(|plan| plan.nonce.0));
        Source {
            said: file.match_id.0.into_iter().chain(nonces).collect(),
            then: Rng::from_seed(0),
        }
    }
}

impl RandomSource for Source {
    fn fill(&mut self, bytes: &mut [u8]) {
        for byte in bytes {
            let said = self.said.pop_front();
            *byte = said.unwrap_or_else(|| self.then.next_u64().to_le_bytes()[0]);
        }
    }
}

/// Plays a match of AI seats, medium against hard, until it is decided or
/// has `rounds` rounds.
fn play(
    layout: LayoutId,
    settings: MatchSettings,
    source: Source,
    rounds: usize,
    situation: Option<Situation>,
) -> MatchFile {
    let config = SessionConfig {
        game_version: VERSION.to_string(),
        corrupt_tick: None,
    };
    let mut session = Session::new(config, Box::new(source));
    if let Some(situation) = situation {
        session
            .start_next_match_from(situation)
            .expect("at the main menu");
    }
    let levels = [AiLevel::Medium, AiLevel::Hard];
    session
        .start_ai_only_match_with(layout, levels, settings)
        .expect("the match starts");
    (0..100_000)
        .flat_map(|update| session.update(update * 1_000, Vec::new()).match_files)
        .find(|file| file.outcome != MatchOutcome::NotFinished || file.rounds.len() >= rounds)
        .expect("the match goes on")
}

/// The situation `file` is in at the start of each round's build phase from
/// the second on, worked out by replaying the rounds before it.
fn situations_of(file: &MatchFile) -> Vec<Situation> {
    let mut stepper = Stepper::start(file, None).expect("a layout of the game");
    let mut history = PairingHistory::default();
    let mut went_out: Vec<(Slot, u32)> = Vec::new();
    let mut situations = Vec::new();
    for held in &file.rounds {
        let begun = stepper.begin_round(held).expect("rounds in order");
        history.pair(&file.match_id, stepper.state());
        history.fought(stepper.state(), &begun.pairs);
        let attempt = held.attempts.last().expect("every round is fought");
        let mut boards = stepper.attempt_boards(&begun, attempt).expect("boards");
        for board in &mut boards {
            board.run.run_to_end();
        }
        let fought: Vec<Fought<'_>> = boards
            .iter()
            .map(|board| (board.pair, board.run.battle()))
            .collect();
        stepper.count_attempt(attempt.status, &fought);
        for player in stepper.state().players.iter().filter(|player| player.out) {
            if went_out.iter().all(|(slot, _)| *slot != player.slot) {
                went_out.push((player.slot, held.round));
            }
        }

        let mut state = stepper.state().clone();
        begin_round(&mut state);
        let mut situation = Situation {
            offer: StartingOffer::Drawn,
            ..Situation::of(&state)
        };
        let nonces = begun.nonces.expect("every plan is valid");
        situation.seed_before =
            seed_for_next_offer(&file.match_id, held.round, attempt.attempt, &nonces);
        if state.layout == LayoutId::Rr8 {
            history.write_to(&mut situation);
        }
        for player in &mut situation.players {
            let points = stepper.points().iter();
            player.points = points
                .filter(|(slot, _)| *slot == player.slot)
                .map(|(_, points)| *points)
                .sum();
            let out = went_out.iter().find(|(slot, _)| *slot == player.slot);
            player.out = out.map(|(_, round)| *round);
        }
        situations.push(situation);
    }
    situations.pop();
    situations
}

/// `file` without the rounds before the one `situation` starts in, and with
/// `situation` in their place.
fn cut(file: &MatchFile, situation: &Situation) -> MatchFile {
    let mut cut = file.clone();
    cut.rounds.retain(|held| held.round >= situation.round);
    cut.situation = Some(FileSituation::from(situation));
    cut
}

/// The match state and the points `situation` starts `file`'s match with.
fn standing(file: &MatchFile, situation: &Situation) -> (MatchState, Vec<u32>) {
    let layout = LayoutId::from_number(file.layout).expect("a layout of the game");
    let walls = WallLayoutId(file.walls_in_use);
    let state = situation.start(layout, walls, file.settings.rules());
    let points = situation.players.iter().map(|player| player.points);
    (state.expect("a match was in it"), points.collect())
}

/// Plays a match and compares it with what is played from the situations at
/// the start of `rounds`: with the same match ID and nonces, the match file
/// must be the same from there to the end, every AI plan, pairing, digest,
/// place and the outcome included; `verify` must find nothing different in
/// it, and the stepper must come to the same later rounds. Returns the whole
/// match and those situations.
fn played_and_played_on(
    name: &str,
    layout: LayoutId,
    settings: MatchSettings,
    length: usize,
    rounds: &[u32],
) -> (MatchFile, Vec<Situation>) {
    let file = play(layout, settings, Source::seeded(5), length, None);
    let all = situations_of(&file);
    let mut situations = all.clone();
    situations.retain(|situation| rounds.contains(&situation.round));
    assert_eq!(situations.len(), rounds.len(), "the match is long enough");
    for situation in &situations {
        let round = situation.round;
        let expected = cut(&file, situation);
        let source = Source::of(&file, round);
        let left = expected.rounds.len();
        let played_on = play(layout, settings, source, left, Some(situation.clone()));
        assert_eq!(played_on.rounds, expected.rounds, "from round {round}");
        assert_eq!(played_on, expected, "from round {round}");

        let path = write_match_file(&format!("{name}-from-{round}.mgm"), &played_on);
        let (status, printed, errors) = verify(&path);
        assert_eq!((status, errors.as_str()), (Some(0), ""), "{printed}");

        let later = all.iter().filter(|later| later.round > round);
        let later: Vec<_> = later.map(|later| standing(&file, later)).collect();
        let stepped = situations_of(&played_on);
        let stepped: Vec<_> = stepped.iter().map(|at| standing(&file, at)).collect();
        assert!(stepped == later, "the stepper differs from round {round}");
    }
    (file, situations)
}

fn settings() -> MatchSettings {
    MatchSettings {
        walls: WALLS_RANDOM,
        ..MatchSettings::against_ai_start()
    }
}

#[test]
fn section_13_11_a_duel_goes_on_from_a_situation_as_it_was_played() {
    let (_, situations) =
        played_and_played_on("situation-duel", LayoutId::Duel, settings(), 7, &[2, 4, 6]);
    // The situations hold what the rounds before left: cards, techs and
    // experience.
    let players = || situations.iter().flat_map(|situation| &situation.players);
    assert!(players().any(|player| !player.cards.is_empty()));
    assert!(players().any(|player| !player.techs.is_empty()));
    assert!(players().any(|player| player.packs.iter().any(|placed| placed.xp > 0)));
}

#[test]
fn section_13_11_a_free_for_all_goes_on_from_a_situation_as_it_was_played() {
    let (_, situations) =
        played_and_played_on("situation-ffa", LayoutId::Ffa4, settings(), 5, &[2, 4]);
    let points = |player: &sim::rules::situation::SituationPlayer| player.points > 0;
    assert!(situations.iter().all(|s| s.players.iter().any(points)));
}

/// With few life points, so that players go out: the pairs of a round
/// robin then follow from who was unpaired as well as from who fought whom.
#[test]
fn section_13_11_a_round_robin_goes_on_from_a_situation_as_it_was_played() {
    let settings = MatchSettings {
        starting_lp: 700,
        ..settings()
    };
    let (file, situations) =
        played_and_played_on("situation-rr", LayoutId::Rr8, settings, 100, &[2, 3, 4, 5]);
    assert_ne!(file.outcome, MatchOutcome::NotFinished);
    assert!(situations.iter().all(|s| !s.fought.is_empty()));
    assert!(situations.iter().any(|s| s.unpaired.is_some()));
    let out = |situation: &Situation| situation.players.iter().any(|p| p.out.is_some());
    assert!(situations.iter().any(out));
}

/// The situation file the tests below give `play` and `cards`: round 3 with
/// a Wild Drop offered, and a player with gold no match could have given.
const SITUATION: &str = r#"{
    "layout": "duel", "walls": 1, "round": 3, "banned": ["scout"],
    "offer": {
        "cards": [{"card": "wild_drop"}, {"card": "elite", "kind": "sniper"}],
        "wild_kinds": [{"slot": 0, "kind": "shield"}, {"slot": 1, "kind": "dragoon"}]
    },
    "players": [
        {"slot": 0, "gold": 100000, "lp": 2000,
         "packs": [{"kind": "sniper", "x": 760, "y": 1700, "level": 3, "xp": 10}],
         "techs": [{"kind": "chaff", "tech": "scavenge"}],
         "cards": [{"card": "field_research", "used": true}]}
    ]
}"#;

/// `play --seed 1 --rounds ROUNDS` from the situation file at `path`.
fn play_from<'a>(path: &'a str, rounds: &'a str, out: &'a str) -> Vec<&'a str> {
    let mut args = vec!["play", "--seed", "1", "--rounds", rounds, "--out", out];
    args.extend(["--builder", "easy", "--builder", "medium"]);
    args.extend(["--situation", path]);
    args
}

/// Section 13.5: "the match then starts from that situation", and R rounds
/// are played, whatever the number of the first.
#[test]
fn section_13_5_play_starts_from_a_situation_file() {
    let path = write_temp("situation.json", SITUATION.as_bytes());
    let out = fresh_path("situation-played.mgm");
    assert_eq!(stdout_of(&play_from(&path, "2", &out)), "");
    let file = decode_match_file(&std::fs::read(&out).expect("a file")).expect("a match file");
    let rounds: Vec<u32> = file.rounds.iter().map(|round| round.round).collect();
    assert_eq!((rounds, file.walls_in_use), (vec![3, 4], 1));

    let written = file.situation.as_ref().and_then(FileSituation::read);
    let written = written.expect("the situation is in the file");
    let [first, second] = written.players.as_slice() else {
        panic!("two players");
    };
    assert_eq!((first.gold, first.lp), (100_000, 2_000));
    assert_eq!((first.packs[0].level, first.packs[0].xp), (3, 10));
    // Left out, so what R8.20 has given by round 3: 100 + 200 + 400 + 600.
    assert_eq!((second.gold, second.lp), (1_300, 3_000));

    let (status, printed, errors) = verify(&out);
    assert_eq!((status, errors.as_str()), (Some(0), ""), "{printed}");
}

/// Section 13.5: `cards --situation` prints "the offer of the situation's
/// round first", and a Wild Drop's kind for each player after its line.
#[test]
fn section_13_5_cards_prints_the_offer_of_a_situation_file() {
    let path = write_temp("situation-cards.json", SITUATION.as_bytes());
    let text = stdout_of(&[
        "cards",
        "--seed",
        "1",
        "--rounds",
        "1",
        "--situation",
        &path,
    ]);
    let wild = lines_of(&text, "wild");
    assert_eq!(
        wild,
        [["wild", "3", "0", "shield"], ["wild", "3", "1", "dragoon"]]
    );
    let offers = lines_of(&text, "offer");
    let cards: Vec<&[&str]> = offers.iter().map(|words| &words[1..5]).collect();
    assert_eq!(
        cards,
        [["3", "1", "wild_drop", "-"], ["3", "2", "elite", "sniper"]]
    );
    assert!(text.starts_with(&format!("{}\nwild 3 0", offers[0].join(" "))));
}

/// Section 13.5: a file that cannot be used gives its reason and status 1.
#[test]
fn section_13_5_a_situation_file_that_cannot_be_used_says_why() {
    for (name, text, why) in [
        ("empty", "", "EOF"),
        ("field", r#"{"turn": 3}"#, "unknown field `turn`"),
        (
            "kind",
            r#"{"banned": ["wizard"]}"#,
            "there is no kind \"wizard\"",
        ),
        (
            "layout",
            r#"{"layout": "test-8"}"#,
            "there is no layout \"test-8\"",
        ),
        ("walls", r#"{"walls": 6}"#, "duel has no walls 6"),
        (
            "player",
            r#"{"players": [{"slot": 2}]}"#,
            "duel has no player 2",
        ),
        ("round", r#"{"round": 0}"#, "the situation's round"),
        (
            "pack",
            r#"{"players": [{"slot": 1, "packs": [{"kind": "scout", "x": -900, "y": 0}]}]}"#,
            "the situation's packs of player 1",
        ),
    ] {
        let path = write_temp(&format!("situation-bad-{name}.json"), text.as_bytes());
        let out = fresh_path("situation-bad.mgm");
        let output = harness(&play_from(&path, "1", &out));
        let errors = String::from_utf8(output.stderr).expect("text");
        assert_eq!(output.status.code(), Some(1), "{name}: {errors}");
        let start = "That situation file could not be read: ";
        assert!(
            errors.starts_with(start) && errors.contains(why),
            "{errors}"
        );
    }
}

/// Section 13.11: with a situation `--layout` and `--starting-gold` are
/// "arguments not understood".
#[test]
fn section_13_11_a_situation_file_names_its_own_layout_and_gold() {
    for extra in [["--layout", "duel"], ["--starting-gold", "100"]] {
        let mut args = play_from("none.json", "1", "none.mgm");
        args.extend(extra);
        assert!(usage_of(&args).contains("--situation JSON"));
    }
}
