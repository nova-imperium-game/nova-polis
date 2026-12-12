//! What the map shows of the universe (okf/architecture/map.md): a flat list
//! of galaxies, systems and worlds with their place in whole map units, as
//! one player sees them.
//!
//! Until the universe of the rules exists, [`sample`] builds a test universe
//! from a seed and the `chart.*` numbers; the map reads only [`Chart`], so the
//! real universe replaces the sample without a change in the browser.

use polis_config::{GameMs, Param, Settings};

use crate::rng::Rng;
use crate::world::PlayerId;

/// What kind of object a chart entry is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub enum Kind {
    /// A galaxy: a region that opens into its systems.
    #[serde(rename = "gal")]
    Galaxy,
    /// A star system.
    #[serde(rename = "sys")]
    System,
    /// A world on an orbit of its system.
    #[serde(rename = "planet")]
    Planet,
}

/// One object of the map.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ChartObject {
    /// The kind.
    pub kind: Kind,
    /// The id in the form of the study: `g`, `g:s`, `g:s:p`.
    pub path: String,
    /// The id of the object it lies in, none for a galaxy.
    pub parent: Option<String>,
    /// The place (map units); a world gives the place of its star and lies
    /// `orbit` away from it, turned `angle_step` of `angle_steps` of a turn.
    pub pos_x: i64,
    /// See `pos_x`.
    pub pos_y: i64,
    /// The radius of the body: star, world; the whole region for a galaxy.
    pub radius: i64,
    /// The radius of everything that belongs to it (its outermost orbit).
    pub extent: i64,
    /// The distance of a world from its star; zero for others.
    pub orbit: i64,
    /// The position of a world on its orbit.
    pub angle_step: i64,
    /// The German name.
    pub name: String,
    /// Whether it belongs to the player who looks.
    pub owned: bool,
}

/// The map of one player.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Chart {
    /// Every object, parents before their children.
    pub objects: Vec<ChartObject>,
    /// The id of the player's home world.
    pub home: Option<String>,
    /// The positions of a world per turn of its orbit.
    pub angle_steps: i64,
}

/// A number below `bound` minus another: a spread around zero that is
/// densest in the middle, as stars are in a galaxy.
fn spread(random: &mut Rng, bound: i64) -> i64 {
    let limit = u64::try_from(bound.max(0)).unwrap_or(0);
    let first = i64::try_from(random.below(limit)).unwrap_or(0);
    let second = i64::try_from(random.below(limit)).unwrap_or(0);
    first - second
}

fn square(value: i64) -> i64 {
    value.saturating_mul(value)
}

fn count(settings: &Settings, param: Param, moment: GameMs) -> u32 {
    u32::try_from(settings.value(param, moment).max(0)).unwrap_or(0)
}

/// Places the systems of one galaxy around its centre, each at least
/// `chart.system_gap` from the others where the tries allow it.
fn place_systems(random: &mut Rng, settings: &Settings, moment: GameMs, centre: (i64, i64)) -> Vec<(i64, i64)> {
    let radius = settings.value(Param::ChartGalaxyRadius, moment);
    let spacing = square(settings.value(Param::ChartSystemGap, moment));
    let tries = count(settings, Param::ChartPlacementTries, moment);
    let mut placed: Vec<(i64, i64)> = Vec::new();
    for _ in 0..count(settings, Param::ChartSystems, moment) {
        let mut spot = centre;
        for _ in 0..tries {
            let candidate = (spread(random, radius), spread(random, radius));
            spot = (centre.0 + candidate.0, centre.1 + candidate.1);
            let inside = square(candidate.0) + square(candidate.1) <= square(radius);
            let free = placed
                .iter()
                .all(|other| square(other.0 - spot.0) + square(other.1 - spot.1) >= spacing);
            if inside && free {
                break;
            }
        }
        placed.push(spot);
    }
    placed
}

/// The test universe of a round: `chart.galaxies` galaxies in a row, each
/// with `chart.systems` systems and `chart.planets_min` to `chart.planets_max`
/// worlds per system. The home world of seat `n` is the first world of system
/// `1:n` (the systems repeat when there are more seats than systems).
#[must_use]
pub fn sample(settings: &Settings, moment: GameMs, seed: u64, seats: &[PlayerId], viewer: Option<PlayerId>) -> Chart {
    let mut random = Rng::new(seed);
    let value = |param| settings.value(param, moment);
    let systems = count(settings, Param::ChartSystems, moment).max(1);
    let homes: Vec<String> = seats
        .iter()
        .map(|seat| format!("1:{}:1", (seat.0.max(1) - 1) % systems + 1))
        .collect();
    let mine = viewer
        .and_then(|viewer| seats.iter().position(|seat| *seat == viewer))
        .and_then(|index| homes.get(index))
        .cloned();
    let lowest = value(Param::ChartPlanetsMin).max(0);
    let highest = value(Param::ChartPlanetsMax).max(lowest);
    let planet_radius = value(Param::ChartPlanetRadius);
    let mut objects = Vec::new();
    for galaxy in 1..=count(settings, Param::ChartGalaxies, moment) {
        let centre = (
            i64::from(galaxy - 1).saturating_mul(value(Param::ChartGalaxyGap)),
            spread(&mut random, value(Param::ChartGalaxyDrift)),
        );
        let radius = value(Param::ChartGalaxyRadius);
        objects.push(ChartObject {
            kind: Kind::Galaxy,
            path: galaxy.to_string(),
            parent: None,
            pos_x: centre.0,
            pos_y: centre.1,
            radius,
            extent: radius,
            orbit: 0,
            angle_step: 0,
            name: format!("Galaxie {galaxy}"),
            owned: false,
        });
        for (index, spot) in place_systems(&mut random, settings, moment, centre)
            .into_iter()
            .enumerate()
        {
            let system = format!("{galaxy}:{}", index + 1);
            let spare = u64::try_from(highest - lowest + 1).unwrap_or(1);
            let planets = lowest + i64::try_from(random.below(spare)).unwrap_or(0);
            let outermost = value(Param::ChartOrbitFirst) + (planets - 1).max(0) * value(Param::ChartOrbitStep);
            let star = value(Param::ChartStarRadius);
            objects.push(ChartObject {
                kind: Kind::System,
                path: system.clone(),
                parent: Some(galaxy.to_string()),
                pos_x: spot.0,
                pos_y: spot.1,
                radius: star,
                extent: if planets > 0 { outermost + planet_radius } else { star },
                orbit: 0,
                angle_step: 0,
                name: format!("System {system}"),
                owned: false,
            });
            for planet in 1..=planets {
                let path = format!("{system}:{planet}");
                let angle_steps = u64::try_from(value(Param::ChartAngleSteps)).unwrap_or(1);
                let owned = mine.as_deref() == Some(path.as_str());
                objects.push(ChartObject {
                    kind: Kind::Planet,
                    parent: Some(system.clone()),
                    pos_x: spot.0,
                    pos_y: spot.1,
                    radius: planet_radius,
                    extent: planet_radius,
                    orbit: value(Param::ChartOrbitFirst) + (planet - 1) * value(Param::ChartOrbitStep),
                    angle_step: i64::try_from(random.below(angle_steps)).unwrap_or(0),
                    name: if homes.contains(&path) {
                        format!("Heimatwelt {path}")
                    } else {
                        format!("Welt {path}")
                    },
                    owned,
                    path,
                });
            }
        }
    }
    let home = objects
        .iter()
        .find(|object| object.owned)
        .map(|object| object.path.clone());
    Chart {
        objects,
        home,
        angle_steps: value(Param::ChartAngleSteps),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PINNED: [(&str, i64, i64, usize); 3] = [
        ("1:1", -51_906, -122_690, 5),
        ("1:2", 9_017, -123_847, 4),
        ("1:3", -85_439, 33_025, 3),
    ];

    fn squared(value: i64) -> i64 {
        value * value
    }

    fn chart(seed: u64) -> Chart {
        sample(
            &Settings::defaults(),
            GameMs(0),
            seed,
            &[PlayerId(1), PlayerId(2)],
            Some(PlayerId(2)),
        )
    }

    fn of(chart: &Chart, kind: Kind) -> Vec<&ChartObject> {
        chart.objects.iter().filter(|object| object.kind == kind).collect()
    }

    #[test]
    fn the_same_seed_gives_the_same_universe() {
        assert_eq!(chart(7), chart(7));
        assert_ne!(chart(7), chart(8));
    }

    #[test]
    fn the_numbers_give_the_counts() {
        let map = chart(3);
        assert_eq!(of(&map, Kind::Galaxy).len(), 3);
        assert_eq!(of(&map, Kind::System).len(), 3 * 40);
        for system in of(&map, Kind::System) {
            let planets = map
                .objects
                .iter()
                .filter(|object| object.parent.as_deref() == Some(&system.path))
                .count();
            assert!((2..=9).contains(&planets), "{} hat {planets} Welten", system.path);
        }
        assert_eq!(map.angle_steps, 360);
    }

    #[test]
    fn ids_follow_the_study_and_parents_come_first() {
        let map = chart(5);
        assert_eq!(map.objects[0].path, "1");
        assert_eq!(map.objects[1].path, "1:1");
        assert_eq!(map.objects[1].parent.as_deref(), Some("1"));
        assert_eq!(map.objects[2].path, "1:1:1");
        assert_eq!(map.objects[2].parent.as_deref(), Some("1:1"));
        for (index, object) in map.objects.iter().enumerate() {
            if let Some(parent) = &object.parent {
                assert!(map.objects[..index].iter().any(|other| &other.path == parent));
            }
        }
        assert_eq!(map.objects[0].name, "Galaxie 1");
        assert_eq!(map.objects[1].name, "System 1:1");
    }

    #[test]
    fn systems_lie_in_their_galaxy_and_keep_their_distance() {
        let map = chart(11);
        let settings = Settings::defaults();
        let radius = settings.value(Param::ChartGalaxyRadius, GameMs(0));
        let gap = settings.value(Param::ChartSystemGap, GameMs(0));
        let galaxies = of(&map, Kind::Galaxy);
        let systems = of(&map, Kind::System);
        for system in &systems {
            let galaxy = galaxies
                .iter()
                .find(|galaxy| Some(&galaxy.path) == system.parent.as_ref())
                .unwrap();
            assert!(squared(system.pos_x - galaxy.pos_x) + squared(system.pos_y - galaxy.pos_y) <= squared(radius));
        }
        let close = systems
            .iter()
            .enumerate()
            .flat_map(|(index, one)| systems[index + 1..].iter().map(move |other| (one, other)))
            .filter(|(one, other)| squared(one.pos_x - other.pos_x) + squared(one.pos_y - other.pos_y) < squared(gap))
            .count();
        assert_eq!(close, 0, "Systeme zu dicht");
    }

    #[test]
    fn the_test_universe_is_pinned() {
        // the places of one seed, so a change of the placement shows
        let map = chart(42);
        let places: Vec<(&str, i64, i64, usize)> = map
            .objects
            .iter()
            .filter(|object| object.kind == Kind::System)
            .take(3)
            .map(|object| {
                let planets = map
                    .objects
                    .iter()
                    .filter(|other| other.parent.as_ref() == Some(&object.path))
                    .count();
                (object.path.as_str(), object.pos_x, object.pos_y, planets)
            })
            .collect();
        assert_eq!(places, PINNED);
        let counts: Vec<usize> = of(&map, Kind::System)
            .iter()
            .map(|system| {
                map.objects
                    .iter()
                    .filter(|other| other.parent.as_ref() == Some(&system.path))
                    .count()
            })
            .collect();
        assert_eq!(counts.iter().min(), Some(&2));
        assert_eq!(counts.iter().max(), Some(&9));
    }

    #[test]
    fn galaxies_stand_in_a_row() {
        let map = chart(2);
        let galaxies = of(&map, Kind::Galaxy);
        assert_eq!(galaxies[0].pos_x, 0);
        assert_eq!(galaxies[1].pos_x, 400_000);
        assert_eq!(galaxies[2].pos_x, 800_000);
        assert!(galaxies.iter().all(|galaxy| galaxy.pos_y.abs() < 120_000));
        assert!(
            galaxies
                .iter()
                .all(|galaxy| galaxy.radius == 120_000 && galaxy.extent == 120_000)
        );
    }

    #[test]
    fn worlds_go_round_their_star_on_growing_orbits() {
        let map = chart(4);
        let system = of(&map, Kind::System)[0];
        let planets: Vec<_> = map
            .objects
            .iter()
            .filter(|object| object.parent.as_deref() == Some(&system.path))
            .collect();
        for (index, planet) in planets.iter().enumerate() {
            assert_eq!((planet.pos_x, planet.pos_y), (system.pos_x, system.pos_y));
            assert_eq!(planet.orbit, 1500 + 550 * i64::try_from(index).unwrap());
            assert!((0..360).contains(&planet.angle_step));
            assert_eq!(planet.radius, 160);
            assert_eq!(planet.extent, 160);
        }
        assert_eq!(system.extent, planets.last().unwrap().orbit + 160);
        assert_eq!(system.radius, 600);
        assert!(map.objects.iter().any(|object| object.angle_step > 0));
    }

    #[test]
    fn the_viewer_sees_the_own_home() {
        let map = chart(9);
        assert_eq!(map.home.as_deref(), Some("1:2:1"));
        let owned: Vec<_> = map.objects.iter().filter(|object| object.owned).collect();
        assert_eq!(owned.len(), 1);
        assert_eq!(owned[0].path, "1:2:1");
        assert_eq!(owned[0].name, "Heimatwelt 1:2:1");
        let other = map.objects.iter().find(|object| object.path == "1:1:1").unwrap();
        assert_eq!(other.name, "Heimatwelt 1:1:1");
        assert!(!other.owned);
        assert_eq!(
            map.objects.iter().find(|object| object.path == "1:3:1").unwrap().name,
            "Welt 1:3:1"
        );
    }

    #[test]
    fn a_guest_has_no_home_and_seats_wrap_round() {
        let settings = Settings::defaults();
        let guest = sample(&settings, GameMs(0), 1, &[PlayerId(1)], None);
        assert_eq!(guest.home, None);
        assert!(guest.objects.iter().all(|object| !object.owned));
        let many = sample(&settings, GameMs(0), 1, &[PlayerId(41)], Some(PlayerId(41)));
        assert_eq!(many.home.as_deref(), Some("1:1:1"));
    }

    #[test]
    fn a_system_without_worlds_ends_at_its_star() {
        let mut settings = Settings::defaults();
        settings.change(Param::ChartPlanetsMax, 0, GameMs(0), false).unwrap();
        settings.change(Param::ChartPlanetsMin, 0, GameMs(0), false).unwrap();
        let map = sample(&settings, GameMs(0), 1, &[PlayerId(1)], Some(PlayerId(1)));
        assert_eq!(of(&map, Kind::Planet).len(), 0);
        assert!(of(&map, Kind::System).iter().all(|system| system.extent == 600));
        assert_eq!(map.home, None);
    }

    #[test]
    fn spread_stays_within_the_bound() {
        let mut random = Rng::new(1);
        let values: Vec<i64> = (0..500).map(|_| spread(&mut random, 10)).collect();
        assert!(values.iter().all(|value| value.abs() < 10));
        assert!(values.iter().any(|value| *value < 0) && values.iter().any(|value| *value > 0));
        assert_eq!(spread(&mut random, 0), 0);
    }
}
