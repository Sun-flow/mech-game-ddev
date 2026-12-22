//! The Summoner through `session` (SPECS.md rules R21.12 to R21.14, R8.22
//! and R8.29; AC139): two sessions on the in-memory transport buy, ban and
//! fight with the sixteenth kind, and neither can name the seventeenth, the
//! Thrall, which is spawned and never bought.

mod api {
    pub use session::*;
}
mod support;

use session::view::{BanStage, Confirmation, PhaseView};
use session::{Command, DraftEdit, EditRefusal, PresentationEvent, Refusal};
use sim::{BattleEvent, PackId, Slot, Tech, UnitKind};
use support::{FRAME_MS, PLAIN, Table, buy, fixed_delay};

/// The two players: Kestrel hosts in slot 0, Halcyon joined in slot 1.
const KESTREL: usize = 0;
const HALCYON: usize = 1;

/// The Thralls a client saw appear: the units of its `Spawned` events.
fn spawned(table: &Table, client: usize) -> usize {
    table.clients[client]
        .presentation
        .iter()
        .filter(|event| {
            matches!(
                event,
                PresentationEvent::Battle(BattleEvent::Spawned { .. })
            )
        })
        .count()
}

/// AC139, R8.22 step 1: the Summoner is bought for its 300 gold, and its
/// techs with it; the Thrall is refused as an unknown kind is, for a pack
/// and for a tech, and the draft plan is left as it was.
#[test]
fn ac139_a_session_buys_the_summoner_and_refuses_the_thrall() {
    // Round 1 has 100 + 200 gold (R8.20): a Summoner, and nothing more.
    assert_eq!((PLAIN.starting_gold, PLAIN.gold_per_round), (100, 200));
    let mut table = Table::duel(76, fixed_delay(0), PLAIN);

    assert_eq!(
        table.refused(KESTREL, buy(UnitKind::Thrall)),
        Refusal::Draft(EditRefusal::KindBanned)
    );
    table.ok(KESTREL, buy(UnitKind::Summoner));
    assert_eq!(
        table.refused(KESTREL, buy(UnitKind::Chaff)),
        Refusal::Draft(EditRefusal::NotEnoughGold)
    );
    let plan = table.in_match(KESTREL, |view| match &view.phase {
        PhaseView::Build(build) => build.plan.clone(),
        other => panic!("not in a build phase: {other:?}"),
    });
    assert_eq!(plan.packs.len(), 1);
    assert_eq!(plan.packs[0].kind, 15);

    // No tech is bought for the Thrall (R21.13), whatever the gold.
    let for_the_thrall = Command::Draft(DraftEdit::BuyTech {
        kind: UnitKind::Thrall,
        tech: Tech::ArmourBoost,
    });
    assert!(matches!(
        table.refused(HALCYON, for_the_thrall),
        Refusal::Draft(EditRefusal::Tech(_))
    ));
}

/// R21.14 through two sessions: a duel in which one side fields a Summoner
/// is fought on both clients, Thralls are summoned on both, and the two
/// agree on every digest: the round is verified. The Thralls stand in the
/// final state with their Summoner's pack, and the damage they dealt counts
/// for it.
#[test]
fn r21_14_two_sessions_fight_a_duel_with_a_summoner_and_agree() {
    let mut table = Table::duel(77, fixed_delay(0), PLAIN);
    // The two armies start in opposite corners, so the first Thrall, 210
    // ticks in, comes before they meet.
    table.buy(KESTREL, UnitKind::Summoner, 60, 60);
    table.buy_far(HALCYON, UnitKind::Chaff, 80, 60);
    table.buy_far(HALCYON, UnitKind::Scout, 80, 160);
    table.lock_in_all();
    table.until_results_final(400_000);

    for client in [KESTREL, HALCYON] {
        let (confirmation, _) = table.result(client).expect("a Result screen");
        assert_eq!(confirmation, Confirmation::Verified, "client {client}");
        assert!(
            spawned(&table, client) >= 1,
            "client {client} saw no Thrall"
        );
    }
    assert_eq!(spawned(&table, KESTREL), spawned(&table, HALCYON));

    let (thralls, summoner_pack, dealt) = table.in_match(KESTREL, |view| match &view.phase {
        PhaseView::Result(result) => {
            let battle = result.battle;
            let summoner = battle
                .units
                .iter()
                .find(|unit| unit.kind == UnitKind::Summoner)
                .expect("the Summoner");
            let thralls: Vec<_> = battle
                .units
                .iter()
                .filter(|unit| unit.kind == UnitKind::Thrall)
                .collect();
            for thrall in &thralls {
                assert_eq!(thrall.owner, Slot(0));
                assert_eq!(thrall.pack_id, summoner.pack_id);
                assert!(thrall.id.is_spawned());
            }
            // The header's count is the living ones (R21.19).
            let living = thralls.iter().filter(|unit| unit.alive).count();
            assert_eq!(usize::from(battle.spawns[0]), living);
            assert_eq!(summoner.damage_dealt, 0, "the Summoner attacks nothing");
            let dealt: i64 = thralls.iter().map(|unit| unit.damage_dealt).sum();
            (thralls.len(), summoner.pack_id, dealt)
        }
        other => panic!("not on the Result screen: {other:?}"),
    });
    assert_eq!(thralls, spawned(&table, KESTREL));
    assert_eq!(summoner_pack, PackId(1));

    // The round's damage by pack: the Summoner's pack has its Thralls'.
    let row = table.in_match(KESTREL, |view| match &view.phase {
        PhaseView::Result(result) => result
            .damage
            .expect("a counted round")
            .iter()
            .flat_map(|row| row.packs.iter().copied())
            .find(|part| part.pack == summoner_pack),
        other => panic!("not on the Result screen: {other:?}"),
    });
    let row = row.expect("a row for the Summoner's pack");
    assert_eq!(row.damage_dealt, dealt);
}

/// AC139, R8.29: the Summoner can be banned, and then cannot be bought; the
/// Thrall has no card and cannot be picked, so no ban list names it.
#[test]
fn ac139_the_summoner_is_banned_and_the_thrall_cannot_be_picked() {
    let settings = protocol::message::MatchSettings {
        draft_ban: true,
        ..PLAIN
    };
    let mut table = Table::duel(78, fixed_delay(0), settings);

    assert_eq!(
        table.refused(KESTREL, Command::ToggleBan(UnitKind::Thrall)),
        Refusal::NotNow
    );
    table.ok(KESTREL, Command::ToggleBan(UnitKind::Summoner));
    let picks = table.in_match(KESTREL, |view| match &view.phase {
        PhaseView::Ban(ban) => {
            assert!(matches!(ban.stage, BanStage::Choosing));
            ban.picks.to_vec()
        }
        other => panic!("not in the ban phase: {other:?}"),
    });
    assert_eq!(picks, [UnitKind::Summoner]);
    table.ok(KESTREL, Command::ConfirmBans);
    table.ok(HALCYON, Command::ConfirmBans);
    table.until(FRAME_MS, 20_000, "the build phase", |table| {
        [KESTREL, HALCYON]
            .into_iter()
            .all(|client| table.in_match(client, |view| matches!(view.phase, PhaseView::Build(_))))
    });

    for client in [KESTREL, HALCYON] {
        let banned = table.in_match(client, |view| view.state.banned.clone());
        assert_eq!(banned, [UnitKind::Summoner], "client {client}");
        assert_eq!(
            table.refused(client, buy(UnitKind::Summoner)),
            Refusal::Draft(EditRefusal::KindBanned)
        );
    }
    // Neither forfeited: both are in the match with a pack to buy.
    table.ok(HALCYON, buy(UnitKind::Sniper));
}
