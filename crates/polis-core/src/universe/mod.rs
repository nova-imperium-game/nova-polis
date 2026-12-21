//! The universe of a round: galaxies, star systems and the worlds on their
//! orbits, who holds each world, and which systems each realm knows (the fog
//! of the unknown). It is drawn once from `universe.seed`, so the same numbers
//! give the same universe on every machine (okf/features/universe-worlds.md).

pub mod goods;
pub mod planet;
pub mod sky;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;

use polis_config::{GameMs, Param, Settings};

use crate::rng::Rng;
use crate::world::PlayerId;
pub use goods::{Estate, Good, PlanetKind};
pub use planet::{Energy, Facility, Planet, Price, Rates, Tick};
pub use sky::{BeltError, GalaxyKind, StarKind, SystemSky};

/// One thousand: the unit of shares in ‰.
pub const PER_MILLE: i64 = 1000;

/// A star system: galaxy and number, shown and stored as `g:s`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(into = "String", try_from = "String")]
pub struct SystemRef {
    /// The galaxy (1, 2, …).
    pub galaxy: u32,
    /// The system in the galaxy (1, 2, …).
    pub system: u32,
}

/// A world: galaxy, system and orbit, shown and stored as `g:s:p`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(into = "String", try_from = "String")]
pub struct Place {
    /// The galaxy.
    pub galaxy: u32,
    /// The system.
    pub system: u32,
    /// The orbit (1, 2, …).
    pub position: u32,
}

impl Place {
    /// The system the world belongs to.
    #[must_use]
    pub fn system_ref(self) -> SystemRef {
        SystemRef {
            galaxy: self.galaxy,
            system: self.system,
        }
    }
}

impl fmt::Display for SystemRef {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}:{}", self.galaxy, self.system)
    }
}

impl fmt::Display for Place {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}:{}:{}", self.galaxy, self.system, self.position)
    }
}

/// A text that is not a place.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("Kein Ort: {0}")]
pub struct NoPlace(pub String);

fn numbers(text: &str) -> Result<Vec<u32>, NoPlace> {
    text.split(':')
        .map(|part| part.parse().map_err(|_| NoPlace(text.to_owned())))
        .collect()
}

impl From<SystemRef> for String {
    fn from(system: SystemRef) -> Self {
        system.to_string()
    }
}

impl From<Place> for String {
    fn from(place: Place) -> Self {
        place.to_string()
    }
}

impl TryFrom<String> for SystemRef {
    type Error = NoPlace;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl TryFrom<String> for Place {
    type Error = NoPlace;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl FromStr for SystemRef {
    type Err = NoPlace;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match numbers(text)?.as_slice() {
            [galaxy, system] => Ok(Self {
                galaxy: *galaxy,
                system: *system,
            }),
            _ => Err(NoPlace(text.to_owned())),
        }
    }
}

impl FromStr for Place {
    type Err = NoPlace;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match numbers(text)?.as_slice() {
            [galaxy, system, position] => Ok(Self {
                galaxy: *galaxy,
                system: *system,
                position: *position,
            }),
            _ => Err(NoPlace(text.to_owned())),
        }
    }
}

/// A galaxy: the rectangle its systems lie in, in map units.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Galaxy {
    /// The name.
    pub name: String,
    /// The west edge (map units).
    pub east: i64,
    /// The north edge.
    pub south: i64,
    /// The width.
    pub width: i64,
    /// The height.
    pub height: i64,
}

/// A star system and where it lies, in map units.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct StarSystem {
    /// Map units to the east.
    pub east: i64,
    /// Map units to the south.
    pub south: i64,
}

/// The universe of a round.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Universe {
    /// The galaxies by number.
    pub galaxies: BTreeMap<u32, Galaxy>,
    /// The star systems.
    pub systems: BTreeMap<SystemRef, StarSystem>,
    /// The worlds.
    pub planets: BTreeMap<Place, Planet>,
    /// The systems each realm knows; the rest lies in the fog.
    pub knowledge: BTreeMap<PlayerId, BTreeSet<SystemRef>>,
    /// The star kind and the asteroid belt of each system (`sky.*`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sky: BTreeMap<SystemRef, SystemSky>,
    /// Who mines each claimed asteroid belt.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub belt_claims: BTreeMap<SystemRef, PlayerId>,
}

/// The letters of a handle.
const HANDLE_LETTERS: usize = 3;

fn short_name(name: &str) -> String {
    name.chars()
        .filter(char::is_ascii_alphabetic)
        .take(HANDLE_LETTERS)
        .collect::<String>()
        .to_ascii_lowercase()
}

fn count(value: i64) -> u32 {
    u32::try_from(value.max(0)).unwrap_or(u32::MAX)
}

pub(crate) fn draw(random: &mut Rng, bound: i64) -> i64 {
    i64::try_from(random.below(u64::try_from(bound.max(0)).unwrap_or(0))).unwrap_or(0)
}

impl Universe {
    /// Draws the universe from the numbers of `moment`.
    #[must_use]
    pub fn generate(settings: &Settings, moment: GameMs) -> Self {
        let value = |param| settings.value(param, moment);
        let mut random = Rng::new(u64::try_from(value(Param::UniverseSeed)).unwrap_or(0));
        let systems = value(Param::UniverseSystemsPerGalaxy);
        let spacing = value(Param::UniverseSystemSpacing);
        let jitter = value(Param::UniverseSystemJitter);
        let columns = (1..=systems).find(|side| side * side >= systems).unwrap_or(1);
        let rows = (systems + columns - 1) / columns;
        let (slots_min, slots_max) = (value(Param::WorldsSlotsMin), value(Param::WorldsSlotsMax));
        let mut universe = Self::default();
        for galaxy in 1..=count(value(Param::UniverseGalaxies)) {
            let left = i64::from(galaxy - 1) * value(Param::UniverseGalaxySpacing);
            universe.galaxies.insert(
                galaxy,
                Galaxy {
                    name: format!("Galaxie {galaxy}"),
                    east: left,
                    south: 0,
                    width: columns * spacing,
                    height: rows * spacing,
                },
            );
            for system in 1..=count(systems) {
                let index = i64::from(system - 1);
                let star = StarSystem {
                    east: left + (index % columns) * spacing + draw(&mut random, jitter + jitter + 1) - jitter,
                    south: (index / columns) * spacing + draw(&mut random, jitter + jitter + 1) - jitter,
                };
                let here = SystemRef { galaxy, system };
                universe.systems.insert(here, star);
                if draw(&mut random, PER_MILLE) >= value(Param::UniversePlanetChance) {
                    continue;
                }
                for _ in 0..=draw(&mut random, value(Param::UniversePlanetsPerSystem)) {
                    let position = count(draw(&mut random, value(Param::UniverseOrbits)) + 1);
                    let place = Place {
                        galaxy,
                        system,
                        position,
                    };
                    let kinds = PlanetKind::ALL;
                    let kind =
                        kinds[usize::try_from(draw(&mut random, kinds.len().try_into().unwrap_or(0))).unwrap_or(0)];
                    let turn = draw(&mut random, PER_MILLE);
                    let slots = slots_min + draw(&mut random, (slots_max - slots_min + 1).max(1));
                    universe.planets.entry(place).or_insert_with(|| {
                        Planet::unclaimed(format!("Welt {galaxy}-{system}-{position}"), kind, turn, slots)
                    });
                }
            }
        }
        universe.draw_sky(settings, moment);
        universe
    }

    /// The worlds of `player`.
    pub fn worlds_of(&self, player: PlayerId) -> impl Iterator<Item = (&Place, &Planet)> {
        self.planets
            .iter()
            .filter(move |(_, planet)| planet.owner == Some(player))
    }

    /// The short handle of an own world in window keys, as in the study
    /// (`aur` for Aurelia): the first letters of its name in lower case; the
    /// place (`1-27-4`) when another world of the owner starts the same.
    #[must_use]
    pub fn handle(&self, place: Place) -> String {
        let Some(planet) = self.planets.get(&place) else {
            return place.to_string().replace(':', "-");
        };
        let short = short_name(&planet.name);
        let shared = self
            .planets
            .iter()
            .filter(|(other, world)| **other != place && world.owner.is_some() && world.owner == planet.owner)
            .any(|(_, world)| short_name(&world.name) == short);
        if shared || short.is_empty() {
            place.to_string().replace(':', "-")
        } else {
            short
        }
    }

    /// The own world of `player` with this handle.
    #[must_use]
    pub fn by_handle(&self, player: PlayerId, handle: &str) -> Option<Place> {
        self.worlds_of(player)
            .map(|(place, _)| *place)
            .find(|place| self.handle(*place) == handle)
    }

    /// Gives `player` a free world as the home of a new realm: a drawn free
    /// world with the starting stock and facilities, and the sight around it.
    /// `None` when no world is free.
    pub fn found_realm(&mut self, settings: &Settings, moment: GameMs, player: PlayerId) -> Option<Place> {
        let free: Vec<Place> = self
            .planets
            .iter()
            .filter(|(_, planet)| planet.owner.is_none())
            .map(|(place, _)| *place)
            .collect();
        let seed = u64::try_from(settings.value(Param::UniverseSeed, moment)).unwrap_or(0);
        let mut random = Rng::new(seed.wrapping_add(u64::from(player.0)));
        let pick = usize::try_from(random.below(u64::try_from(free.len()).unwrap_or(0))).unwrap_or(0);
        let home = *free.get(pick)?;
        let value = |param| settings.value(param, moment);
        let planet = self.planets.get_mut(&home)?;
        planet.owner = Some(player);
        planet.slots = value(Param::WorldsCapitalSlots);
        planet.first_world = true;
        planet.stock = [
            (Good::Adamant, value(Param::WorldsStartAdamant)),
            (Good::Psikristall, value(Param::WorldsStartPsikristall)),
            (Good::Promethium, value(Param::WorldsStartPromethium)),
        ]
        .into_iter()
        .collect();
        let extractor = value(Param::WorldsStartExtractorLevel);
        planet.facilities = [
            (Facility::AdamantDrill, extractor),
            (Facility::PsiQuarry, extractor),
            (Facility::PromethiumRefinery, extractor),
            (Facility::SunCathedral, value(Param::WorldsStartCathedralLevel)),
        ]
        .into_iter()
        .collect();
        self.reveal_around(player, home.system_ref(), value(Param::FogStartRadius));
        Some(home)
    }

    /// Hands `place` to `owner` (or frees it) and lets the owner know its system.
    pub fn grant(&mut self, place: Place, owner: Option<PlayerId>) -> bool {
        let Some(planet) = self.planets.get_mut(&place) else {
            return false;
        };
        if planet.owner != owner {
            // the first-hours rule belongs to the first owner, not to the world
            planet.first_world = false;
        }
        planet.owner = owner;
        if let Some(player) = owner {
            self.reveal(player, place.system_ref());
        }
        true
    }

    /// Lets `player` know `system`; the fog lifts there for good.
    pub fn reveal(&mut self, player: PlayerId, system: SystemRef) {
        self.knowledge.entry(player).or_default().insert(system);
    }

    /// Lets `player` know every system of the same galaxy within `radius`
    /// map units of `centre`.
    pub fn reveal_around(&mut self, player: PlayerId, centre: SystemRef, radius: i64) {
        let Some(middle) = self.systems.get(&centre).copied() else {
            return;
        };
        let near: Vec<SystemRef> = self
            .systems
            .iter()
            .filter(|(here, star)| {
                let (across, down) = (star.east - middle.east, star.south - middle.south);
                here.galaxy == centre.galaxy
                    && across.saturating_mul(across).saturating_add(down.saturating_mul(down))
                        <= radius.saturating_mul(radius)
            })
            .map(|(here, _)| *here)
            .collect();
        for here in near {
            self.reveal(player, here);
        }
    }

    /// Whether `player` knows `system`.
    #[must_use]
    pub fn knows(&self, player: PlayerId, system: SystemRef) -> bool {
        self.knowledge.get(&player).is_some_and(|known| known.contains(&system))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn small() -> Settings {
        let mut settings = Settings::defaults();
        settings.change(Param::UniverseGalaxies, 2, GameMs(0), false).unwrap();
        settings
            .change(Param::UniverseSystemsPerGalaxy, 10, GameMs(0), false)
            .unwrap();
        settings
    }

    #[test]
    fn the_first_world_is_free_of_hurdles_for_its_first_owner_only() {
        let settings = small();
        let mut universe = Universe::generate(&settings, GameMs(0));
        let home = universe.found_realm(&settings, GameMs(0), PlayerId(1)).unwrap();
        assert!(universe.planets[&home].first_world);
        assert!(universe.grant(home, Some(PlayerId(1))));
        assert!(universe.planets[&home].first_world, "the same owner keeps it");
        assert!(universe.grant(home, Some(PlayerId(2))));
        assert!(!universe.planets[&home].first_world, "a conqueror gets no such grace");
    }

    #[test]
    fn places_read_and_show() {
        let place: Place = "1:27:4".parse().unwrap();
        assert_eq!(
            place,
            Place {
                galaxy: 1,
                system: 27,
                position: 4
            }
        );
        assert_eq!(place.to_string(), "1:27:4");
        assert_eq!(place.system_ref().to_string(), "1:27");
        assert_eq!("1:27".parse::<SystemRef>(), Ok(place.system_ref()));
        assert_eq!("1:27".parse::<Place>(), Err(NoPlace("1:27".to_owned())));
        assert_eq!("1:x".parse::<SystemRef>(), Err(NoPlace("1:x".to_owned())));
        assert_eq!("1:2:3".parse::<SystemRef>(), Err(NoPlace("1:2:3".to_owned())));
        assert_eq!(NoPlace("a".to_owned()).to_string(), "Kein Ort: a");
    }

    #[test]
    fn the_same_seed_gives_the_same_universe() {
        let settings = small();
        let first = Universe::generate(&settings, GameMs(0));
        assert_eq!(first, Universe::generate(&settings, GameMs(0)));
        let mut other = small();
        other.change(Param::UniverseSeed, 28, GameMs(0), false).unwrap();
        assert_ne!(first, Universe::generate(&other, GameMs(0)));
    }

    #[test]
    fn the_universe_follows_its_numbers() {
        let settings = small();
        let universe = Universe::generate(&settings, GameMs(0));
        assert_eq!(universe.galaxies.len(), 2);
        assert_eq!(universe.systems.len(), 20);
        assert_eq!(
            universe.galaxies[&2],
            Galaxy {
                name: "Galaxie 2".to_owned(),
                east: 20_000,
                south: 0,
                width: 2400,
                height: 1800
            }
        );
        for (here, star) in &universe.systems {
            let galaxy = &universe.galaxies[&here.galaxy];
            let index = i64::from(here.system - 1);
            let (column, row) = (index % 4, index / 4);
            assert!((star.east - galaxy.east - column * 600).abs() <= 200, "{here}");
            assert!((star.south - row * 600).abs() <= 200, "{here}");
        }
        assert!(!universe.planets.is_empty());
        for (place, planet) in &universe.planets {
            assert!(universe.systems.contains_key(&place.system_ref()));
            assert!((1..=15).contains(&place.position));
            assert!((1..=4).contains(&planet.slots));
            assert!((0..1000).contains(&planet.turn_permille));
            assert_eq!(planet.owner, None);
            assert_eq!(
                planet.name,
                format!("Welt {}-{}-{}", place.galaxy, place.system, place.position)
            );
        }
        let per_system = |universe: &Universe, system: SystemRef| {
            universe
                .planets
                .keys()
                .filter(|place| place.system_ref() == system)
                .count()
        };
        assert!(
            universe
                .systems
                .keys()
                .all(|system| per_system(&universe, *system) <= 4)
        );
    }

    #[test]
    fn the_chance_and_the_jitter_are_numbers() {
        let mut settings = small();
        settings
            .change(Param::UniversePlanetChance, 1000, GameMs(0), false)
            .unwrap();
        settings
            .change(Param::UniverseSystemJitter, 0, GameMs(0), false)
            .unwrap();
        settings
            .change(Param::UniversePlanetsPerSystem, 1, GameMs(0), false)
            .unwrap();
        settings.change(Param::UniverseOrbits, 1, GameMs(0), false).unwrap();
        settings.change(Param::WorldsSlotsMin, 2, GameMs(0), false).unwrap();
        settings.change(Param::WorldsSlotsMax, 2, GameMs(0), false).unwrap();
        let universe = Universe::generate(&settings, GameMs(0));
        assert_eq!(universe.planets.len(), 20, "every system has its one world");
        assert!(universe.planets.values().all(|planet| planet.slots == 2));
        assert_eq!(
            universe.systems[&SystemRef { galaxy: 1, system: 6 }],
            StarSystem { east: 600, south: 600 }
        );
        assert!(universe.planets.keys().all(|place| place.position == 1));
        settings
            .change(Param::UniversePlanetChance, 1, GameMs(0), false)
            .unwrap();
        settings.change(Param::UniverseSeed, 3, GameMs(0), false).unwrap();
        assert!(Universe::generate(&settings, GameMs(0)).planets.len() < 3);
    }

    #[test]
    fn a_new_realm_gets_a_free_home_and_sight() {
        let settings = small();
        let mut universe = Universe::generate(&settings, GameMs(0));
        let lea = PlayerId(1);
        let home = universe.found_realm(&settings, GameMs(0), lea).unwrap();
        let planet = &universe.planets[&home];
        assert_eq!(planet.owner, Some(lea));
        assert_eq!(planet.slots, 5);
        assert_eq!(planet.stock_of(Good::Adamant), 20_000);
        assert_eq!(planet.stock_of(Good::Psikristall), 10_000);
        assert_eq!(planet.stock_of(Good::Promethium), 5000);
        assert_eq!(planet.level(Facility::AdamantDrill), 1);
        assert_eq!(planet.level(Facility::PsiQuarry), 1);
        assert_eq!(planet.level(Facility::PromethiumRefinery), 1);
        assert_eq!(planet.level(Facility::SunCathedral), 2);
        assert_eq!(universe.worlds_of(lea).count(), 1);
        assert!(universe.knows(lea, home.system_ref()));
        let centre = universe.systems[&home.system_ref()];
        for (here, star) in &universe.systems {
            let (across, down) = (star.east - centre.east, star.south - centre.south);
            let near = here.galaxy == home.galaxy && across * across + down * down <= 1300 * 1300;
            assert_eq!(universe.knows(lea, *here), near, "{here}");
        }
        let tom = universe.found_realm(&settings, GameMs(0), PlayerId(2)).unwrap();
        assert_ne!(tom, home);
        assert!(!universe.knows(PlayerId(3), home.system_ref()));
    }

    #[test]
    fn no_free_world_no_realm() {
        let settings = small();
        let mut universe = Universe::default();
        assert_eq!(universe.found_realm(&settings, GameMs(0), PlayerId(1)), None);
        universe.reveal_around(PlayerId(1), SystemRef { galaxy: 1, system: 1 }, 10);
        assert!(universe.knowledge.is_empty());
    }

    #[test]
    fn a_world_changes_hands() {
        let settings = small();
        let mut universe = Universe::generate(&settings, GameMs(0));
        let place = *universe.planets.keys().next().unwrap();
        assert!(universe.grant(place, Some(PlayerId(4))));
        assert_eq!(universe.planets[&place].owner, Some(PlayerId(4)));
        assert!(universe.knows(PlayerId(4), place.system_ref()));
        assert!(universe.grant(place, None));
        assert_eq!(universe.planets[&place].owner, None);
        let nowhere = Place {
            galaxy: 9,
            system: 9,
            position: 9,
        };
        assert!(!universe.grant(nowhere, Some(PlayerId(4))));
    }

    #[test]
    fn worlds_have_short_handles() {
        let settings = small();
        let mut universe = Universe::generate(&settings, GameMs(0));
        let places: Vec<Place> = universe.planets.keys().copied().take(3).collect();
        for (place, name) in places.iter().zip(["Aurelia", "Kestrel", "Kesselstein"]) {
            universe.grant(*place, Some(PlayerId(1)));
            universe.planets.get_mut(place).unwrap().name = name.to_owned();
        }
        assert_eq!(universe.handle(places[0]), "aur");
        let kestrel = places[1].to_string().replace(':', "-");
        assert_eq!(universe.handle(places[1]), kestrel);
        assert_eq!(universe.by_handle(PlayerId(1), "aur"), Some(places[0]));
        assert_eq!(universe.by_handle(PlayerId(1), &kestrel), Some(places[1]));
        assert_eq!(universe.by_handle(PlayerId(2), "aur"), None);
        universe.grant(places[2], Some(PlayerId(2)));
        assert_eq!(universe.handle(places[1]), "kes", "another realm does not count");
        universe.planets.get_mut(&places[0]).unwrap().name = "17".to_owned();
        assert_eq!(universe.handle(places[0]), places[0].to_string().replace(':', "-"));
        let nowhere = Place {
            galaxy: 9,
            system: 8,
            position: 7,
        };
        assert_eq!(universe.handle(nowhere), "9-8-7");
        assert_eq!(short_name("Nox"), "nox");
    }

    #[test]
    fn the_grid_and_the_draws_cover_their_whole_range() {
        let mut settings = small();
        settings
            .change(Param::UniverseSystemsPerGalaxy, 9, GameMs(0), false)
            .unwrap();
        settings
            .change(Param::UniverseSystemJitter, 1, GameMs(0), false)
            .unwrap();
        settings
            .change(Param::UniversePlanetChance, 1000, GameMs(0), false)
            .unwrap();
        let universe = Universe::generate(&settings, GameMs(0));
        assert_eq!(universe.galaxies[&1].height, 1800, "three rows of three");
        let (mut east, mut south) = (BTreeSet::new(), BTreeSet::new());
        for (here, star) in &universe.systems {
            let index = i64::from(here.system - 1);
            let galaxy = &universe.galaxies[&here.galaxy];
            east.insert(star.east - galaxy.east - (index % 3) * 600);
            south.insert(star.south - (index / 3) * 600);
        }
        assert_eq!(east, BTreeSet::from([-1, 0, 1]));
        assert_eq!(south, BTreeSet::from([-1, 0, 1]));
        let slots: BTreeSet<i64> = universe.planets.values().map(|planet| planet.slots).collect();
        assert_eq!(slots, BTreeSet::from([1, 2, 3, 4]));
    }

    #[test]
    fn sight_reaches_up_and_down() {
        let mut settings = small();
        settings
            .change(Param::UniverseSystemJitter, 0, GameMs(0), false)
            .unwrap();
        let mut universe = Universe::generate(&settings, GameMs(0));
        let below = SystemRef { galaxy: 1, system: 9 };
        universe.reveal_around(PlayerId(1), below, 600);
        let known: Vec<u32> = universe.knowledge[&PlayerId(1)]
            .iter()
            .map(|here| here.system)
            .collect();
        assert_eq!(known, vec![5, 9, 10]);
        let right = SystemRef { galaxy: 2, system: 10 };
        universe.reveal_around(PlayerId(2), right, 600);
        let known: Vec<u32> = universe.knowledge[&PlayerId(2)]
            .iter()
            .map(|here| here.system)
            .collect();
        assert_eq!(known, vec![6, 9, 10]);
    }
}
