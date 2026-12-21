//! Astronomie: the horizon of a realm, stage by stage (§7, §34, first hours).
//! Each level lifts the fog further when it is done.

use polis_config::{GameMs, Param, Settings};

use super::tree::grown;
use crate::universe::{Price, SystemRef, Universe};
use crate::world::PlayerId;

/// What a level of Astronomie shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Level {
    reach: Reach,
    name: &'static str,
    reveals: &'static str,
    brings: &'static str,
}

/// How far a level lets a realm see.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reach {
    /// The own system only.
    Home,
    /// Every system of the own galaxy within the radius around the home.
    Around(Param),
    /// The whole own galaxy.
    Galaxy,
    /// The own galaxy and the next one.
    NextGalaxy,
    /// Every galaxy.
    All,
}

/// The ladder; level 0 is the start.
const LADDER: &[Level] = &[
    Level {
        reach: Reach::Home,
        name: "Heimatsystem",
        reveals: "Nur dein eigenes System.",
        brings: "Du baust deine erste Welt auf. Alles andere ist dunkel.",
    },
    Level {
        reach: Reach::Around(Param::AstronomyRadiusNeighbourhood),
        name: "Nachbarschaft",
        reveals: "Die nächsten Systeme um deine Heimat.",
        brings: "Erste Nachbarn, erster Handel, erste Spähschädel.",
    },
    Level {
        reach: Reach::Around(Param::AstronomyRadiusSector),
        name: "Sektor",
        reveals: "Dein Arm der Galaxie.",
        brings: "Genug Raum für Kolonien und erste Konflikte.",
    },
    Level {
        reach: Reach::Galaxy,
        name: "Galaxie",
        reveals: "Deine ganze Galaxie mit ihrem Kern.",
        brings: "Die Kernpassage wird wählbar. Gilden teilen die Galaxie unter sich auf.",
    },
    Level {
        reach: Reach::NextGalaxy,
        name: "Nachbargalaxie",
        reveals: "Die nächste Galaxie und der Dunkle-Materie-Strom dazwischen.",
        brings: "Neue Sterntypen, neue Nachbarn, die Stromroute.",
    },
    Level {
        reach: Reach::All,
        name: "Galaxienhaufen",
        reveals: "Alle Galaxien, der Schlund und die Aschenkrone.",
        brings: "Riskante Passagen, Expeditionen in den Leerraum, Dunkle Materie.",
    },
    Level {
        reach: Reach::All,
        name: "Tiefer Raum",
        reveals: "Eine ferne Galaxie, deren Sterne nicht mehr leuchten.",
        brings: "Dort hat jemand Dyson-Sphären gebaut. Du kannst sie nachbauen. Und jemand sieht zurück.",
    },
];

/// The highest level of Astronomie.
#[must_use]
pub fn deepest() -> i64 {
    i64::try_from(LADDER.len()).unwrap_or(i64::MAX) - 1
}

/// The level of Astronomie that shows the whole own galaxy.
#[must_use]
pub fn galaxy_level() -> i64 {
    LADDER
        .iter()
        .position(|level| level.reach == Reach::Galaxy)
        .and_then(|index| i64::try_from(index).ok())
        .unwrap_or_else(deepest)
}

/// The level of Astronomie that shows the next galaxy as well.
#[must_use]
pub fn neighbour_level() -> i64 {
    level_of(Reach::NextGalaxy)
}

/// The level of Astronomie that shows every galaxy (the Galaxienhaufen).
#[must_use]
pub fn cluster_level() -> i64 {
    level_of(Reach::All)
}

fn level_of(reach: Reach) -> i64 {
    LADDER
        .iter()
        .position(|level| level.reach == reach)
        .and_then(|index| i64::try_from(index).ok())
        .unwrap_or_else(deepest)
}

/// A level of Astronomie with its price and time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AstroStage {
    /// The level (1 for the first to research).
    pub level: i64,
    /// Its name, such as „Nachbarschaft“.
    pub name: &'static str,
    /// What it shows.
    pub reveals: &'static str,
    /// What it opens to do.
    pub brings: &'static str,
    /// What it costs.
    pub price: Price,
    /// How long it takes, in ms of game time.
    pub duration_ms: i64,
}

/// The level `level` of Astronomie; `None` outside the ladder. Level 0 has no
/// price.
#[must_use]
pub fn astronomy_stage(settings: &Settings, moment: GameMs, level: i64) -> Option<AstroStage> {
    let entry = LADDER.get(usize::try_from(level).ok()?)?;
    let value = |param| settings.value(param, moment);
    let (price, duration_ms) = if level == 0 {
        (Price::default(), 0)
    } else {
        let growth = value(Param::AstronomyCostGrowthPermille);
        (
            Price {
                adamant: grown(value(Param::AstronomyCostAdamant), growth, level),
                psikristall: grown(value(Param::AstronomyCostPsikristall), growth, level),
            },
            grown(
                value(Param::AstronomyDurationMs),
                value(Param::AstronomyDurationGrowthPermille),
                level,
            ),
        )
    };
    Some(AstroStage {
        level,
        name: entry.name,
        reveals: entry.reveals,
        brings: entry.brings,
        price,
        duration_ms,
    })
}

/// The galaxy Astronomie shows next to the own one `home`: the next higher
/// one, or the next lower one for a realm in the last galaxy.
#[must_use]
pub fn neighbour_galaxy(universe: &Universe, home: u32) -> Option<u32> {
    universe
        .galaxies
        .keys()
        .copied()
        .find(|other| *other > home)
        .or_else(|| universe.galaxies.keys().copied().rfind(|other| *other < home))
}

/// Lifts the fog for `player` as the level `level` shows it, around `home`.
pub fn reveal(
    universe: &mut Universe,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    home: SystemRef,
    level: i64,
) {
    let galaxy = |universe: &Universe, wanted: &dyn Fn(u32) -> bool| -> Vec<SystemRef> {
        universe
            .systems
            .keys()
            .filter(|system| wanted(system.galaxy))
            .copied()
            .collect()
    };
    let Some(entry) = usize::try_from(level).ok().and_then(|index| LADDER.get(index)) else {
        return;
    };
    let systems = match entry.reach {
        Reach::Home => vec![home],
        Reach::Around(radius) => return universe.reveal_around(player, home, settings.value(radius, moment)),
        Reach::Galaxy => galaxy(universe, &|other| other == home.galaxy),
        Reach::NextGalaxy => {
            let next = neighbour_galaxy(universe, home.galaxy);
            galaxy(universe, &|other| other == home.galaxy || Some(other) == next)
        }
        Reach::All => galaxy(universe, &|_| true),
    };
    for system in systems {
        universe.reveal(player, system);
    }
}
