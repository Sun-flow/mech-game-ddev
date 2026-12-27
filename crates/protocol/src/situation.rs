//! A situation as the match file holds it (SPECS.md sections 13.3, field 11,
//! and 13.11): the fields of [`sim::rules::situation::Situation`], numbers
//! in place of names, in the encodings of section 7.2.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use sim::rules::situation::{Situation, SituationPlayer, StartingOffer};
use sim::{
    Card, Fx, GoldSpent, HeldCard, Offer, OfferedCard, OwnedTech, PlacedPack, Slot, Tech, UnitId,
    UnitKind, Vec2,
};

use crate::message::wire_enum;

/// A kind, a tech or an unpaired player that is not there.
const NOTHING: u8 = 255;

wire_enum! {
    /// What the round's offer is.
    FileOfferState {
        /// 0: worked out by R20.4.
        Drawn = 0,
        /// 1: none.
        None = 1,
        /// 2: the cards that follow.
        Given = 2,
    }
}

/// The situation a match started from.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct FileSituation {
    banned: Vec<u8>,
    round: u32,
    offer: FileOfferState,
    offer_cards: Vec<FileOfferedCard>,
    wild_kinds: Vec<FileWildKind>,
    seed_before: u64,
    fought: Vec<Vec<FileOpponents>>,
    unpaired: u8,
    players: Vec<FilePlayer>,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
struct FileOfferedCard {
    card: u8,
    kind: u8,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
struct FileWildKind {
    slot: u8,
    kind: u8,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
struct FileOpponents {
    a: u8,
    b: u8,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
struct FilePlayer {
    slot: u8,
    lp: i32,
    gold: u32,
    points: u32,
    out: Option<u32>,
    packs: Vec<FilePack>,
    techs: Vec<FileTech>,
    cards: Vec<FileCard>,
    next_unit_counter: u32,
    bulk_count: u32,
    spent_units: u32,
    spent_techs: u32,
    spent_levels: u32,
    spent_cards: u32,
    gold_from_cards: u32,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
struct FilePack {
    kind: u8,
    x: i32,
    y: i32,
    rotated: bool,
    first_unit_id: u32,
    round: u32,
    level: u32,
    xp: u32,
    paid: u32,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
struct FileTech {
    kind: u8,
    tech: u8,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
struct FileCard {
    card: u8,
    kind: u8,
    tech: u8,
    round: u32,
    used: bool,
}

fn kind_number(kind: Option<UnitKind>) -> u8 {
    kind.map_or(NOTHING, |kind| kind as u8)
}

fn tech_number(tech: Option<Tech>) -> u8 {
    tech.map_or(NOTHING, |tech| tech as u8)
}

/// The value of a number that may stand for nothing: `None` when it is
/// neither 255 nor one `read` knows.
fn optional<T>(number: u8, read: impl Fn(u8) -> Option<T>) -> Option<Option<T>> {
    if number == NOTHING {
        Some(None)
    } else {
        read(number).map(Some)
    }
}

/// Every item of `items` read by `read`, or `None` when one cannot be.
fn all<A, B>(items: &[A], read: impl Fn(&A) -> Option<B>) -> Option<Vec<B>> {
    items.iter().map(read).collect()
}

impl From<&Situation> for FileSituation {
    fn from(situation: &Situation) -> FileSituation {
        let Situation {
            banned,
            round,
            offer,
            seed_before,
            fought,
            unpaired,
            players,
        } = situation;
        let nothing = Offer::default();
        let (offer, given) = match offer {
            StartingOffer::Drawn => (FileOfferState::Drawn, &nothing),
            StartingOffer::None => (FileOfferState::None, &nothing),
            StartingOffer::Given(given) => (FileOfferState::Given, given),
        };
        FileSituation {
            banned: banned.iter().map(|&kind| kind as u8).collect(),
            round: *round,
            offer,
            offer_cards: given
                .cards
                .iter()
                .map(|offered| FileOfferedCard {
                    card: offered.card.number(),
                    kind: kind_number(offered.kind),
                })
                .collect(),
            wild_kinds: given
                .wild_kinds
                .iter()
                .map(|&(slot, kind)| FileWildKind {
                    slot: slot.0,
                    kind: kind as u8,
                })
                .collect(),
            seed_before: *seed_before,
            fought: fought
                .iter()
                .map(|pairs| {
                    pairs
                        .iter()
                        .map(|&(a, b)| FileOpponents { a: a.0, b: b.0 })
                        .collect()
                })
                .collect(),
            unpaired: unpaired.map_or(NOTHING, |slot| slot.0),
            players: players.iter().map(FilePlayer::from).collect(),
        }
    }
}

impl From<&SituationPlayer> for FilePlayer {
    fn from(player: &SituationPlayer) -> FilePlayer {
        let SituationPlayer {
            slot,
            lp,
            gold,
            points,
            out,
            packs,
            techs,
            cards,
            next_unit_counter,
            bulk_count,
            spent,
            gold_from_cards,
        } = player;
        FilePlayer {
            slot: slot.0,
            lp: *lp,
            gold: *gold,
            points: *points,
            out: *out,
            packs: packs.iter().map(FilePack::from).collect(),
            techs: techs
                .iter()
                .map(|owned| FileTech {
                    kind: owned.kind as u8,
                    tech: owned.tech as u8,
                })
                .collect(),
            cards: cards
                .iter()
                .map(|held| FileCard {
                    card: held.card.number(),
                    kind: kind_number(held.kind),
                    tech: tech_number(held.tech),
                    round: held.round,
                    used: held.used,
                })
                .collect(),
            next_unit_counter: *next_unit_counter,
            bulk_count: *bulk_count,
            spent_units: spent.units,
            spent_techs: spent.techs,
            spent_levels: spent.levels,
            spent_cards: spent.cards,
            gold_from_cards: *gold_from_cards,
        }
    }
}

impl From<&PlacedPack> for FilePack {
    fn from(placed: &PlacedPack) -> FilePack {
        FilePack {
            kind: placed.kind as u8,
            x: placed.centre.x.raw(),
            y: placed.centre.y.raw(),
            rotated: placed.rotated,
            first_unit_id: placed.first_unit_id.0,
            round: placed.round,
            level: placed.level,
            xp: placed.xp,
            paid: placed.paid,
        }
    }
}

impl FileSituation {
    /// The situation these fields say, or `None` when a number names a kind,
    /// a tech or a card that does not exist, or cards are listed for an
    /// offer that is not given. Whether a match can start from it is
    /// [`Situation::start`]'s to say.
    pub fn read(&self) -> Option<Situation> {
        let cards = all(&self.offer_cards, |offered| {
            Some(OfferedCard {
                card: Card::from_number(offered.card)?,
                kind: optional(offered.kind, UnitKind::from_number)?,
            })
        })?;
        let wild_kinds = all(&self.wild_kinds, |wild| {
            Some((Slot(wild.slot), UnitKind::from_number(wild.kind)?))
        })?;
        let listed = !cards.is_empty() || !wild_kinds.is_empty();
        let offer = match self.offer {
            FileOfferState::Given => StartingOffer::Given(Offer { cards, wild_kinds }),
            FileOfferState::Drawn | FileOfferState::None if listed => return None,
            FileOfferState::Drawn => StartingOffer::Drawn,
            FileOfferState::None => StartingOffer::None,
        };
        Some(Situation {
            banned: all(&self.banned, |&kind| UnitKind::from_number(kind))?,
            round: self.round,
            offer,
            seed_before: self.seed_before,
            fought: self
                .fought
                .iter()
                .map(|pairs| pairs.iter().map(|p| (Slot(p.a), Slot(p.b))).collect())
                .collect(),
            unpaired: (self.unpaired != NOTHING).then_some(Slot(self.unpaired)),
            players: all(&self.players, FilePlayer::read)?,
        })
    }

    /// The round whose build phase the match started in.
    pub fn round(&self) -> u32 {
        self.round
    }
}

impl FilePlayer {
    fn read(&self) -> Option<SituationPlayer> {
        Some(SituationPlayer {
            slot: Slot(self.slot),
            lp: self.lp,
            gold: self.gold,
            points: self.points,
            out: self.out,
            packs: all(&self.packs, |placed| {
                Some(PlacedPack {
                    kind: UnitKind::from_number(placed.kind)?,
                    centre: Vec2 {
                        x: Fx::from_raw(placed.x),
                        y: Fx::from_raw(placed.y),
                    },
                    rotated: placed.rotated,
                    first_unit_id: UnitId(placed.first_unit_id),
                    round: placed.round,
                    level: placed.level,
                    xp: placed.xp,
                    paid: placed.paid,
                })
            })?,
            techs: all(&self.techs, |owned| {
                Some(OwnedTech {
                    kind: UnitKind::from_number(owned.kind)?,
                    tech: Tech::from_number(owned.tech)?,
                })
            })?,
            cards: all(&self.cards, |held| {
                Some(HeldCard {
                    card: Card::from_number(held.card)?,
                    kind: optional(held.kind, UnitKind::from_number)?,
                    tech: optional(held.tech, Tech::from_number)?,
                    round: held.round,
                    used: held.used,
                })
            })?,
            next_unit_counter: self.next_unit_counter,
            bulk_count: self.bulk_count,
            spent: GoldSpent {
                units: self.spent_units,
                techs: self.spent_techs,
                levels: self.spent_levels,
                cards: self.spent_cards,
            },
            gold_from_cards: self.gold_from_cards,
        })
    }
}
