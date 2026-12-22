//! The reinforcement cards (SPECS.md section 12.17, rules R20.3, R20.12 and
//! R20.13).
//!
//! What the offer draws from and what a plan pays for a card. A card's
//! effect is not here: each category's rules are in a file of their own
//! under `rules/cards/`. Names and texts are rows of the interface's text
//! table (section 5.5).

use super::{UnitKind, pack, unit_stats};
use crate::num::Fx;

/// R20.6: the gold a skip gives.
pub const SKIP_GOLD: u32 = 50;

/// R20.2: the cards of an offer: "offered four cards".
pub const OFFER_SIZE: usize = 4;

/// R20.2: the first round with an offer: "There is no offer in round 1."
pub const FIRST_OFFER_ROUND: u32 = 2;

/// A reinforcement card. Its number, 1 to 72, is its row of section 12.17;
/// that number is what a held card, the event log and the battle state's
/// header carry. It is the enum's value: `card as u8`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u8)]
pub enum Card {
    /// Card 1, `swarm_drop`.
    SwarmDrop = 1,
    /// Card 2, `skirmish_drop`.
    SkirmishDrop = 2,
    /// Card 3, `wild_drop`.
    WildDrop = 3,
    /// Card 4, `recon_drop`.
    ReconDrop = 4,
    /// Card 5, `marksman_drop`.
    MarksmanDrop = 5,
    /// Card 6, `line_drop`.
    LineDrop = 6,
    /// Card 7, `twin_drop`.
    TwinDrop = 7,
    /// Card 8, `veteran_drop`.
    VeteranDrop = 8,
    /// Card 9, `heavy_drop`.
    HeavyDrop = 9,
    /// Card 10, `elite_drop`.
    EliteDrop = 10,
    /// Card 11, `reinforced`.
    Reinforced = 11,
    /// Card 12, `swift`.
    Swift = 12,
    /// Card 13, `sharpened`.
    Sharpened = 13,
    /// Card 14, `extended`.
    Extended = 14,
    /// Card 15, `rapid`.
    Rapid = 15,
    /// Card 16, `improved`.
    Improved = 16,
    /// Card 17, `plated`.
    Plated = 17,
    /// Card 18, `elite`.
    Elite = 18,
    /// Card 19, `veteran`.
    Veteran = 19,
    /// Card 20, `supply_line`.
    SupplyLine = 20,
    /// Card 21, `salvage_rights`.
    SalvageRights = 21,
    /// Card 22, `consolation_fund`.
    ConsolationFund = 22,
    /// Card 23, `surplus_stock`.
    SurplusStock = 23,
    /// Card 24, `bulk_order`.
    BulkOrder = 24,
    /// Card 25, `mass_produced`.
    MassProduced = 25,
    /// Card 26, `research_grant`.
    ResearchGrant = 26,
    /// Card 27, `field_academy`.
    FieldAcademy = 27,
    /// Card 28, `interest`.
    Interest = 28,
    /// Card 29, `investment`.
    Investment = 29,
    /// Card 30, `war_chest`.
    WarChest = 30,
    /// Card 31, `rapid_deployment`.
    RapidDeployment = 31,
    /// Card 32, `redeploy`.
    Redeploy = 32,
    /// Card 33, `recycler`.
    Recycler = 33,
    /// Card 34, `extra_deployment`.
    ExtraDeployment = 34,
    /// Card 35, `mobile_command`.
    MobileCommand = 35,
    /// Card 36, `mobile_beacon`.
    MobileBeacon = 36,
    /// Card 37, `command_beacon`.
    CommandBeacon = 37,
    /// Card 38, `forced_march`.
    ForcedMarch = 38,
    /// Card 39, `opening_volley`.
    OpeningVolley = 39,
    /// Card 40, `drilled_crews`.
    DrilledCrews = 40,
    /// Card 41, `deployment_shields`.
    DeploymentShields = 41,
    /// Card 42, `adrenaline`.
    Adrenaline = 42,
    /// Card 43, `last_stand`.
    LastStand = 43,
    /// Card 44, `hardened_army`.
    HardenedArmy = 44,
    /// Card 45, `munitions`.
    Munitions = 45,
    /// Card 46, `field_repairs`.
    FieldRepairs = 46,
    /// Card 47, `attrition_doctrine`.
    AttritionDoctrine = 47,
    /// Card 48, `combined_arms`.
    CombinedArms = 48,
    /// Card 49, `spearhead`.
    Spearhead = 49,
    /// Card 50, `corrosive_darts`.
    CorrosiveDarts = 50,
    /// Card 51, `tracer_rounds`.
    TracerRounds = 51,
    /// Card 52, `scorch_flak`.
    ScorchFlak = 52,
    /// Card 53, `rending_blades`.
    RendingBlades = 53,
    /// Card 54, `toxic_swarm`.
    ToxicSwarm = 54,
    /// Card 55, `flame_lance`.
    FlameLance = 55,
    /// Card 56, `concussive_blows`.
    ConcussiveBlows = 56,
    /// Card 57, `frost_bolts`.
    FrostBolts = 57,
    /// Card 58, `shock_hammer`.
    ShockHammer = 58,
    /// Card 59, `cryo_rounds`.
    CryoRounds = 59,
    /// Card 60, `hunters_mark`.
    HuntersMark = 60,
    /// Card 61, `toxic_canisters`.
    ToxicCanisters = 61,
    /// Card 62, `static_barrier`.
    StaticBarrier = 62,
    /// Card 63, `incendiary_shells`.
    IncendiaryShells = 63,
    /// Card 64, `toxic_pulse`.
    ToxicPulse = 64,
    /// Card 65, `field_research`.
    FieldResearch = 65,
    /// Card 66, `drill`.
    Drill = 66,
    /// Card 67, `prototype`.
    Prototype = 67,
    /// Card 68, `battlefield_promotion`.
    BattlefieldPromotion = 68,
    /// Card 69, `war_college`.
    WarCollege = 69,
    /// Card 70, `standardized_manufacturing`.
    StandardizedManufacturing = 70,
    /// Card 71, `cross_training`.
    CrossTraining = 71,
    /// Card 72, `mastery`.
    Mastery = 72,
}

impl Card {
    /// The number of cards (section 12.17).
    pub const COUNT: usize = 72;

    /// Every card in the order of section 12.17, so `ALL[n - 1]` has
    /// number `n`.
    pub const ALL: [Card; Card::COUNT] = [
        Card::SwarmDrop,
        Card::SkirmishDrop,
        Card::WildDrop,
        Card::ReconDrop,
        Card::MarksmanDrop,
        Card::LineDrop,
        Card::TwinDrop,
        Card::VeteranDrop,
        Card::HeavyDrop,
        Card::EliteDrop,
        Card::Reinforced,
        Card::Swift,
        Card::Sharpened,
        Card::Extended,
        Card::Rapid,
        Card::Improved,
        Card::Plated,
        Card::Elite,
        Card::Veteran,
        Card::SupplyLine,
        Card::SalvageRights,
        Card::ConsolationFund,
        Card::SurplusStock,
        Card::BulkOrder,
        Card::MassProduced,
        Card::ResearchGrant,
        Card::FieldAcademy,
        Card::Interest,
        Card::Investment,
        Card::WarChest,
        Card::RapidDeployment,
        Card::Redeploy,
        Card::Recycler,
        Card::ExtraDeployment,
        Card::MobileCommand,
        Card::MobileBeacon,
        Card::CommandBeacon,
        Card::ForcedMarch,
        Card::OpeningVolley,
        Card::DrilledCrews,
        Card::DeploymentShields,
        Card::Adrenaline,
        Card::LastStand,
        Card::HardenedArmy,
        Card::Munitions,
        Card::FieldRepairs,
        Card::AttritionDoctrine,
        Card::CombinedArms,
        Card::Spearhead,
        Card::CorrosiveDarts,
        Card::TracerRounds,
        Card::ScorchFlak,
        Card::RendingBlades,
        Card::ToxicSwarm,
        Card::FlameLance,
        Card::ConcussiveBlows,
        Card::FrostBolts,
        Card::ShockHammer,
        Card::CryoRounds,
        Card::HuntersMark,
        Card::ToxicCanisters,
        Card::StaticBarrier,
        Card::IncendiaryShells,
        Card::ToxicPulse,
        Card::FieldResearch,
        Card::Drill,
        Card::Prototype,
        Card::BattlefieldPromotion,
        Card::WarCollege,
        Card::StandardizedManufacturing,
        Card::CrossTraining,
        Card::Mastery,
    ];

    /// The card with number `n`, or `None` when `n` is not 1 to 72.
    pub fn from_number(n: u8) -> Option<Card> {
        Card::ALL.get(usize::from(n).checked_sub(1)?).copied()
    }

    /// The card's number of section 12.17.
    pub fn number(self) -> u8 {
        self as u8
    }

    /// The card's identifier of section 12.17: a fixed name for logs and
    /// tools, not player-facing text.
    pub fn identifier(self) -> &'static str {
        card_row(self).identifier
    }
}

/// The seven categories of section 12.17, in its order.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CardCategory {
    /// Unit drops (section 20.5).
    UnitDrop,
    /// Kind upgrades, all of them templates (sections 20.6 and 20.7).
    KindUpgrade,
    /// Economy (R20.11, section 20.6).
    Economy,
    /// Deployment (section 20.8).
    Deployment,
    /// Army-wide (section 20.7).
    ArmyWide,
    /// Variants, each naming one kind (section 20.9).
    Variant,
    /// Tech and veterancy (section 20.6).
    TechAndVeterancy,
}

/// What a card costs (R20.12).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CardCost {
    /// A fixed amount of gold; 0 is "free".
    Gold(u32),
    /// Veteran's: `n`/`d` of the pack's cost of section 12.2 for each pack
    /// of the card's kind the player placed in earlier rounds (R20.18).
    PerPackOfKind {
        /// The numerator.
        n: u32,
        /// The denominator, above zero.
        d: u32,
    },
}

/// What the player chooses when taking a card (section 12.17, "Asks"): a
/// kind (`card_kind`), a tech (`card_tech`), a pack (`card_pack`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Asks {
    /// Whether the card asks for a kind.
    pub kind: bool,
    /// Whether the card asks for a tech.
    pub tech: bool,
    /// Whether the card asks for a pack.
    pub pack: bool,
}

impl Asks {
    /// "none".
    pub const NONE: Asks = Asks::of(false, false, false);
    /// "kind".
    pub const KIND: Asks = Asks::of(true, false, false);
    /// "kind, tech".
    pub const KIND_AND_TECH: Asks = Asks::of(true, true, false);
    /// "pack".
    pub const PACK: Asks = Asks::of(false, false, true);

    const fn of(kind: bool, tech: bool, pack: bool) -> Asks {
        Asks { kind, tech, pack }
    }
}

/// The kinds a template card is open to by its row (section 12.17, "Open
/// to"); R20.5 adds what the match must hold for a kind to be open.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum OpenTo {
    /// "every kind".
    EveryKind,
    /// "every kind but the Seeder".
    EveryKindButSeeder,
    /// "ranged kinds": those whose projectile in section 12.1 is not
    /// "none".
    RangedKinds,
    /// "kinds whose row of section 12.1 has armour".
    ArmouredKinds,
    /// "tier 2 and tier 3 kinds" (Mass-Produced).
    TierTwoAndThree,
}

impl OpenTo {
    /// Whether the row's template applies to `kind`.
    pub fn holds(self, kind: UnitKind) -> bool {
        match self {
            OpenTo::EveryKind => true,
            OpenTo::EveryKindButSeeder => kind != UnitKind::Seeder,
            OpenTo::RangedKinds => !kind.is_melee(),
            OpenTo::ArmouredKinds => unit_stats(kind).armour > Fx::ZERO,
            OpenTo::TierTwoAndThree => pack(kind).tier >= 2,
        }
    }
}

/// One row of the card table of section 12.17.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CardRow {
    /// The card.
    pub card: Card,
    /// Its identifier.
    pub identifier: &'static str,
    /// Its category.
    pub category: CardCategory,
    /// Its cost (R20.12).
    pub cost: CardCost,
    /// The first round it can be offered in (R20.3).
    pub first_round: u32,
    /// "Again": whether it can be taken more than once in a match (R20.7).
    pub repeatable: bool,
    /// What the player chooses when taking it.
    pub asks: Asks,
    /// The one kind the card names: a variant's, or the kind of a drop
    /// that brings one fixed kind. The card is left out of the pool while
    /// that kind is banned (R20.3).
    pub names: Option<UnitKind>,
    /// For a template card, the kinds it is open to; `None` for any other
    /// card (R20.5).
    pub open_to: Option<OpenTo>,
    /// The tier the card needs a kind of: it is left out of the pool
    /// while every kind of that tier is banned (R20.3).
    pub needs_tier: Option<u32>,
}

impl CardRow {
    /// Whether the card is a template: its kind is drawn with it (R20.5).
    pub fn is_template(&self) -> bool {
        self.open_to.is_some()
    }
}

/// The row of `card`.
pub fn card_row(card: Card) -> &'static CardRow {
    CARDS
        .get(usize::from(card.number()).saturating_sub(1))
        .unwrap_or(&CARDS[0])
}

/// Every card in the order of section 12.17, which is the order the offer
/// draws from (R20.4).
pub fn cards() -> &'static [CardRow; Card::COUNT] {
    &CARDS
}

/// The table of section 12.17, in its order.
static CARDS: [CardRow; Card::COUNT] = [
    CardRow {
        card: Card::SwarmDrop,
        identifier: "swarm_drop",
        category: CardCategory::UnitDrop,
        cost: CardCost::Gold(0),
        first_round: 2,
        repeatable: true,
        asks: Asks::NONE,
        names: Some(UnitKind::Chaff),
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::SkirmishDrop,
        identifier: "skirmish_drop",
        category: CardCategory::UnitDrop,
        cost: CardCost::Gold(0),
        first_round: 2,
        repeatable: true,
        asks: Asks::NONE,
        names: Some(UnitKind::Skirmisher),
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::WildDrop,
        identifier: "wild_drop",
        category: CardCategory::UnitDrop,
        cost: CardCost::Gold(0),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: Some(2),
    },
    CardRow {
        card: Card::ReconDrop,
        identifier: "recon_drop",
        category: CardCategory::UnitDrop,
        cost: CardCost::Gold(50),
        first_round: 2,
        repeatable: false,
        asks: Asks::NONE,
        names: Some(UnitKind::Scout),
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::MarksmanDrop,
        identifier: "marksman_drop",
        category: CardCategory::UnitDrop,
        cost: CardCost::Gold(50),
        first_round: 2,
        repeatable: false,
        asks: Asks::NONE,
        names: Some(UnitKind::Sniper),
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::LineDrop,
        identifier: "line_drop",
        category: CardCategory::UnitDrop,
        cost: CardCost::Gold(100),
        first_round: 3,
        repeatable: true,
        asks: Asks::KIND,
        names: None,
        open_to: None,
        needs_tier: Some(2),
    },
    CardRow {
        card: Card::TwinDrop,
        identifier: "twin_drop",
        category: CardCategory::UnitDrop,
        cost: CardCost::Gold(200),
        first_round: 5,
        repeatable: false,
        asks: Asks::KIND,
        names: None,
        open_to: None,
        needs_tier: Some(2),
    },
    CardRow {
        card: Card::VeteranDrop,
        identifier: "veteran_drop",
        category: CardCategory::UnitDrop,
        cost: CardCost::Gold(200),
        first_round: 5,
        repeatable: false,
        asks: Asks::KIND,
        names: None,
        open_to: None,
        needs_tier: Some(2),
    },
    CardRow {
        card: Card::HeavyDrop,
        identifier: "heavy_drop",
        category: CardCategory::UnitDrop,
        cost: CardCost::Gold(200),
        first_round: 5,
        repeatable: false,
        asks: Asks::KIND_AND_TECH,
        names: None,
        open_to: None,
        needs_tier: Some(3),
    },
    CardRow {
        card: Card::EliteDrop,
        identifier: "elite_drop",
        category: CardCategory::UnitDrop,
        cost: CardCost::Gold(300),
        first_round: 7,
        repeatable: false,
        asks: Asks::KIND,
        names: None,
        open_to: None,
        needs_tier: Some(2),
    },
    CardRow {
        card: Card::Reinforced,
        identifier: "reinforced",
        category: CardCategory::KindUpgrade,
        cost: CardCost::Gold(0),
        first_round: 2,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: Some(OpenTo::EveryKind),
        needs_tier: None,
    },
    CardRow {
        card: Card::Swift,
        identifier: "swift",
        category: CardCategory::KindUpgrade,
        cost: CardCost::Gold(0),
        first_round: 2,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: Some(OpenTo::EveryKind),
        needs_tier: None,
    },
    CardRow {
        card: Card::Sharpened,
        identifier: "sharpened",
        category: CardCategory::KindUpgrade,
        cost: CardCost::Gold(50),
        first_round: 2,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: Some(OpenTo::EveryKindButSeeder),
        needs_tier: None,
    },
    CardRow {
        card: Card::Extended,
        identifier: "extended",
        category: CardCategory::KindUpgrade,
        cost: CardCost::Gold(50),
        first_round: 2,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: Some(OpenTo::RangedKinds),
        needs_tier: None,
    },
    CardRow {
        card: Card::Rapid,
        identifier: "rapid",
        category: CardCategory::KindUpgrade,
        cost: CardCost::Gold(100),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: Some(OpenTo::EveryKind),
        needs_tier: None,
    },
    CardRow {
        card: Card::Improved,
        identifier: "improved",
        category: CardCategory::KindUpgrade,
        cost: CardCost::Gold(100),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: Some(OpenTo::EveryKindButSeeder),
        needs_tier: None,
    },
    CardRow {
        card: Card::Plated,
        identifier: "plated",
        category: CardCategory::KindUpgrade,
        cost: CardCost::Gold(100),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: Some(OpenTo::ArmouredKinds),
        needs_tier: None,
    },
    CardRow {
        card: Card::Elite,
        identifier: "elite",
        category: CardCategory::KindUpgrade,
        cost: CardCost::Gold(300),
        first_round: 5,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: Some(OpenTo::EveryKind),
        needs_tier: None,
    },
    CardRow {
        card: Card::Veteran,
        identifier: "veteran",
        category: CardCategory::KindUpgrade,
        cost: CardCost::PerPackOfKind { n: 3, d: 4 },
        first_round: 7,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: Some(OpenTo::EveryKind),
        needs_tier: None,
    },
    CardRow {
        card: Card::SupplyLine,
        identifier: "supply_line",
        category: CardCategory::Economy,
        cost: CardCost::Gold(100),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::SalvageRights,
        identifier: "salvage_rights",
        category: CardCategory::Economy,
        cost: CardCost::Gold(200),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::ConsolationFund,
        identifier: "consolation_fund",
        category: CardCategory::Economy,
        cost: CardCost::Gold(100),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::SurplusStock,
        identifier: "surplus_stock",
        category: CardCategory::Economy,
        cost: CardCost::Gold(100),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: Some(1),
    },
    CardRow {
        card: Card::BulkOrder,
        identifier: "bulk_order",
        category: CardCategory::Economy,
        cost: CardCost::Gold(300),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: Some(1),
    },
    CardRow {
        card: Card::MassProduced,
        identifier: "mass_produced",
        category: CardCategory::Economy,
        cost: CardCost::Gold(100),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: Some(OpenTo::TierTwoAndThree),
        needs_tier: None,
    },
    CardRow {
        card: Card::ResearchGrant,
        identifier: "research_grant",
        category: CardCategory::Economy,
        cost: CardCost::Gold(200),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::FieldAcademy,
        identifier: "field_academy",
        category: CardCategory::Economy,
        cost: CardCost::Gold(200),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::Interest,
        identifier: "interest",
        category: CardCategory::Economy,
        cost: CardCost::Gold(100),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::Investment,
        identifier: "investment",
        category: CardCategory::Economy,
        cost: CardCost::Gold(100),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::WarChest,
        identifier: "war_chest",
        category: CardCategory::Economy,
        cost: CardCost::Gold(300),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::RapidDeployment,
        identifier: "rapid_deployment",
        category: CardCategory::Deployment,
        cost: CardCost::Gold(0),
        first_round: 2,
        repeatable: true,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::Redeploy,
        identifier: "redeploy",
        category: CardCategory::Deployment,
        cost: CardCost::Gold(0),
        first_round: 2,
        repeatable: true,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::Recycler,
        identifier: "recycler",
        category: CardCategory::Deployment,
        cost: CardCost::Gold(200),
        first_round: 5,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::ExtraDeployment,
        identifier: "extra_deployment",
        category: CardCategory::Deployment,
        cost: CardCost::Gold(100),
        first_round: 3,
        repeatable: true,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::MobileCommand,
        identifier: "mobile_command",
        category: CardCategory::Deployment,
        cost: CardCost::Gold(200),
        first_round: 5,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::MobileBeacon,
        identifier: "mobile_beacon",
        category: CardCategory::Deployment,
        cost: CardCost::Gold(50),
        first_round: 2,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::CommandBeacon,
        identifier: "command_beacon",
        category: CardCategory::Deployment,
        cost: CardCost::Gold(200),
        first_round: 5,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::ForcedMarch,
        identifier: "forced_march",
        category: CardCategory::ArmyWide,
        cost: CardCost::Gold(0),
        first_round: 2,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::OpeningVolley,
        identifier: "opening_volley",
        category: CardCategory::ArmyWide,
        cost: CardCost::Gold(0),
        first_round: 2,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::DrilledCrews,
        identifier: "drilled_crews",
        category: CardCategory::ArmyWide,
        cost: CardCost::Gold(50),
        first_round: 2,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::DeploymentShields,
        identifier: "deployment_shields",
        category: CardCategory::ArmyWide,
        cost: CardCost::Gold(100),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::Adrenaline,
        identifier: "adrenaline",
        category: CardCategory::ArmyWide,
        cost: CardCost::Gold(100),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::LastStand,
        identifier: "last_stand",
        category: CardCategory::ArmyWide,
        cost: CardCost::Gold(100),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::HardenedArmy,
        identifier: "hardened_army",
        category: CardCategory::ArmyWide,
        cost: CardCost::Gold(200),
        first_round: 5,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::Munitions,
        identifier: "munitions",
        category: CardCategory::ArmyWide,
        cost: CardCost::Gold(200),
        first_round: 5,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::FieldRepairs,
        identifier: "field_repairs",
        category: CardCategory::ArmyWide,
        cost: CardCost::Gold(200),
        first_round: 5,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::AttritionDoctrine,
        identifier: "attrition_doctrine",
        category: CardCategory::ArmyWide,
        cost: CardCost::Gold(200),
        first_round: 5,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::CombinedArms,
        identifier: "combined_arms",
        category: CardCategory::ArmyWide,
        cost: CardCost::Gold(300),
        first_round: 7,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::Spearhead,
        identifier: "spearhead",
        category: CardCategory::ArmyWide,
        cost: CardCost::Gold(300),
        first_round: 7,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::CorrosiveDarts,
        identifier: "corrosive_darts",
        category: CardCategory::Variant,
        cost: CardCost::Gold(50),
        first_round: 2,
        repeatable: false,
        asks: Asks::NONE,
        names: Some(UnitKind::Skirmisher),
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::TracerRounds,
        identifier: "tracer_rounds",
        category: CardCategory::Variant,
        cost: CardCost::Gold(50),
        first_round: 2,
        repeatable: false,
        asks: Asks::NONE,
        names: Some(UnitKind::Scout),
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::ScorchFlak,
        identifier: "scorch_flak",
        category: CardCategory::Variant,
        cost: CardCost::Gold(50),
        first_round: 2,
        repeatable: false,
        asks: Asks::NONE,
        names: Some(UnitKind::Interceptor),
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::RendingBlades,
        identifier: "rending_blades",
        category: CardCategory::Variant,
        cost: CardCost::Gold(100),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: Some(UnitKind::Berserker),
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::ToxicSwarm,
        identifier: "toxic_swarm",
        category: CardCategory::Variant,
        cost: CardCost::Gold(100),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: Some(UnitKind::Chaff),
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::FlameLance,
        identifier: "flame_lance",
        category: CardCategory::Variant,
        cost: CardCost::Gold(100),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: Some(UnitKind::Dragoon),
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::ConcussiveBlows,
        identifier: "concussive_blows",
        category: CardCategory::Variant,
        cost: CardCost::Gold(100),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: Some(UnitKind::Sentinel),
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::FrostBolts,
        identifier: "frost_bolts",
        category: CardCategory::Variant,
        cost: CardCost::Gold(100),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: Some(UnitKind::Ranger),
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::ShockHammer,
        identifier: "shock_hammer",
        category: CardCategory::Variant,
        cost: CardCost::Gold(100),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: Some(UnitKind::Bruiser),
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::CryoRounds,
        identifier: "cryo_rounds",
        category: CardCategory::Variant,
        cost: CardCost::Gold(100),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: Some(UnitKind::Striker),
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::HuntersMark,
        identifier: "hunters_mark",
        category: CardCategory::Variant,
        cost: CardCost::Gold(100),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: Some(UnitKind::Sniper),
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::ToxicCanisters,
        identifier: "toxic_canisters",
        category: CardCategory::Variant,
        cost: CardCost::Gold(100),
        first_round: 3,
        repeatable: false,
        asks: Asks::NONE,
        names: Some(UnitKind::Seeder),
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::StaticBarrier,
        identifier: "static_barrier",
        category: CardCategory::Variant,
        cost: CardCost::Gold(200),
        first_round: 5,
        repeatable: false,
        asks: Asks::NONE,
        names: Some(UnitKind::Shield),
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::IncendiaryShells,
        identifier: "incendiary_shells",
        category: CardCategory::Variant,
        cost: CardCost::Gold(200),
        first_round: 5,
        repeatable: false,
        asks: Asks::NONE,
        names: Some(UnitKind::Artillery),
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::ToxicPulse,
        identifier: "toxic_pulse",
        category: CardCategory::Variant,
        cost: CardCost::Gold(200),
        first_round: 5,
        repeatable: false,
        asks: Asks::NONE,
        names: Some(UnitKind::Echo),
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::FieldResearch,
        identifier: "field_research",
        category: CardCategory::TechAndVeterancy,
        cost: CardCost::Gold(0),
        first_round: 2,
        repeatable: true,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::Drill,
        identifier: "drill",
        category: CardCategory::TechAndVeterancy,
        cost: CardCost::Gold(0),
        first_round: 2,
        repeatable: true,
        asks: Asks::PACK,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::Prototype,
        identifier: "prototype",
        category: CardCategory::TechAndVeterancy,
        cost: CardCost::Gold(100),
        first_round: 3,
        repeatable: false,
        asks: Asks::KIND_AND_TECH,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::BattlefieldPromotion,
        identifier: "battlefield_promotion",
        category: CardCategory::TechAndVeterancy,
        cost: CardCost::Gold(100),
        first_round: 3,
        repeatable: false,
        asks: Asks::PACK,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::WarCollege,
        identifier: "war_college",
        category: CardCategory::TechAndVeterancy,
        cost: CardCost::Gold(200),
        first_round: 5,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::StandardizedManufacturing,
        identifier: "standardized_manufacturing",
        category: CardCategory::TechAndVeterancy,
        cost: CardCost::Gold(400),
        first_round: 5,
        repeatable: false,
        asks: Asks::NONE,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::CrossTraining,
        identifier: "cross_training",
        category: CardCategory::TechAndVeterancy,
        cost: CardCost::Gold(200),
        first_round: 5,
        repeatable: false,
        asks: Asks::KIND_AND_TECH,
        names: None,
        open_to: None,
        needs_tier: None,
    },
    CardRow {
        card: Card::Mastery,
        identifier: "mastery",
        category: CardCategory::TechAndVeterancy,
        cost: CardCost::Gold(300),
        first_round: 7,
        repeatable: false,
        asks: Asks::KIND_AND_TECH,
        names: None,
        open_to: None,
        needs_tier: None,
    },
];

#[cfg(test)]
mod tests {
    use super::{Asks, Card, CardCategory, CardCost, CardRow, OpenTo, card_row, cards};
    use crate::data::{UnitKind, pack};

    /// The rows of section 12.17 as the spec's tables give them, one line
    /// each: number, identifier, category, cost, first round, "Again",
    /// "Asks", "Open to" and a variant's kind. A variant's table has no
    /// "Again" and no "Asks" column: "No variant is repeatable and none
    /// asks for a choice."
    const SECTION_12_17: &str = "\
1|swarm_drop|UnitDrop|free|2|yes|none|-|-
2|skirmish_drop|UnitDrop|free|2|yes|none|-|-
3|wild_drop|UnitDrop|free|3|no|none|-|-
4|recon_drop|UnitDrop|50|2|no|none|-|-
5|marksman_drop|UnitDrop|50|2|no|none|-|-
6|line_drop|UnitDrop|100|3|yes|kind|-|-
7|twin_drop|UnitDrop|200|5|no|kind|-|-
8|veteran_drop|UnitDrop|200|5|no|kind|-|-
9|heavy_drop|UnitDrop|200|5|no|kind, tech|-|-
10|elite_drop|UnitDrop|300|7|no|kind|-|-
11|reinforced|KindUpgrade|free|2|no|none|every kind|-
12|swift|KindUpgrade|free|2|no|none|every kind|-
13|sharpened|KindUpgrade|50|2|no|none|every kind but the Seeder|-
14|extended|KindUpgrade|50|2|no|none|ranged kinds|-
15|rapid|KindUpgrade|100|3|no|none|every kind|-
16|improved|KindUpgrade|100|3|no|none|every kind but the Seeder|-
17|plated|KindUpgrade|100|3|no|none|kinds whose row of section 12.1 has armour|-
18|elite|KindUpgrade|300|5|no|none|every kind|-
19|veteran|KindUpgrade|three quarters of the pack's cost for each pack of the kind you own|7|no|none|every kind|-
20|supply_line|Economy|100|3|no|none|-|-
21|salvage_rights|Economy|200|3|no|none|-|-
22|consolation_fund|Economy|100|3|no|none|-|-
23|surplus_stock|Economy|100|3|no|none|-|-
24|bulk_order|Economy|300|3|no|none|-|-
25|mass_produced|Economy|100|3|no|none|tier 2 and tier 3 kinds|-
26|research_grant|Economy|200|3|no|none|-|-
27|field_academy|Economy|200|3|no|none|-|-
28|interest|Economy|100|3|no|none|-|-
29|investment|Economy|100|3|no|none|-|-
30|war_chest|Economy|300|3|no|none|-|-
31|rapid_deployment|Deployment|free|2|yes|none|-|-
32|redeploy|Deployment|free|2|yes|none|-|-
33|recycler|Deployment|200|5|no|none|-|-
34|extra_deployment|Deployment|100|3|yes|none|-|-
35|mobile_command|Deployment|200|5|no|none|-|-
36|mobile_beacon|Deployment|50|2|no|none|-|-
37|command_beacon|Deployment|200|5|no|none|-|-
38|forced_march|ArmyWide|free|2|no|none|-|-
39|opening_volley|ArmyWide|free|2|no|none|-|-
40|drilled_crews|ArmyWide|50|2|no|none|-|-
41|deployment_shields|ArmyWide|100|3|no|none|-|-
42|adrenaline|ArmyWide|100|3|no|none|-|-
43|last_stand|ArmyWide|100|3|no|none|-|-
44|hardened_army|ArmyWide|200|5|no|none|-|-
45|munitions|ArmyWide|200|5|no|none|-|-
46|field_repairs|ArmyWide|200|5|no|none|-|-
47|attrition_doctrine|ArmyWide|200|5|no|none|-|-
48|combined_arms|ArmyWide|300|7|no|none|-|-
49|spearhead|ArmyWide|300|7|no|none|-|-
50|corrosive_darts|Variant|50|2|no|none|-|Skirmisher
51|tracer_rounds|Variant|50|2|no|none|-|Scout
52|scorch_flak|Variant|50|2|no|none|-|Interceptor
53|rending_blades|Variant|100|3|no|none|-|Berserker
54|toxic_swarm|Variant|100|3|no|none|-|Chaff
55|flame_lance|Variant|100|3|no|none|-|Dragoon
56|concussive_blows|Variant|100|3|no|none|-|Sentinel
57|frost_bolts|Variant|100|3|no|none|-|Ranger
58|shock_hammer|Variant|100|3|no|none|-|Bruiser
59|cryo_rounds|Variant|100|3|no|none|-|Striker
60|hunters_mark|Variant|100|3|no|none|-|Sniper
61|toxic_canisters|Variant|100|3|no|none|-|Seeder
62|static_barrier|Variant|200|5|no|none|-|Shield
63|incendiary_shells|Variant|200|5|no|none|-|Artillery
64|toxic_pulse|Variant|200|5|no|none|-|Echo
65|field_research|TechAndVeterancy|free|2|yes|none|-|-
66|drill|TechAndVeterancy|free|2|yes|pack|-|-
67|prototype|TechAndVeterancy|100|3|no|kind, tech|-|-
68|battlefield_promotion|TechAndVeterancy|100|3|no|pack|-|-
69|war_college|TechAndVeterancy|200|5|no|none|-|-
70|standardized_manufacturing|TechAndVeterancy|400|5|no|none|-|-
71|cross_training|TechAndVeterancy|200|5|no|kind, tech|-|-
72|mastery|TechAndVeterancy|300|7|no|kind, tech|-|-";

    fn category(name: &str) -> CardCategory {
        match name {
            "UnitDrop" => CardCategory::UnitDrop,
            "KindUpgrade" => CardCategory::KindUpgrade,
            "Economy" => CardCategory::Economy,
            "Deployment" => CardCategory::Deployment,
            "ArmyWide" => CardCategory::ArmyWide,
            "Variant" => CardCategory::Variant,
            "TechAndVeterancy" => CardCategory::TechAndVeterancy,
            other => panic!("no category {other}"),
        }
    }

    fn cost(text: &str) -> CardCost {
        match text {
            "free" => CardCost::Gold(0),
            "three quarters of the pack's cost for each pack of the kind you own" => {
                CardCost::PerPackOfKind { n: 3, d: 4 }
            }
            gold => CardCost::Gold(gold.parse().expect("a cost in gold")),
        }
    }

    fn asks(text: &str) -> Asks {
        match text {
            "none" => Asks::NONE,
            "kind" => Asks::KIND,
            "kind, tech" => Asks::KIND_AND_TECH,
            "pack" => Asks::PACK,
            other => panic!("no such choice: {other}"),
        }
    }

    fn open_to(text: &str) -> Option<OpenTo> {
        match text {
            "-" => None,
            "every kind" => Some(OpenTo::EveryKind),
            "every kind but the Seeder" => Some(OpenTo::EveryKindButSeeder),
            "ranged kinds" => Some(OpenTo::RangedKinds),
            "kinds whose row of section 12.1 has armour" => Some(OpenTo::ArmouredKinds),
            "tier 2 and tier 3 kinds" => Some(OpenTo::TierTwoAndThree),
            other => panic!("no such kinds: {other}"),
        }
    }

    fn kind(text: &str) -> Option<UnitKind> {
        if text == "-" {
            return None;
        }
        let found = UnitKind::ALL
            .into_iter()
            .find(|kind| kind.name().eq_ignore_ascii_case(text));
        Some(found.unwrap_or_else(|| panic!("no kind {text}")))
    }

    /// The fields of a row as [`expected`] reads them: number, identifier,
    /// category, cost, first round, repeatable, what it asks for, the
    /// kinds a template is open to, the kind a variant names.
    type Expected<'a> = (
        u8,
        &'a str,
        CardCategory,
        CardCost,
        u32,
        bool,
        Asks,
        Option<OpenTo>,
        Option<UnitKind>,
    );

    /// One line of [`SECTION_12_17`] as the fields a row must hold; the
    /// drops that bring one fixed kind name it in their text, not in a
    /// column, and the tier a card needs is R20.3's, so both are checked
    /// in tests of their own.
    fn expected(line: &str) -> Expected<'_> {
        let cells: Vec<&str> = line.split('|').collect();
        assert_eq!(cells.len(), 9, "{line}");
        (
            cells[0].parse().expect("a number"),
            cells[1],
            category(cells[2]),
            cost(cells[3]),
            cells[4].parse().expect("a round"),
            cells[5] == "yes",
            asks(cells[6]),
            open_to(cells[7]),
            kind(cells[8]),
        )
    }

    #[test]
    fn ac124_there_are_72_rows_numbered_one_to_seventy_two() {
        assert_eq!(cards().len(), 72);
        assert_eq!(SECTION_12_17.lines().count(), 72);
        for (index, row) in cards().iter().enumerate() {
            assert_eq!(usize::from(row.card.number()), index + 1);
            assert_eq!(Card::ALL[index], row.card);
            assert_eq!(card_row(row.card), row);
            assert_eq!(Card::from_number(row.card.number()), Some(row.card));
        }
        assert_eq!(Card::from_number(0), None);
        assert_eq!(Card::from_number(73), None);
        assert_eq!(Card::from_number(255), None);
    }

    #[test]
    fn ac124_every_row_holds_what_section_12_17_gives_it() {
        for (row, line) in cards().iter().zip(SECTION_12_17.lines()) {
            let (number, identifier, category, cost, first_round, again, asks, open_to, kind) =
                expected(line);
            assert_eq!(row.card.number(), number, "{line}");
            assert_eq!(row.identifier, identifier, "{line}");
            assert_eq!(row.card.identifier(), identifier, "{line}");
            assert_eq!(row.category, category, "{line}");
            assert_eq!(row.cost, cost, "{line}");
            assert_eq!(row.first_round, first_round, "{line}");
            assert_eq!(row.repeatable, again, "{line}");
            assert_eq!(row.asks, asks, "{line}");
            assert_eq!(row.open_to, open_to, "{line}");
            if category == CardCategory::Variant {
                assert_eq!(row.names, kind, "{line}");
            }
        }
    }

    #[test]
    fn section_12_17_the_seven_categories_hold_10_9_11_7_12_15_and_8_cards() {
        let count = |category| {
            cards()
                .iter()
                .filter(|row| row.category == category)
                .count()
        };
        assert_eq!(count(CardCategory::UnitDrop), 10);
        assert_eq!(count(CardCategory::KindUpgrade), 9);
        assert_eq!(count(CardCategory::Economy), 11);
        assert_eq!(count(CardCategory::Deployment), 7);
        assert_eq!(count(CardCategory::ArmyWide), 12);
        assert_eq!(count(CardCategory::Variant), 15);
        assert_eq!(count(CardCategory::TechAndVeterancy), 8);
    }

    #[test]
    fn section_12_17_the_identifiers_are_all_different() {
        let mut identifiers: Vec<&str> = cards().iter().map(|row| row.identifier).collect();
        identifiers.sort_unstable();
        identifiers.dedup();
        assert_eq!(identifiers.len(), 72);
    }

    #[test]
    fn r20_12_a_cost_step_has_its_first_round_unless_the_row_gives_another() {
        // "its first round is 2 for a free card or one of 50, 3 for 100, 5
        // for 200 and 7 for 300, unless its row gives another."
        let step = |row: &CardRow| match row.cost {
            CardCost::Gold(0 | 50) => Some(2),
            CardCost::Gold(100) => Some(3),
            CardCost::Gold(200) => Some(5),
            CardCost::Gold(300) => Some(7),
            _ => None,
        };
        let other: Vec<(&str, u32)> = cards()
            .iter()
            .filter(|row| step(row) != Some(row.first_round))
            .map(|row| (row.identifier, row.first_round))
            .collect();
        // Wild Drop is free from round 3; Elite costs 300 from round 5;
        // Veteran has a cost of its own; R20.13: an economy card "has
        // first round 3 whatever its cost"; Standardized Manufacturing
        // costs 400 with first round 5 (Q449).
        assert_eq!(
            other,
            [
                ("wild_drop", 3),
                ("elite", 5),
                ("veteran", 7),
                ("salvage_rights", 3),
                ("bulk_order", 3),
                ("research_grant", 3),
                ("field_academy", 3),
                ("war_chest", 3),
                ("standardized_manufacturing", 5),
            ]
        );
        for row in cards() {
            match row.cost {
                CardCost::Gold(gold) => assert!([0, 50, 100, 200, 300, 400].contains(&gold)),
                CardCost::PerPackOfKind { .. } => assert_eq!(row.card, Card::Veteran),
            }
        }
    }

    #[test]
    fn r20_13_an_economy_card_is_never_free_and_is_first_offered_in_round_3() {
        for row in cards()
            .iter()
            .filter(|row| row.category == CardCategory::Economy)
        {
            assert_eq!(row.first_round, 3, "{}", row.identifier);
            assert!(matches!(row.cost, CardCost::Gold(gold) if gold > 0));
        }
    }

    #[test]
    fn r20_3_the_cards_that_name_one_kind() {
        let named: Vec<(Card, UnitKind)> = cards()
            .iter()
            .filter(|row| row.category != CardCategory::Variant)
            .filter_map(|row| Some((row.card, row.names?)))
            .collect();
        // "One Chaff pack", "One Skirmishers pack", "One Scouts pack at
        // level 2", "One Sniper at level 2".
        assert_eq!(
            named,
            [
                (Card::SwarmDrop, UnitKind::Chaff),
                (Card::SkirmishDrop, UnitKind::Skirmisher),
                (Card::ReconDrop, UnitKind::Scout),
                (Card::MarksmanDrop, UnitKind::Sniper),
            ]
        );
        // "all fifteen" (Q440): one variant for each kind.
        let mut variants: Vec<UnitKind> = cards()
            .iter()
            .filter(|row| row.category == CardCategory::Variant)
            .map(|row| row.names.expect("a variant names a kind"))
            .collect();
        variants.sort_unstable();
        assert_eq!(variants, UnitKind::ALL);
    }

    #[test]
    fn r20_3_the_cards_that_need_a_kind_of_one_tier() {
        let needing: Vec<(Card, u32)> = cards()
            .iter()
            .filter_map(|row| Some((row.card, row.needs_tier?)))
            .collect();
        // "Heavy Drop tier 3; Surplus Stock and Bulk Order tier 1; the
        // drops that ask for a tier 2 kind, and Wild Drop".
        assert_eq!(
            needing,
            [
                (Card::WildDrop, 2),
                (Card::LineDrop, 2),
                (Card::TwinDrop, 2),
                (Card::VeteranDrop, 2),
                (Card::HeavyDrop, 3),
                (Card::EliteDrop, 2),
                (Card::SurplusStock, 1),
                (Card::BulkOrder, 1),
            ]
        );
    }

    #[test]
    fn r20_5_the_templates_are_the_kind_upgrades_and_mass_produced() {
        for row in cards() {
            let template =
                row.category == CardCategory::KindUpgrade || row.card == Card::MassProduced;
            assert_eq!(row.is_template(), template, "{}", row.identifier);
            // A template's kind is drawn, never chosen or named.
            if template {
                assert_eq!(row.asks, Asks::NONE);
                assert_eq!(row.names, None);
            }
        }
    }

    #[test]
    fn section_12_17_the_kinds_each_template_is_open_to() {
        let open = |open_to: OpenTo| -> Vec<UnitKind> {
            UnitKind::ALL
                .into_iter()
                .filter(|&kind| open_to.holds(kind))
                .collect()
        };
        assert_eq!(open(OpenTo::EveryKind), UnitKind::ALL);
        assert_eq!(open(OpenTo::EveryKindButSeeder), UnitKind::ALL[..14]);
        // Section 12.1: the kinds whose projectile is not "none".
        assert_eq!(
            open(OpenTo::RangedKinds),
            [
                UnitKind::Striker,
                UnitKind::Ranger,
                UnitKind::Scout,
                UnitKind::Artillery,
                UnitKind::Sniper,
                UnitKind::Skirmisher,
                UnitKind::Dragoon,
                UnitKind::Interceptor,
                UnitKind::Echo,
                UnitKind::Seeder,
            ]
        );
        // Section 12.1: Sentinel 60, Bruiser 25, Dragoon 35, Berserker 15,
        // Shield 40.
        assert_eq!(
            open(OpenTo::ArmouredKinds),
            [
                UnitKind::Sentinel,
                UnitKind::Bruiser,
                UnitKind::Dragoon,
                UnitKind::Berserker,
                UnitKind::Shield,
            ]
        );
        let tier_2_and_3 = open(OpenTo::TierTwoAndThree);
        assert_eq!(tier_2_and_3.len(), 11);
        assert!(tier_2_and_3.iter().all(|&kind| pack(kind).cost >= 200));
    }

    #[test]
    fn section_12_17_a_variant_is_not_repeatable_and_asks_for_nothing() {
        for row in cards()
            .iter()
            .filter(|row| row.category == CardCategory::Variant)
        {
            assert!(!row.repeatable);
            assert_eq!(row.asks, Asks::NONE);
        }
    }
}
