//! The sky of the systems: each star system has a star kind with a plus and a
//! minus for the Sonnenkathedralen and the extractors of its worlds, and some
//! have an asteroid belt that a realm with a world there may claim late in the
//! round; a claimed belt yields Adamant to the claimant alone
//! (okf/features/v3-study-ideas.md §2 and §12).

use polis_config::{GameMs, Param, Settings};

use super::{Good, PER_MILLE, Place, SystemRef, Universe, draw};
use crate::rng::Rng;
use crate::world::PlayerId;

/// Mixed into the seed so that the sky has a random stream of its own.
const SKY_SALT: u64 = u64::from_le_bytes(*b"nova-sky");

/// The kind of a galaxy (study jsO): the galaxies of a round take the kinds in
/// turn, so a round with three galaxies has one of each.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GalaxyKind {
    /// A spiral galaxy.
    #[default]
    Spiral,
    /// An irregular dwarf galaxy.
    IrregularDwarf,
    /// An elliptical galaxy.
    Elliptical,
}

impl GalaxyKind {
    /// Every galaxy kind, in the order the galaxies take them.
    pub const ALL: &[GalaxyKind] = &[GalaxyKind::Spiral, GalaxyKind::IrregularDwarf, GalaxyKind::Elliptical];

    /// The kind of galaxy number `galaxy` (1, 2, …).
    #[must_use]
    pub fn of_galaxy(galaxy: u32) -> Self {
        let turn = usize::try_from(galaxy.saturating_sub(1)).unwrap_or(0);
        Self::ALL[turn % Self::ALL.len()]
    }

    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Spiral => "Spiralgalaxie",
            Self::IrregularDwarf => "Irreguläre Zwerggalaxie",
            Self::Elliptical => "Elliptische Galaxie",
        }
    }
}

/// The kind of the star of a system (study jsO, `STYPE`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StarKind {
    /// Balanced: no plus, no minus.
    YellowDwarf,
    /// Two suns.
    TwinStar,
    /// A quiet, long-lived star.
    RedDwarf,
    /// A cold giant.
    ColdGiant,
    /// A blue giant.
    BlueGiant,
    /// The remnant of a star.
    WhiteDwarf,
    /// A pulsar.
    Pulsar,
    /// A protostar in a nebula.
    Nebula,
}

impl StarKind {
    /// Every star kind, in a fixed order.
    pub const ALL: &[StarKind] = &[
        StarKind::YellowDwarf,
        StarKind::TwinStar,
        StarKind::RedDwarf,
        StarKind::ColdGiant,
        StarKind::BlueGiant,
        StarKind::WhiteDwarf,
        StarKind::Pulsar,
        StarKind::Nebula,
    ];

    /// The stable code used by the server and the frontend.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::YellowDwarf => "gelb",
            Self::TwinStar => "zwilling",
            Self::RedDwarf => "rot",
            Self::ColdGiant => "kalt",
            Self::BlueGiant => "blau",
            Self::WhiteDwarf => "weiss",
            Self::Pulsar => "pulsar",
            Self::Nebula => "nebel",
        }
    }

    /// The German name (study jsO, `STYPE`).
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::YellowDwarf => "Gelbe Sonne",
            Self::TwinStar => "Zwillingsstern",
            Self::RedDwarf => "Roter Zwerg",
            Self::ColdGiant => "Kalter Riese",
            Self::BlueGiant => "Blauer Riese",
            Self::WhiteDwarf => "Weißer Zwerg",
            Self::Pulsar => "Pulsar",
            Self::Nebula => "Protostern im Nebel",
        }
    }

    /// The star kind with this code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|kind| kind.code() == code)
    }

    /// The weight of the kind when the sky is drawn (`sky.<kind>_weight`).
    #[must_use]
    pub fn weight_param(self) -> Param {
        match self {
            Self::YellowDwarf => Param::SkyYellowDwarfWeight,
            Self::TwinStar => Param::SkyTwinStarWeight,
            Self::RedDwarf => Param::SkyRedDwarfWeight,
            Self::ColdGiant => Param::SkyColdGiantWeight,
            Self::BlueGiant => Param::SkyBlueGiantWeight,
            Self::WhiteDwarf => Param::SkyWhiteDwarfWeight,
            Self::Pulsar => Param::SkyPulsarWeight,
            Self::Nebula => Param::SkyNebulaWeight,
        }
    }

    /// The Sonnenkathedralen under this star, in ‰ (`sky.<kind>_energy`).
    #[must_use]
    pub fn energy_param(self) -> Param {
        match self {
            Self::YellowDwarf => Param::SkyYellowDwarfEnergy,
            Self::TwinStar => Param::SkyTwinStarEnergy,
            Self::RedDwarf => Param::SkyRedDwarfEnergy,
            Self::ColdGiant => Param::SkyColdGiantEnergy,
            Self::BlueGiant => Param::SkyBlueGiantEnergy,
            Self::WhiteDwarf => Param::SkyWhiteDwarfEnergy,
            Self::Pulsar => Param::SkyPulsarEnergy,
            Self::Nebula => Param::SkyNebulaEnergy,
        }
    }

    /// The extractors under this star, in ‰ (`sky.<kind>_mine`).
    #[must_use]
    pub fn mine_param(self) -> Param {
        match self {
            Self::YellowDwarf => Param::SkyYellowDwarfMine,
            Self::TwinStar => Param::SkyTwinStarMine,
            Self::RedDwarf => Param::SkyRedDwarfMine,
            Self::ColdGiant => Param::SkyColdGiantMine,
            Self::BlueGiant => Param::SkyBlueGiantMine,
            Self::WhiteDwarf => Param::SkyWhiteDwarfMine,
            Self::Pulsar => Param::SkyPulsarMine,
            Self::Nebula => Param::SkyNebulaMine,
        }
    }
}

/// The sky of one system: its star and whether it has an asteroid belt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SystemSky {
    /// The kind of the star.
    pub kind: StarKind,
    /// Whether an asteroid belt circles the star.
    #[serde(default)]
    pub belt: bool,
}

/// Why a belt cannot be claimed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum BeltError {
    /// The system has no asteroid belt.
    #[error("In diesem System gibt es keinen Asteroidengürtel")]
    NoBelt,
    /// The belts are not open yet (`sky.belt_open_ms`).
    #[error("Die Asteroidengürtel sind noch nicht erschlossen")]
    TooEarly,
    /// The realm holds no world in the system.
    #[error("Du hast keine Welt in diesem System")]
    NoWorldHere,
    /// A realm already mines the belt.
    #[error("Der Gürtel ist schon vergeben")]
    Taken,
}

impl Universe {
    /// Lets `player` claim the asteroid belt of `system`: from then on it
    /// yields `sky.belt_adamant` per tick into the lowest own world there.
    ///
    /// # Errors
    ///
    /// [`BeltError`]: no belt, too early, no own world in the system, or
    /// already claimed (also by `player` itself).
    ///
    /// Only [`crate::World`] calls it, for the command `ClaimBelt`, so that
    /// every claim is the event `BeltClaimed` and a rebuild claims it again.
    pub(crate) fn claim_belt(
        &mut self,
        settings: &Settings,
        moment: GameMs,
        player: PlayerId,
        system: SystemRef,
    ) -> Result<(), BeltError> {
        if !self.sky.get(&system).is_some_and(|entry| entry.belt) {
            return Err(BeltError::NoBelt);
        }
        if moment.0 < settings.value(Param::SkyBeltOpenMs, moment) {
            return Err(BeltError::TooEarly);
        }
        let holds_world = self
            .planets
            .iter()
            .any(|(place, planet)| place.system_ref() == system && planet.owner == Some(player));
        if !holds_world {
            return Err(BeltError::NoWorldHere);
        }
        if self.belt_claims.contains_key(&system) {
            return Err(BeltError::Taken);
        }
        self.belt_claims.insert(system, player);
        Ok(())
    }

    /// Lets every claimed belt yield for `ticks` ticks into the lowest world
    /// its claimant holds in the system (`kept` says whether the claimant
    /// still keeps a world), never beyond the store. A claim whose holder
    /// keeps no world there is let go, so another realm may take the belt.
    pub(crate) fn yield_belts(
        &mut self,
        settings: &Settings,
        moment: GameMs,
        rates: &super::Rates,
        ticks: i64,
        kept: impl Fn(PlayerId, Place) -> bool,
    ) {
        let per_tick = settings.value(Param::SkyBeltAdamant, moment);
        let claims: Vec<(SystemRef, PlayerId)> = self
            .belt_claims
            .iter()
            .map(|(system, player)| (*system, *player))
            .collect();
        for (system, player) in claims {
            let Some(planet) = self
                .planets
                .iter_mut()
                .find(|(place, planet)| {
                    place.system_ref() == system && planet.owner == Some(player) && kept(player, **place)
                })
                .map(|(_, planet)| planet)
            else {
                self.belt_claims.remove(&system);
                continue;
            };
            let room = (planet.store(Good::Adamant, rates) - planet.stock_of(Good::Adamant)).max(0);
            let gained = per_tick.saturating_mul(ticks).min(room);
            let stock = planet.stock.entry(Good::Adamant).or_insert(0);
            *stock = stock.saturating_add(gained);
        }
    }

    /// Draws the sky of every system from a stream of its own, so that the
    /// systems and worlds drawn from the same seed do not change, and hands
    /// each world the numbers of its star.
    pub(super) fn draw_sky(&mut self, settings: &Settings, moment: GameMs) {
        let value = |param| settings.value(param, moment);
        let mut random = Rng::new(u64::try_from(value(Param::UniverseSeed)).unwrap_or(0) ^ SKY_SALT);
        let total: i64 = StarKind::ALL.iter().map(|kind| value(kind.weight_param()).max(0)).sum();
        let chance = value(Param::SkyBeltChance);
        let systems: Vec<SystemRef> = self.systems.keys().copied().collect();
        for system in systems {
            // A total of zero draws nothing (`Rng::below(0)` is 0): every star is yellow.
            let mut pick = draw(&mut random, total);
            let kind = StarKind::ALL
                .iter()
                .copied()
                .find(|kind| {
                    pick -= value(kind.weight_param()).max(0);
                    pick < 0
                })
                .unwrap_or(StarKind::YellowDwarf);
            let belt = draw(&mut random, PER_MILLE) < chance;
            self.sky.insert(system, SystemSky { kind, belt });
        }
        // Off until the sim shows the stars keep the balance (Richtquarz KPI).
        if value(Param::SkyStarsEffect) == 0 {
            return;
        }
        for (place, planet) in &mut self.planets {
            if let Some(sky) = self.sky.get(&place.system_ref()) {
                planet.star_energy_permille = value(sky.kind.energy_param());
                planet.star_mine_permille = value(sky.kind.mine_param());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::rng::Rng;
    use crate::universe::{Facility, Good, Place, Planet, PlanetKind, Rates};
    use crate::world::{Command, World};

    /// One day of game time in ms.
    const DAY_MS: i64 = 86_400_000;

    fn small() -> Settings {
        let mut settings = Settings::defaults();
        settings.change(Param::UniverseGalaxies, 2, GameMs(0), false).unwrap();
        settings
            .change(Param::UniverseSystemsPerGalaxy, 10, GameMs(0), false)
            .unwrap();
        settings
    }

    /// The weight, energy and mine numbers of each kind, spelled out so the
    /// draws can be set without the code under test.
    fn numbers() -> [(StarKind, Param, Param, Param); 8] {
        [
            (
                StarKind::YellowDwarf,
                Param::SkyYellowDwarfWeight,
                Param::SkyYellowDwarfEnergy,
                Param::SkyYellowDwarfMine,
            ),
            (
                StarKind::TwinStar,
                Param::SkyTwinStarWeight,
                Param::SkyTwinStarEnergy,
                Param::SkyTwinStarMine,
            ),
            (
                StarKind::RedDwarf,
                Param::SkyRedDwarfWeight,
                Param::SkyRedDwarfEnergy,
                Param::SkyRedDwarfMine,
            ),
            (
                StarKind::ColdGiant,
                Param::SkyColdGiantWeight,
                Param::SkyColdGiantEnergy,
                Param::SkyColdGiantMine,
            ),
            (
                StarKind::BlueGiant,
                Param::SkyBlueGiantWeight,
                Param::SkyBlueGiantEnergy,
                Param::SkyBlueGiantMine,
            ),
            (
                StarKind::WhiteDwarf,
                Param::SkyWhiteDwarfWeight,
                Param::SkyWhiteDwarfEnergy,
                Param::SkyWhiteDwarfMine,
            ),
            (
                StarKind::Pulsar,
                Param::SkyPulsarWeight,
                Param::SkyPulsarEnergy,
                Param::SkyPulsarMine,
            ),
            (
                StarKind::Nebula,
                Param::SkyNebulaWeight,
                Param::SkyNebulaEnergy,
                Param::SkyNebulaMine,
            ),
        ]
    }

    /// Puts the whole weight of the draw on `only`.
    fn only(settings: &mut Settings, only: StarKind) {
        for (kind, weight, _, _) in numbers() {
            let value = if kind == only { 1000 } else { 0 };
            settings.change(weight, value, GameMs(0), false).unwrap();
        }
    }

    /// The worlds without what their star does to them.
    fn bare(universe: &Universe) -> BTreeMap<Place, Planet> {
        universe
            .planets
            .iter()
            .map(|(place, planet)| {
                let mut planet = planet.clone();
                planet.star_energy_permille = 1000;
                planet.star_mine_permille = 1000;
                (*place, planet)
            })
            .collect()
    }

    /// FNV-1a over the stored systems and bare worlds.
    fn fingerprint(universe: &Universe) -> u64 {
        let text = serde_json::to_string(&(&universe.systems, bare(universe))).unwrap();
        text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        })
    }

    #[test]
    fn star_kinds_have_codes_and_german_names() {
        assert_eq!(StarKind::ALL.len(), 8);
        let labels: Vec<&str> = StarKind::ALL.iter().map(|kind| kind.label()).collect();
        assert_eq!(
            labels,
            vec![
                "Gelbe Sonne",
                "Zwillingsstern",
                "Roter Zwerg",
                "Kalter Riese",
                "Blauer Riese",
                "Weißer Zwerg",
                "Pulsar",
                "Protostern im Nebel"
            ]
        );
        let codes: Vec<&str> = StarKind::ALL.iter().map(|kind| kind.code()).collect();
        assert_eq!(
            codes,
            vec!["gelb", "zwilling", "rot", "kalt", "blau", "weiss", "pulsar", "nebel"]
        );
        for kind in StarKind::ALL {
            assert_eq!(StarKind::from_code(kind.code()), Some(*kind));
        }
        assert_eq!(StarKind::from_code("schwarz"), None);
    }

    #[test]
    fn every_kind_reads_its_numbers() {
        for (kind, weight, energy, mine) in numbers() {
            assert_eq!(kind.weight_param(), weight, "{kind:?}");
            assert_eq!(kind.energy_param(), energy, "{kind:?}");
            assert_eq!(kind.mine_param(), mine, "{kind:?}");
        }
    }

    #[test]
    fn every_star_but_the_yellow_dwarf_has_a_plus_and_a_minus() {
        let settings = Settings::defaults();
        let value = |param| settings.value(param, GameMs(0));
        for kind in StarKind::ALL {
            let (energy, mine) = (value(kind.energy_param()), value(kind.mine_param()));
            if *kind == StarKind::YellowDwarf {
                assert_eq!((energy, mine), (1000, 1000), "the yellow dwarf is neutral");
            } else {
                assert!(
                    (energy > 1000 && mine < 1000) || (energy < 1000 && mine > 1000),
                    "{kind:?}: {energy} ‰ energy, {mine} ‰ mine"
                );
            }
        }
        assert_eq!(value(StarKind::YellowDwarf.weight_param()), 300);
        assert_eq!(value(StarKind::Pulsar.weight_param()), 30);
    }

    #[test]
    fn the_sky_numbers_are_fixed_for_a_round() {
        for param in Param::ALL.iter().filter(|param| param.spec().system == "sky") {
            assert!(!param.spec().live, "{param:?}");
        }
        let settings = Settings::defaults();
        assert_eq!(settings.value(Param::SkyBeltChance, GameMs(0)), 250);
        assert_eq!(settings.value(Param::SkyBeltOpenMs, GameMs(0)), 10 * DAY_MS);
        assert_eq!(settings.value(Param::SkyBeltAdamant, GameMs(0)), 40);
    }

    #[test]
    fn every_system_gets_a_sky() {
        let settings = Settings::defaults();
        let universe = Universe::generate(&settings, GameMs(0));
        assert_eq!(universe.sky.len(), universe.systems.len());
        assert!(universe.systems.keys().all(|here| universe.sky.contains_key(here)));
        assert!(universe.belt_claims.is_empty(), "no belt is claimed at the start");
        assert_eq!(
            universe,
            Universe::generate(&settings, GameMs(0)),
            "the same seed, the same sky"
        );
    }

    #[test]
    fn the_draw_follows_the_weights() {
        let settings = Settings::defaults();
        let universe = Universe::generate(&settings, GameMs(0));
        let mut counts: BTreeMap<StarKind, usize> = BTreeMap::new();
        for sky in universe.sky.values() {
            *counts.entry(sky.kind).or_default() += 1;
        }
        for kind in StarKind::ALL {
            assert!(
                counts.get(kind).copied().unwrap_or(0) > 0,
                "{kind:?} is drawn somewhere"
            );
        }
        let count = |kind| counts.get(&kind).copied().unwrap_or(0);
        assert!(count(StarKind::YellowDwarf) > count(StarKind::TwinStar));
        assert!(count(StarKind::RedDwarf) > count(StarKind::ColdGiant));
        assert!(count(StarKind::TwinStar) > count(StarKind::Pulsar));
        let total = universe.sky.len();
        let yellow = count(StarKind::YellowDwarf) * 1000 / total;
        assert!((250..350).contains(&yellow), "yellow {yellow} ‰ of 300");
        for kind in StarKind::ALL {
            let mut settings = small();
            only(&mut settings, *kind);
            let universe = Universe::generate(&settings, GameMs(0));
            assert_eq!(universe.sky.len(), 20);
            assert!(universe.sky.values().all(|sky| sky.kind == *kind), "{kind:?}");
        }
    }

    #[test]
    fn belts_follow_their_chance() {
        let settings = Settings::defaults();
        let universe = Universe::generate(&settings, GameMs(0));
        let belts = universe.sky.values().filter(|sky| sky.belt).count();
        let share = belts * 1000 / universe.sky.len().max(1);
        assert!((200..300).contains(&share), "{share} ‰ of 250");
        let mut never = small();
        never.change(Param::SkyBeltChance, 0, GameMs(0), false).unwrap();
        let none = Universe::generate(&never, GameMs(0));
        assert_eq!(none.sky.len(), 20);
        assert!(none.sky.values().all(|sky| !sky.belt));
        let mut always = small();
        always.change(Param::SkyBeltChance, 1000, GameMs(0), false).unwrap();
        let all = Universe::generate(&always, GameMs(0));
        assert_eq!(all.sky.len(), 20);
        assert!(all.sky.values().all(|sky| sky.belt));
    }

    #[test]
    fn the_sky_leaves_the_systems_and_worlds_as_they_were() {
        // Fingerprints of `systems` and the worlds drawn before the sky
        // existed (computed on main, 2026-12-17).
        assert_eq!(fingerprint(&Universe::generate(&small(), GameMs(0))), SMALL_PRINT);
        assert_eq!(
            fingerprint(&Universe::generate(&Settings::defaults(), GameMs(0))),
            DEFAULT_PRINT
        );
        let settings = small();
        let drawn = Universe::generate(&settings, GameMs(0));
        let mut plain = small();
        plain.change(Param::SkyBeltChance, 0, GameMs(0), false).unwrap();
        only(&mut plain, StarKind::YellowDwarf);
        let yellow = Universe::generate(&plain, GameMs(0));
        assert_eq!(drawn.systems, yellow.systems);
        assert_eq!(bare(&drawn), bare(&yellow));
        assert!(
            yellow
                .sky
                .values()
                .all(|sky| sky.kind == StarKind::YellowDwarf && !sky.belt)
        );
        assert_eq!(yellow.sky.len(), yellow.systems.len());
    }

    const SMALL_PRINT: u64 = 0xf382_a2f2_c7f1_9b7e;
    const DEFAULT_PRINT: u64 = 0xe696_c61e_9713_942b;

    #[test]
    fn the_stars_do_not_act_unless_the_admin_switches_them_on() {
        let settings = Settings::defaults();
        assert_eq!(settings.value(Param::SkyStarsEffect, GameMs(0)), 0);
        let universe = Universe::generate(&settings, GameMs(0));
        assert!(universe.sky.values().any(|entry| entry.kind != StarKind::YellowDwarf));
        assert!(
            universe
                .planets
                .values()
                .all(|planet| { planet.star_energy_permille == PER_MILLE && planet.star_mine_permille == PER_MILLE })
        );
    }

    #[test]
    fn worlds_carry_the_numbers_of_their_star() {
        let mut settings = Settings::defaults();
        settings.change(Param::SkyStarsEffect, 1, GameMs(0), false).unwrap();
        let universe = Universe::generate(&settings, GameMs(0));
        assert!(!universe.planets.is_empty());
        for (place, planet) in &universe.planets {
            let sky = universe.sky[&place.system_ref()];
            assert_eq!(
                planet.star_energy_permille,
                settings.value(sky.kind.energy_param(), GameMs(0)),
                "{place}"
            );
            assert_eq!(
                planet.star_mine_permille,
                settings.value(sky.kind.mine_param(), GameMs(0)),
                "{place}"
            );
        }
        assert!(
            universe
                .planets
                .values()
                .any(|planet| planet.star_energy_permille != 1000),
            "some world lies under another star than a yellow dwarf"
        );
    }

    #[test]
    fn old_stored_universes_and_worlds_load() {
        let universe: Universe =
            serde_json::from_str(r#"{"galaxies":{},"systems":{},"planets":{},"knowledge":{}}"#).unwrap();
        assert!(universe.sky.is_empty());
        assert!(universe.belt_claims.is_empty());
        let planet: Planet =
            serde_json::from_str(r#"{"name":"Aurelia","kind":"normal","turn_permille":0,"slots":5}"#).unwrap();
        assert_eq!(planet.star_energy_permille, 1000);
        assert_eq!(planet.star_mine_permille, 1000);
        let sky = SystemSky {
            kind: StarKind::BlueGiant,
            belt: true,
        };
        let text = serde_json::to_string(&sky).unwrap();
        assert_eq!(serde_json::from_str::<SystemSky>(&text).unwrap(), sky);
    }

    fn world_under(settings: &Settings, kind: StarKind) -> Planet {
        let mut planet = Planet::unclaimed("Aurelia".to_owned(), PlanetKind::Normal, 0, 5);
        planet.star_energy_permille = settings.value(kind.energy_param(), GameMs(0));
        planet.star_mine_permille = settings.value(kind.mine_param(), GameMs(0));
        planet
    }

    #[test]
    fn the_star_scales_the_cathedral() {
        let rates = Rates::valid_at(&Settings::defaults(), GameMs(0));
        let mut planet = Planet::unclaimed("Aurelia".to_owned(), PlanetKind::Normal, 0, 5);
        planet.facilities.insert(Facility::SunCathedral, 5);
        assert_eq!(planet.energy(&rates).made, 200);
        planet.star_energy_permille = 1400;
        assert_eq!(planet.energy(&rates).made, 280);
        planet.star_energy_permille = 850;
        assert_eq!(planet.energy(&rates).made, 170);
        planet.light_permille = 500;
        assert_eq!(planet.energy(&rates).made, 85, "light and star both count");
    }

    #[test]
    fn the_star_scales_the_extractors() {
        let rates = Rates::valid_at(&Settings::defaults(), GameMs(0));
        let mut planet = Planet::unclaimed("Aurelia".to_owned(), PlanetKind::Normal, 0, 5);
        planet.facilities.insert(Facility::AdamantDrill, 20);
        planet.facilities.insert(Facility::SunCathedral, 20);
        assert_eq!(planet.output(Good::Adamant, &rates), 60);
        planet.star_mine_permille = 1150;
        assert_eq!(planet.output(Good::Adamant, &rates), 69);
        planet.star_mine_permille = 900;
        assert_eq!(planet.output(Good::Adamant, &rates), 54);
        let tick = planet.step(&rates);
        assert_eq!(tick.made.get(&Good::Adamant), Some(&54));
    }

    #[test]
    fn a_blue_giant_shines_and_a_red_dwarf_mines() {
        let settings = Settings::defaults();
        let rates = Rates::valid_at(&settings, GameMs(0));
        let mut blue = world_under(&settings, StarKind::BlueGiant);
        let mut red = world_under(&settings, StarKind::RedDwarf);
        for planet in [&mut blue, &mut red] {
            planet.facilities.insert(Facility::SunCathedral, 10);
            planet.facilities.insert(Facility::PsiQuarry, 5);
        }
        let mut yellow = world_under(&settings, StarKind::YellowDwarf);
        yellow.facilities = blue.facilities.clone();
        assert!(blue.energy(&rates).made > yellow.energy(&rates).made);
        assert!(red.energy(&rates).made < yellow.energy(&rates).made);
        assert!(red.output(Good::Psikristall, &rates) > yellow.output(Good::Psikristall, &rates));
        assert!(blue.output(Good::Psikristall, &rates) < yellow.output(Good::Psikristall, &rates));
        blue.pass(&rates, 1000);
        red.pass(&rates, 1000);
        assert!(red.stock_of(Good::Psikristall) > blue.stock_of(Good::Psikristall));
    }

    #[test]
    fn under_any_star_the_fast_forward_equals_ticking() {
        let mut rng = Rng::new(17);
        let mut rates = Rates::valid_at(&Settings::defaults(), GameMs(0));
        rates.store_base = 2_000;
        rates.goods_store = 400;
        let mut differs = false;
        for case in 0..200 {
            let mut planet = Planet::unclaimed("Aurelia".to_owned(), PlanetKind::Normal, 0, 8);
            for facility in Facility::ALL {
                planet
                    .facilities
                    .insert(*facility, i64::try_from(rng.below(6)).unwrap());
            }
            for good in Good::ALL {
                planet.stock.insert(*good, i64::try_from(rng.below(300)).unwrap());
            }
            planet.workshops = vec![Good::Steel, Good::Lenses];
            planet.star_energy_permille = 500 + i64::try_from(rng.below(1000)).unwrap();
            planet.star_mine_permille = 500 + i64::try_from(rng.below(1000)).unwrap();
            let neutral = {
                let mut plain = planet.clone();
                plain.star_energy_permille = 1000;
                plain.star_mine_permille = 1000;
                plain
            };
            let ticks = i64::try_from(rng.below(900)).unwrap();
            let mut stepped = planet.clone();
            for _ in 0..ticks {
                stepped.step(&rates);
            }
            let mut fast = planet.clone();
            fast.pass(&rates, ticks);
            let mut plain = neutral.clone();
            plain.pass(&rates, ticks);
            assert_eq!(fast.stock, stepped.stock, "case {case}, {ticks} ticks");
            differs |= fast.stock != plain.stock;
        }
        assert!(differs, "the star changes what the worlds mine");
    }

    /// A universe with one system whose belt is open, a world of Lea and a
    /// free world there.
    fn belted() -> (Universe, Settings, SystemRef, Place) {
        let settings = small();
        let mut universe = Universe::generate(&settings, GameMs(0));
        let place = *universe.planets.keys().next().unwrap();
        let here = place.system_ref();
        universe.sky.insert(
            here,
            SystemSky {
                kind: StarKind::YellowDwarf,
                belt: true,
            },
        );
        universe.grant(place, Some(PlayerId(1)));
        (universe, settings, here, place)
    }

    #[test]
    fn a_belt_opens_late() {
        let (mut universe, settings, here, _) = belted();
        let open = GameMs(10 * DAY_MS);
        assert_eq!(
            universe.claim_belt(&settings, GameMs(open.0 - 1), PlayerId(1), here),
            Err(BeltError::TooEarly)
        );
        assert!(universe.belt_claims.is_empty());
        assert_eq!(universe.claim_belt(&settings, open, PlayerId(1), here), Ok(()));
        assert_eq!(universe.belt_claims.get(&here), Some(&PlayerId(1)));
    }

    #[test]
    fn only_a_system_with_a_belt_has_one_to_claim() {
        let (mut universe, settings, here, place) = belted();
        let open = GameMs(30 * DAY_MS);
        let bare_system = *universe.systems.keys().find(|system| **system != here).unwrap();
        universe.sky.insert(
            bare_system,
            SystemSky {
                kind: StarKind::Pulsar,
                belt: false,
            },
        );
        let other = Place {
            galaxy: bare_system.galaxy,
            system: bare_system.system,
            position: 1,
        };
        universe
            .planets
            .insert(other, Planet::unclaimed("Kestrel".to_owned(), PlanetKind::Normal, 0, 3));
        universe.grant(other, Some(PlayerId(1)));
        assert_eq!(
            universe.claim_belt(&settings, open, PlayerId(1), bare_system),
            Err(BeltError::NoBelt)
        );
        let nowhere = SystemRef { galaxy: 9, system: 9 };
        assert_eq!(
            universe.claim_belt(&settings, open, PlayerId(1), nowhere),
            Err(BeltError::NoBelt)
        );
        assert!(universe.belt_claims.is_empty());
        assert_eq!(universe.planets[&place].owner, Some(PlayerId(1)));
    }

    #[test]
    fn a_belt_needs_an_own_world_in_its_system() {
        let (mut universe, settings, here, _) = belted();
        let open = GameMs(30 * DAY_MS);
        assert_eq!(
            universe.claim_belt(&settings, open, PlayerId(2), here),
            Err(BeltError::NoWorldHere)
        );
        assert!(universe.belt_claims.is_empty());
    }

    #[test]
    fn a_belt_has_one_claimant() {
        let (mut universe, settings, here, place) = belted();
        let open = GameMs(30 * DAY_MS);
        let neighbour = Place {
            position: place.position + 1,
            ..place
        };
        universe
            .planets
            .insert(neighbour, Planet::unclaimed("Nox".to_owned(), PlanetKind::Normal, 0, 3));
        universe.grant(neighbour, Some(PlayerId(2)));
        assert_eq!(universe.claim_belt(&settings, open, PlayerId(2), here), Ok(()));
        assert_eq!(
            universe.claim_belt(&settings, open, PlayerId(1), here),
            Err(BeltError::Taken)
        );
        assert_eq!(
            universe.claim_belt(&settings, open, PlayerId(2), here),
            Err(BeltError::Taken),
            "twice is taken too"
        );
        assert_eq!(universe.belt_claims.get(&here), Some(&PlayerId(2)));
    }

    #[test]
    fn a_claim_is_let_go_when_the_holder_keeps_no_world_there() {
        let (mut universe, settings, here, place) = belted();
        let open = GameMs(30 * DAY_MS);
        universe.grant(place, Some(PlayerId(2)));
        assert_eq!(universe.claim_belt(&settings, open, PlayerId(2), here), Ok(()));
        let rates = Rates::valid_at(&settings, open);
        universe.yield_belts(&settings, open, &rates, 1, |_, _| false);
        assert!(universe.belt_claims.is_empty(), "a lost world keeps no belt");
        universe.grant(place, Some(PlayerId(3)));
        assert_eq!(universe.claim_belt(&settings, open, PlayerId(3), here), Ok(()));
    }

    /// A round with Lea, the belt of her capital's system open after ten
    /// seconds, and a second world of hers further out in the same system.
    fn round_with_belt() -> (World, Settings, Place, Place) {
        let mut settings = Settings::defaults();
        settings.change(Param::SkyBeltOpenMs, 10_000, GameMs(0), false).unwrap();
        let mut world = World::default();
        world
            .apply(&settings, GameMs(5), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        let outer = Place {
            position: capital.position + 20,
            ..capital
        };
        world
            .universe
            .planets
            .insert(outer, Planet::unclaimed("Kestrel".to_owned(), PlanetKind::Normal, 0, 3));
        world.universe.grant(outer, Some(PlayerId(1)));
        world.universe.sky.insert(
            capital.system_ref(),
            SystemSky {
                kind: StarKind::YellowDwarf,
                belt: true,
            },
        );
        world.advance(&settings, GameMs(10_000));
        (world, settings, capital, outer)
    }

    #[test]
    fn a_claimed_belt_yields_adamant_to_the_lowest_own_world() {
        let (mut world, settings, capital, outer) = round_with_belt();
        let without = world.as_of(&settings, GameMs(20_000));
        world
            .universe
            .claim_belt(&settings, GameMs(10_000), PlayerId(1), capital.system_ref())
            .unwrap();
        let with = world.as_of(&settings, GameMs(20_000));
        assert_eq!(
            with.universe.planets[&capital].stock_of(Good::Adamant),
            without.universe.planets[&capital].stock_of(Good::Adamant) + 10 * 40,
            "ten ticks of 40 Adamant"
        );
        assert_eq!(with.universe.planets[&outer].stock_of(Good::Adamant), 0);
        let mut stepwise = world.clone();
        for second in 11..=20 {
            stepwise.advance(&settings, GameMs(second * 1000));
        }
        assert_eq!(
            stepwise.universe.planets[&capital].stock_of(Good::Adamant),
            with.universe.planets[&capital].stock_of(Good::Adamant),
            "how often the world is advanced does not matter"
        );
    }

    #[test]
    fn a_belt_never_fills_beyond_the_store() {
        let (mut world, settings, capital, _) = round_with_belt();
        let rates = Rates::valid_at(&settings, GameMs(0));
        let planet = world.universe.planets.get_mut(&capital).unwrap();
        planet.facilities.clear();
        let store = planet.store(Good::Adamant, &rates);
        planet.stock.insert(Good::Adamant, store - 100);
        world
            .universe
            .claim_belt(&settings, GameMs(10_000), PlayerId(1), capital.system_ref())
            .unwrap();
        let after_one = world.as_of(&settings, GameMs(11_000));
        assert_eq!(after_one.universe.planets[&capital].stock_of(Good::Adamant), store - 60);
        let later = world.as_of(&settings, GameMs(60_000));
        assert_eq!(later.universe.planets[&capital].stock_of(Good::Adamant), store);
    }

    // Belts part 2 (red until built): the claim is the command `ClaimBelt`
    // of a realm with a Bergungsschiff in the system, an event in the log.

    use crate::fleets::battle::Focus;
    use crate::fleets::design::Hull;
    use crate::fleets::{Fleet, Flight, Mission, Model, Stance, Task};
    use crate::world::{EventKind, Refusal};

    /// Puts a fleet of `ships` standard `hull`s of `owner` at `place`.
    fn station(world: &mut World, owner: PlayerId, place: Place, hull: Hull, ships: i64) -> u32 {
        world.navy.add_fleet(Fleet {
            owner,
            name: "Bergung".to_owned(),
            home: place,
            place,
            ships: BTreeMap::from([(Model::Standard(hull), ships)]),
            stance: Stance::Hold,
            focus: Focus::Small,
            commander: None,
            task: Task::Idle,
        })
    }

    fn claim(player: PlayerId, system: SystemRef) -> Command {
        Command::ClaimBelt { player, system }
    }

    /// [`round_with_belt`] with Mira on seat 2 and a Bergungsschiff of Lea
    /// at her capital.
    fn round_with_salvage() -> (World, Settings, Place) {
        let (mut world, settings, capital, _) = round_with_belt();
        world
            .apply(
                &settings,
                GameMs(10_000),
                &Command::Join {
                    name: "Mira".to_owned(),
                },
            )
            .unwrap();
        station(&mut world, PlayerId(1), capital, Hull::Salvage, 1);
        (world, settings, capital)
    }

    #[test]
    fn a_salvage_ship_counts_only_where_it_stands() {
        let (mut world, _, capital) = round_with_salvage();
        let here = capital.system_ref();
        assert!(world.navy.salvage_in(PlayerId(1), here));
        assert!(!world.navy.salvage_in(PlayerId(2), here), "not another realm's");
        let elsewhere = *world.universe.systems.keys().find(|system| **system != here).unwrap();
        assert!(!world.navy.salvage_in(PlayerId(1), elsewhere));
        world.navy.fleets.clear();
        station(&mut world, PlayerId(1), capital, Hull::Frigate, 3);
        assert!(!world.navy.salvage_in(PlayerId(1), here), "a frigate does not mine");
        let id = station(&mut world, PlayerId(1), capital, Hull::Salvage, 1);
        world.navy.fleets.get_mut(&id).unwrap().task = Task::Flight(Flight {
            target: capital,
            mission: Mission::Station,
            depart: GameMs(10_000),
            arrive: GameMs(90_000),
            loot: BTreeMap::new(),
        });
        assert!(
            !world.navy.salvage_in(PlayerId(1), here),
            "one in flight is not there yet"
        );
    }

    #[test]
    fn a_salvage_ship_claims_the_belt_by_command() {
        let (mut world, settings, capital) = round_with_salvage();
        let here = capital.system_ref();
        let events = world
            .apply(&settings, GameMs(10_000), &claim(PlayerId(1), here))
            .unwrap();
        let claimed: Vec<&EventKind> = events
            .iter()
            .map(|event| &event.kind)
            .filter(|kind| matches!(kind, EventKind::BeltClaimed { .. }))
            .collect();
        assert_eq!(
            claimed,
            vec![&EventKind::BeltClaimed {
                player: PlayerId(1),
                system: here
            }]
        );
        assert_eq!(world.universe.belt_claims.get(&here), Some(&PlayerId(1)));
        assert_eq!(events.last().unwrap().seq, world.seq, "numbered as every event");
    }

    #[test]
    fn without_a_salvage_ship_there_is_no_claim() {
        let (mut world, settings, capital) = round_with_salvage();
        let here = capital.system_ref();
        world.navy.fleets.clear();
        station(&mut world, PlayerId(1), capital, Hull::Frigate, 2);
        let mira_capital = world.players[&PlayerId(2)].capital.unwrap();
        station(&mut world, PlayerId(1), mira_capital, Hull::Salvage, 1);
        let refused = world.apply(&settings, GameMs(10_000), &claim(PlayerId(1), here));
        assert_eq!(refused, Err(Refusal::NoSalvageShip));
        assert_eq!(Refusal::NoSalvageShip.to_string(), "Kein Bergungsschiff im System");
        assert!(world.universe.belt_claims.is_empty());
        station(&mut world, PlayerId(1), capital, Hull::Salvage, 1);
        assert!(
            world
                .apply(&settings, GameMs(10_000), &claim(PlayerId(1), here))
                .is_ok()
        );
    }

    #[test]
    fn the_command_refuses_as_the_belt_does_in_german() {
        let (mut world, settings, capital) = round_with_salvage();
        let here = capital.system_ref();
        let refusal = |world: &mut World, moment: i64, player: u32, system: SystemRef| {
            world
                .apply(&settings, GameMs(moment), &claim(PlayerId(player), system))
                .unwrap_err()
        };
        let mut early = world.clone();
        early.universe.belt_claims.clear();
        let mut late_settings = settings.clone();
        late_settings
            .change(Param::SkyBeltOpenMs, 30 * DAY_MS, GameMs(0), false)
            .unwrap();
        let too_early = early
            .apply(&late_settings, GameMs(10_000), &claim(PlayerId(1), here))
            .unwrap_err();
        assert_eq!(too_early, Refusal::Belt(BeltError::TooEarly));
        assert_eq!(
            too_early.to_string(),
            "Die Asteroidengürtel sind noch nicht erschlossen"
        );
        let bare_system = *world.universe.systems.keys().find(|system| **system != here).unwrap();
        world.universe.sky.insert(
            bare_system,
            SystemSky {
                kind: StarKind::Pulsar,
                belt: false,
            },
        );
        let bare_place = Place {
            galaxy: bare_system.galaxy,
            system: bare_system.system,
            position: 30,
        };
        world.universe.planets.insert(
            bare_place,
            Planet::unclaimed("Kestrel".to_owned(), PlanetKind::Normal, 0, 3),
        );
        world.universe.grant(bare_place, Some(PlayerId(1)));
        station(&mut world, PlayerId(1), bare_place, Hull::Salvage, 1);
        let no_belt = refusal(&mut world, 10_000, 1, bare_system);
        assert_eq!(no_belt, Refusal::Belt(BeltError::NoBelt));
        assert_eq!(no_belt.to_string(), "In diesem System gibt es keinen Asteroidengürtel");
        station(&mut world, PlayerId(2), capital, Hull::Salvage, 1);
        let no_world = refusal(&mut world, 10_000, 2, here);
        assert_eq!(no_world, Refusal::Belt(BeltError::NoWorldHere));
        assert_eq!(no_world.to_string(), "Du hast keine Welt in diesem System");
        world
            .apply(&settings, GameMs(10_000), &claim(PlayerId(1), here))
            .unwrap();
        let neighbour = Place {
            position: capital.position + 21,
            ..capital
        };
        world
            .universe
            .planets
            .insert(neighbour, Planet::unclaimed("Nox".to_owned(), PlanetKind::Normal, 0, 3));
        world.universe.grant(neighbour, Some(PlayerId(2)));
        let taken = refusal(&mut world, 10_000, 2, here);
        assert_eq!(taken, Refusal::Belt(BeltError::Taken));
        assert_eq!(taken.to_string(), "Der Gürtel ist schon vergeben");
        assert_eq!(world.universe.belt_claims.get(&here), Some(&PlayerId(1)));
    }

    #[test]
    fn the_claim_survives_a_rebuild_from_the_snapshot_and_the_commands() {
        let (world, settings, capital) = round_with_salvage();
        let here = capital.system_ref();
        // The server stores the seeded world as a snapshot and the commands
        // after it, and rebuilds by applying them again (game::rebuild).
        let snapshot = serde_json::to_string(&world).unwrap();
        let command = claim(PlayerId(1), here);
        let stored = serde_json::to_string(&command).unwrap();
        let mut played = world;
        let events = played.apply(&settings, GameMs(12_000), &command).unwrap();
        let mut rebuilt: World = serde_json::from_str(&snapshot).unwrap();
        let again: Command = serde_json::from_str(&stored).unwrap();
        assert_eq!(again, command);
        let replayed = rebuilt.apply(&settings, GameMs(12_000), &again).unwrap();
        assert_eq!(replayed, events);
        assert_eq!(rebuilt.universe.belt_claims.get(&here), Some(&PlayerId(1)));
        assert_eq!(rebuilt, played);
        let kept: World = serde_json::from_str(&serde_json::to_string(&played).unwrap()).unwrap();
        assert_eq!(kept.universe.belt_claims, played.universe.belt_claims);
        let logged = serde_json::to_string(&events).unwrap();
        assert!(logged.contains("BeltClaimed"), "{logged}");
    }

    #[test]
    fn a_belt_claimed_by_command_yields_adamant() {
        let (mut world, settings, capital) = round_with_salvage();
        let without = world.as_of(&settings, GameMs(20_000));
        world
            .apply(&settings, GameMs(10_000), &claim(PlayerId(1), capital.system_ref()))
            .unwrap();
        let with = world.as_of(&settings, GameMs(20_000));
        assert_eq!(
            with.universe.planets[&capital].stock_of(Good::Adamant),
            without.universe.planets[&capital].stock_of(Good::Adamant) + 10 * 40,
            "ten ticks of 40 Adamant"
        );
    }

    /// The sky of the default round, pinned: the seed mixed with its own
    /// salt, the weights and the chance all show in these numbers.
    #[test]
    fn the_default_sky_is_pinned() {
        let settings = Settings::defaults();
        let universe = Universe::generate(&settings, GameMs(0));
        let mut counts = BTreeMap::new();
        for entry in universe.sky.values() {
            *counts.entry(entry.kind.code()).or_insert(0) += 1;
        }
        assert_eq!(
            counts,
            BTreeMap::from([
                ("blau", 64),
                ("gelb", 393),
                ("kalt", 91),
                ("nebel", 42),
                ("pulsar", 36),
                ("rot", 305),
                ("weiss", 115),
                ("zwilling", 154),
            ])
        );
        assert_eq!(universe.sky.values().filter(|entry| entry.belt).count(), 296);
    }

    #[test]
    fn without_any_weight_every_star_is_yellow_and_belts_follow_the_chance() {
        let mut settings = Settings::defaults();
        for kind in StarKind::ALL {
            settings.change(kind.weight_param(), 0, GameMs(0), false).unwrap();
        }
        settings.change(Param::SkyBeltChance, 500, GameMs(0), false).unwrap();
        let universe = Universe::generate(&settings, GameMs(0));
        assert!(universe.sky.values().all(|entry| entry.kind == StarKind::YellowDwarf));
        assert_eq!(universe.sky.values().filter(|entry| entry.belt).count(), 577);
        settings.change(Param::SkyBeltChance, 0, GameMs(0), false).unwrap();
        let none = Universe::generate(&settings, GameMs(0));
        assert!(none.sky.values().all(|entry| !entry.belt), "chance 0 is never");
    }

    #[test]
    fn a_ship_count_of_zero_is_no_salvage_ship() {
        let (mut world, _, capital) = round_with_salvage();
        world.navy.fleets.clear();
        station(&mut world, PlayerId(1), capital, Hull::Salvage, 0);
        assert!(!world.navy.salvage_in(PlayerId(1), capital.system_ref()));
        station(&mut world, PlayerId(1), capital, Hull::Salvage, 1);
        assert!(world.navy.salvage_in(PlayerId(1), capital.system_ref()));
    }

    #[test]
    fn a_lost_world_does_not_hold_the_claim_even_when_another_world_is_kept() {
        let (mut world, settings, capital) = round_with_salvage();
        let elsewhere = *world
            .universe
            .planets
            .iter()
            .find(|(place, planet)| place.system_ref() != capital.system_ref() && planet.owner.is_none())
            .unwrap()
            .0;
        world.universe.grant(elsewhere, Some(PlayerId(1)));
        world.houses.realms.get_mut(&PlayerId(1)).unwrap().seceded.extend(
            world
                .universe
                .worlds_of(PlayerId(1))
                .filter(|(place, _)| place.system_ref() == capital.system_ref())
                .map(|(place, _)| (*place, None))
                .collect::<Vec<_>>(),
        );
        let refused = world.apply(&settings, GameMs(10_000), &claim(PlayerId(1), capital.system_ref()));
        assert_eq!(refused, Err(Refusal::Belt(BeltError::NoWorldHere)));
        assert!(world.universe.belt_claims.is_empty());
    }
}
