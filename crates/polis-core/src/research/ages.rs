//! The stages of a realm through a round (first hours, §7, §52), the era
//! each stage belongs to, the star date of the round (§19) and the next good
//! step the game names to a new player.

use polis_config::{GameMs, Param, Settings};

use super::tree::Tech;
use super::{astronomy, deepest};
use crate::universe::{Facility, Place};
use crate::world::{PlayerId, World};

/// An era of the round, named by the stages in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum Era {
    /// The cradle: one world, the first flights.
    Cradle,
    /// The voyage: contact and colonies.
    Voyage,
    /// The realms: shields, the galaxy.
    Realms,
    /// The expanse: other galaxies, sectors.
    Expanse,
    /// The monuments.
    Monuments,
    /// The dusk: the astrophages and the first signs.
    Dusk,
    /// The last stars.
    LastStars,
}

impl Era {
    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Era::Cradle => "Zeitalter der Wiege",
            Era::Voyage => "Zeitalter der Fahrt",
            Era::Realms => "Zeitalter der Reiche",
            Era::Expanse => "Zeitalter der Weite",
            Era::Monuments => "Zeitalter der Monumente",
            Era::Dusk => "Zeitalter der Dämmerung",
            Era::LastStars => "Zeitalter der letzten Sterne",
        }
    }
}

/// One stage of the round, from the landing to the storm.
#[derive(Clone, Copy, Debug)]
pub struct Stage {
    /// Its name.
    pub name: &'static str,
    /// What is new in it.
    pub new: &'static str,
    /// Its era.
    pub epoch: Era,
    reached: Option<Reached>,
}

/// Whether a realm has reached a stage.
type Reached = fn(&World, PlayerId, &Settings, GameMs) -> bool;

/// A stage reached under a condition; a stage without one is the start.
#[expect(clippy::unnecessary_wraps, reason = "it turns a closure into the field type")]
const fn when(condition: Reached) -> Option<Reached> {
    Some(condition)
}

fn sees(world: &World, player: PlayerId, level: i64) -> bool {
    astronomy(world, player) >= level
}

fn worlds(world: &World, player: PlayerId) -> i64 {
    i64::try_from(world.universe.worlds_of(player).count()).unwrap_or(i64::MAX)
}

/// The stages in order; a realm stands on the last one it has reached.
pub const STAGES: &[Stage] = &[
    Stage {
        name: "Landung",
        new: "Eine Welt, ein kleiner Bauplatz. Die Kommandozentrale nennt den nächsten Schritt.",
        epoch: Era::Cradle,
        reached: None,
    },
    Stage {
        name: "Koordinaten",
        new: "Astronomie 1: dein System mit Koordinaten, die Nachbarn im Nebel.",
        epoch: Era::Cradle,
        reached: when(|world, player, settings, moment| {
            sees(world, player, settings.value(Param::StageCoordinatesAstronomy, moment))
        }),
    },
    Stage {
        name: "Erster Flug",
        new: "Kommunikation 1: die Schiffsschmiede, erste kleine Schiffe, der Orbit.",
        epoch: Era::Cradle,
        reached: when(|world, player, _, _| super::knows(world, player, Tech::Communication1)),
    },
    Stage {
        name: "Erster Kontakt",
        new: "Kommunikation 3: Satelliten, Nachrichten, die Gilde.",
        epoch: Era::Voyage,
        reached: when(|world, player, _, _| {
            super::knows(world, player, Tech::Communication3) || crate::guilds::guild_of(world, player).is_some()
        }),
    },
    Stage {
        name: "Kolonien",
        new: "Mehrere eigene Welten, Raubzüge, die Börse.",
        epoch: Era::Voyage,
        reached: when(|world, player, settings, moment| {
            worlds(world, player) >= settings.value(Param::StageColoniesWorlds, moment)
        }),
    },
    Stage {
        name: "Schild und Dock",
        new: "Verteidigung, Schildkuppel, Raumdock, große Rümpfe.",
        epoch: Era::Realms,
        reached: when(|world, player, _, _| super::knows(world, player, Tech::ShieldDome)),
    },
    Stage {
        name: "Galaxie",
        new: "Astronomie 3: die ganze Galaxie mit ihrem Kern, Belagerungen, der Herold.",
        epoch: Era::Realms,
        reached: when(|world, player, _, _| sees(world, player, super::astronomy::galaxy_level())),
    },
    Stage {
        name: "Zwischen den Galaxien",
        new: "Astronomie 4: die Nachbargalaxie, Expeditionen, Mutterschiffe.",
        epoch: Era::Expanse,
        reached: when(|world, player, _, _| sees(world, player, super::astronomy::galaxy_level() + 1)),
    },
    Stage {
        name: "Sektoren",
        new: "Viele Welten, Sektoren mit Schwerpunkt und Statthalter.",
        epoch: Era::Expanse,
        reached: when(|world, player, settings, moment| {
            worlds(world, player) >= settings.value(Param::StageSectorWorlds, moment)
        }),
    },
    Stage {
        name: "Monumente",
        new: "Tiefer Raum und Dyson-Schwarm, der Kampf um die Orte.",
        epoch: Era::Monuments,
        reached: when(|world, player, _, _| sees(world, player, deepest())),
    },
    Stage {
        name: "Zeichen",
        new: "Die Astrophagen, erste Zeichen der Macht von außen.",
        epoch: Era::Dusk,
        reached: when(|world, _, _, _| !world.research.blights.is_empty()),
    },
    Stage {
        name: "Der Sturm",
        new: "Die Macht von außen kommt. Die letzten Sterne erlöschen.",
        epoch: Era::LastStars,
        reached: when(|world, _, _, _| world.storm.is_some()),
    },
];

/// The stage of `player` (index into [`STAGES`]).
#[must_use]
pub fn stage(world: &World, player: PlayerId, settings: &Settings, moment: GameMs) -> usize {
    STAGES
        .iter()
        .rposition(|stage| {
            stage
                .reached
                .is_none_or(|reached| reached(world, player, settings, moment))
        })
        .unwrap_or(0)
}

/// The star date of the round in tenths: the round plays over a million
/// years, and the date shows roughly how far it is (§19).
#[must_use]
pub fn stardate_tenths(settings: &Settings, moment: GameMs) -> i64 {
    moment.0 / settings.value(Param::StardateMsPerTenth, moment).max(1)
}

/// The next good step of a new realm: what, where, why, and the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// What to do.
    pub what: String,
    /// Why.
    pub reason: &'static str,
    /// The window that does it.
    pub window: String,
}

/// The next good step for a realm in its first hours, while it is at most at
/// the stage of the first flight; `None` after.
#[must_use]
pub fn guide(world: &World, player: PlayerId, settings: &Settings, moment: GameMs) -> Option<Step> {
    let first_flight = STAGES.iter().position(|stage| stage.name == "Erster Flug")?;
    let reached = stage(world, player, settings, moment);
    // A guild alone (a friend's invitation) does not end the guide.
    let only_a_guild = reached == first_flight + 1 && !super::knows(world, player, Tech::Communication3);
    if reached > first_flight && !only_a_guild {
        return None;
    }
    let capital: Place = world.players.get(&player)?.capital?;
    let planet = world.universe.planets.get(&capital)?;
    let handle = world.universe.handle(capital);
    let studies = world.research.studies_of(player);
    let running = studies.running.is_some();
    if planet.level(Facility::AdamantDrill) <= settings.value(Param::WorldsStartExtractorLevel, moment) {
        return Some(Step {
            what: format!("Baue eine Adamant-Tiefbohrung auf der Erzader von {} aus", planet.name),
            reason: "Adamant brauchst du für jede Forschung und jeden Bau, damit dein Reich wächst.",
            window: format!("world:{handle}:bauen"),
        });
    }
    let coordinates = settings.value(Param::StageCoordinatesAstronomy, moment);
    let flies = studies.astronomy >= coordinates && studies.knows(Tech::Communication1);
    if running && !flies {
        return Some(Step {
            what: format!("Baue derweil auf der Erzader von {} weiter aus", planet.name),
            reason: "Deine Forschung läuft; mehr Adamant verkürzt die nächste.",
            window: format!("world:{handle}:bauen"),
        });
    }
    if studies.astronomy < coordinates {
        return Some(Step {
            what: format!("Erforsche Astronomie {coordinates}"),
            reason: "Damit siehst du die Systeme um deine Heimat und deine Nachbarn.",
            window: "astro".to_owned(),
        });
    }
    if !studies.knows(Tech::Communication1) {
        return Some(Step {
            what: "Erforsche Kommunikation 1".to_owned(),
            reason: "Sie bringt dir die erste Raumfahrt, damit deine Schiffe fliegen.",
            window: "research".to_owned(),
        });
    }
    None
}
