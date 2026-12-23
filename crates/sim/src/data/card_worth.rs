//! What a card is worth in gold to the AI when it chooses from an offer
//! (SPECS.md section 12.18, rule R20.31, A247). No battle reads any of it.
//! `tests/card_worth.rs` compares it with the spec's table.

use super::{Card, ratio};
use crate::num::Ratio;

/// Section 12.18: the form of a card's worth. "Every worth is a whole
/// number, a division rounded down."
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CardWorth {
    /// "Gold N": N.
    Gold(u32),
    /// "Rounds N": N for each round from the next one up to
    /// [`WORTH_LAST_ROUND`], and 0 from that round on.
    Rounds(u32),
    /// "Army P": P in 100 of the army's gold: the sum over the AI's packs of
    /// the pack's cost (section 12.2) x its level, plus
    /// [`WORTH_ARMY_GOLD_PER_ROUND`] x the round's number.
    Army(u32),
    /// "Army by kinds P": Army P, times the number of different kinds the AI
    /// has packs of, [`WORTH_MOST_KINDS`] at most.
    ArmyByKinds(u32),
    /// "Kind P": P in 100 of the kind's gold: the same sum over the AI's
    /// packs of the card's kind, plus [`WORTH_KIND_GOLD_PER_ROUND`] x the
    /// round's number.
    Kind(u32),
    /// "Price": [`WORTH_OF_PRICE`] of the card's cost.
    Price,
}

/// Section 12.18, Rounds: the last round a card is taken to pay in, "most
/// matches end about then": 7.
pub const WORTH_LAST_ROUND: u32 = 7;

/// Section 12.18, Army: the gold added to the army's for each round, "for
/// the packs it is about to buy": 100.
pub const WORTH_ARMY_GOLD_PER_ROUND: u32 = 100;

/// Section 12.18, Kind: the gold added to the kind's for each round: 50.
pub const WORTH_KIND_GOLD_PER_ROUND: u32 = 50;

/// Section 12.18, Army by kinds: the most kinds counted: 6.
pub const WORTH_MOST_KINDS: u32 = 6;

/// Section 12.18, Price: "four thirds of the card's cost".
pub const WORTH_OF_PRICE: Ratio = ratio(4, 3);

use CardWorth::{Army, ArmyByKinds, Gold, Kind, Price, Rounds};

/// Section 12.18: what `card` is worth to the AI. Every card is named, so
/// that a new one cannot be left without a worth.
pub fn card_worth(card: Card) -> CardWorth {
    match card {
        Card::EliteDrop => Gold(600),
        Card::TwinDrop | Card::VeteranDrop | Card::HeavyDrop => Gold(400),
        Card::Mastery => Gold(300),
        Card::WildDrop
        | Card::ReconDrop
        | Card::MarksmanDrop
        | Card::LineDrop
        | Card::Prototype
        | Card::BattlefieldPromotion => Gold(200),
        Card::SwarmDrop | Card::SkirmishDrop | Card::FieldResearch | Card::WarCollege => Gold(100),
        Card::RapidDeployment => Gold(50),
        Card::DrilledCrews | Card::Drill => Gold(40),
        Card::FieldAcademy => Rounds(120),
        Card::WarChest | Card::StandardizedManufacturing => Rounds(100),
        Card::ResearchGrant => Rounds(80),
        Card::Investment => Rounds(75),
        Card::SalvageRights | Card::ExtraDeployment => Rounds(60),
        Card::BulkOrder => Rounds(50),
        Card::SupplyLine => Rounds(40),
        Card::SurplusStock => Rounds(35),
        Card::ConsolationFund => Rounds(25),
        Card::Spearhead => Army(8),
        Card::Adrenaline => Army(7),
        Card::OpeningVolley => Army(5),
        Card::DeploymentShields | Card::HardenedArmy | Card::Munitions => Army(4),
        Card::LastStand => Army(2),
        Card::FieldRepairs => Army(1),
        Card::CombinedArms => ArmyByKinds(2),
        Card::Elite => Kind(40),
        Card::CorrosiveDarts | Card::ToxicCanisters => Kind(20),
        Card::Improved => Kind(13),
        Card::Plated => Kind(12),
        Card::RendingBlades => Kind(10),
        Card::TracerRounds => Kind(9),
        Card::Rapid | Card::FrostBolts => Kind(7),
        Card::ToxicPulse => Kind(6),
        Card::Sharpened | Card::FlameLance => Kind(5),
        Card::Reinforced => Kind(4),
        Card::Extended | Card::ScorchFlak => Kind(3),
        Card::HuntersMark | Card::StaticBarrier => Kind(2),
        Card::ConcussiveBlows | Card::ShockHammer | Card::CryoRounds => Kind(1),
        Card::Veteran => Price,
        // "Every other card", and the five the AI never takes (R20.31).
        Card::Swift
        | Card::MassProduced
        | Card::Interest
        | Card::ForcedMarch
        | Card::AttritionDoctrine
        | Card::ToxicSwarm
        | Card::IncendiaryShells
        | Card::CrossTraining
        | Card::Redeploy
        | Card::Recycler
        | Card::MobileCommand
        | Card::MobileBeacon
        | Card::CommandBeacon => Gold(0),
    }
}

#[cfg(test)]
mod tests {
    use super::{CardWorth, card_worth};
    use crate::data::Card;

    // Every row is compared with the table of `SPECS.md` section 12.18,
    // read from the file, in `tests/card_worth.rs`.

    #[test]
    fn section_12_18_each_form_has_the_cards_the_table_gives_it() {
        let count = |of: fn(&CardWorth) -> bool| {
            Card::ALL
                .into_iter()
                .filter(|&card| of(&card_worth(card)))
                .count()
        };
        // 18 with gold and the 13 of "every other card".
        assert_eq!(count(|worth| matches!(worth, CardWorth::Gold(_))), 31);
        assert_eq!(count(|worth| *worth == CardWorth::Gold(0)), 13);
        assert_eq!(count(|worth| matches!(worth, CardWorth::Rounds(_))), 11);
        assert_eq!(count(|worth| matches!(worth, CardWorth::Army(_))), 8);
        assert_eq!(count(|worth| *worth == CardWorth::ArmyByKinds(2)), 1);
        assert_eq!(count(|worth| matches!(worth, CardWorth::Kind(_))), 20);
        assert_eq!(count(|worth| *worth == CardWorth::Price), 1);
    }
}
