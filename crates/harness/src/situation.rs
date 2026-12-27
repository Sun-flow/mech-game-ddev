//! The situation file of `play --situation FILE` (SPECS.md sections 13.5 and
//! 13.11): JSON with the fields of a situation by name, kinds, techs and
//! cards by the names the event log uses, and everything that is left out at
//! its default.

use std::path::Path;

use protocol::message::MatchSettings;
use serde::Deserialize;
use sim::rules::situation::{Situation, SituationPlayer, StartingOffer};
use sim::{
    Card, Fx, HeldCard, LayoutId, Offer, OfferedCard, OwnedTech, Slot, Tech, UnitKind, Vec2,
    WallLayoutId,
};

/// Printed when a situation file cannot be used; the reason follows it.
pub(crate) const CANNOT_READ: &str = "That situation file could not be read:";

/// What a situation file asks for: the match and the situation it starts
/// from.
#[derive(Clone)]
pub(crate) struct SituationFile {
    pub layout: LayoutId,
    pub walls: u8,
    pub situation: Situation,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct JsonSituation {
    layout: Option<String>,
    #[serde(default)]
    walls: u8,
    round: Option<u32>,
    #[serde(default)]
    banned: Vec<String>,
    offer: Option<JsonOffer>,
    #[serde(default)]
    seed_before: u64,
    #[serde(default)]
    fought: Vec<Vec<(u8, u8)>>,
    unpaired: Option<u8>,
    #[serde(default)]
    players: Vec<JsonPlayer>,
}

/// `"drawn"`, `"none"` or the cards.
#[derive(Deserialize)]
#[serde(untagged)]
enum JsonOffer {
    Named(String),
    Given(JsonGiven),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct JsonGiven {
    cards: Vec<JsonOffered>,
    #[serde(default)]
    wild_kinds: Vec<JsonWild>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct JsonOffered {
    card: String,
    kind: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct JsonWild {
    slot: u8,
    kind: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct JsonPlayer {
    slot: u8,
    lp: Option<i32>,
    gold: Option<u32>,
    points: Option<u32>,
    out: Option<u32>,
    #[serde(default)]
    packs: Vec<JsonPack>,
    #[serde(default)]
    techs: Vec<JsonTech>,
    #[serde(default)]
    cards: Vec<JsonCard>,
    next_unit_counter: Option<u32>,
    #[serde(default)]
    bulk_count: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct JsonPack {
    kind: String,
    x: i32,
    y: i32,
    #[serde(default)]
    rotated: bool,
    level: Option<u32>,
    #[serde(default)]
    xp: u32,
    round: Option<u32>,
    paid: Option<u32>,
    first_unit_counter: Option<u32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct JsonTech {
    kind: String,
    tech: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct JsonCard {
    card: String,
    kind: Option<String>,
    tech: Option<String>,
    round: Option<u32>,
    #[serde(default)]
    used: bool,
}

/// Reads the situation file at `path`; or why it cannot be used, in one
/// line.
pub(crate) fn read(path: &Path) -> Result<SituationFile, String> {
    let bytes = std::fs::read(path).map_err(|_| "there is no such file".to_string())?;
    let json: JsonSituation = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    json.read()
}

/// The one of `all` that `name_of` gives `name`.
fn named<T: Copy>(
    what: &str,
    all: impl IntoIterator<Item = T>,
    name_of: impl Fn(T) -> String,
    name: &str,
) -> Result<T, String> {
    all.into_iter()
        .find(|&one| name_of(one) == name)
        .ok_or_else(|| format!("there is no {what} {name:?}"))
}

fn kind_named(name: &str) -> Result<UnitKind, String> {
    named(
        "kind",
        UnitKind::ALL,
        |kind| kind.name().to_lowercase(),
        name,
    )
}

fn tech_named(name: &str) -> Result<Tech, String> {
    named(
        "tech",
        Tech::ALL,
        |tech| tech.identifier().to_string(),
        name,
    )
}

fn card_named(name: &str) -> Result<Card, String> {
    named(
        "card",
        Card::ALL,
        |card| card.identifier().to_string(),
        name,
    )
}

impl JsonSituation {
    fn read(&self) -> Result<SituationFile, String> {
        let layout_name = self.layout.as_deref().unwrap_or("duel");
        let layout = crate::play::layout_named(layout_name)
            .ok_or_else(|| format!("there is no layout {layout_name:?}"))?;
        let settings = MatchSettings {
            walls: self.walls,
            ..MatchSettings::against_ai_start()
        };
        let walls = WallLayoutId(self.walls);
        if walls != WallLayoutId::NONE && !sim::data::layout(layout).allows_walls(walls) {
            return Err(format!("{layout_name} has no walls {}", self.walls));
        }
        let mut situation = Situation::new(layout, &settings.rules(), self.round.unwrap_or(1));
        situation.banned = all(&self.banned, |name| kind_named(name))?;
        situation.offer = match &self.offer {
            None => StartingOffer::Drawn,
            Some(offer) => offer.read()?,
        };
        situation.seed_before = self.seed_before;
        situation.fought = self
            .fought
            .iter()
            .map(|pairs| pairs.iter().map(|&(a, b)| (Slot(a), Slot(b))).collect())
            .collect();
        situation.unpaired = self.unpaired.map(Slot);
        for given in &self.players {
            let player = situation
                .player_mut(Slot(given.slot))
                .ok_or_else(|| format!("{layout_name} has no player {}", given.slot))?;
            given.write_to(player)?;
        }
        // Asked now, so that the reason can be said.
        situation
            .start(layout, walls, settings.rules())
            .map_err(|fault| fault.to_string())?;
        Ok(SituationFile {
            layout,
            walls: self.walls,
            situation,
        })
    }
}

/// Every item of `items` read by `read`, or the first refusal.
fn all<A, B>(items: &[A], read: impl Fn(&A) -> Result<B, String>) -> Result<Vec<B>, String> {
    items.iter().map(read).collect()
}

impl JsonOffer {
    fn read(&self) -> Result<StartingOffer, String> {
        match self {
            JsonOffer::Named(name) if name == "drawn" => Ok(StartingOffer::Drawn),
            JsonOffer::Named(name) if name == "none" => Ok(StartingOffer::None),
            JsonOffer::Named(name) => Err(format!("there is no offer {name:?}")),
            JsonOffer::Given(given) => Ok(StartingOffer::Given(Offer {
                cards: all(&given.cards, |offered| {
                    Ok(OfferedCard {
                        card: card_named(&offered.card)?,
                        kind: offered.kind.as_deref().map(kind_named).transpose()?,
                    })
                })?,
                wild_kinds: all(&given.wild_kinds, |wild| {
                    Ok((Slot(wild.slot), kind_named(&wild.kind)?))
                })?,
            })),
        }
    }
}

impl JsonPlayer {
    /// Writes what the file gives of the player into `player`, who holds the
    /// defaults.
    fn write_to(&self, player: &mut SituationPlayer) -> Result<(), String> {
        player.lp = self.lp.unwrap_or(player.lp);
        player.gold = self.gold.unwrap_or(player.gold);
        player.points = self.points.unwrap_or(player.points);
        player.out = self.out;
        player.bulk_count = self.bulk_count;
        for given in &self.packs {
            let centre = Vec2 {
                x: Fx::from_int(given.x),
                y: Fx::from_int(given.y),
            };
            if let Some(counter) = given.first_unit_counter {
                player.next_unit_counter = counter;
            }
            player.place(kind_named(&given.kind)?, given.level.unwrap_or(1), centre);
            if let Some(placed) = player.packs.last_mut() {
                placed.rotated = given.rotated;
                placed.xp = given.xp;
                placed.round = given.round.unwrap_or(placed.round);
                placed.paid = given.paid.unwrap_or(placed.paid);
            }
        }
        if let Some(counter) = self.next_unit_counter {
            player.next_unit_counter = counter;
        }
        player.techs = all(&self.techs, |owned| {
            Ok(OwnedTech {
                kind: kind_named(&owned.kind)?,
                tech: tech_named(&owned.tech)?,
            })
        })?;
        player.cards = all(&self.cards, |held| {
            Ok(HeldCard {
                card: card_named(&held.card)?,
                kind: held.kind.as_deref().map(kind_named).transpose()?,
                tech: held.tech.as_deref().map(tech_named).transpose()?,
                round: held.round.unwrap_or(1),
                used: held.used,
            })
        })?;
        Ok(())
    }
}
