//! What the map shows of the universe (okf/architecture/map.md): a flat list
//! of galaxies, systems and worlds with their place in whole map units, as
//! one player sees them. Every system is on the map; a system the player
//! does not know lies in the fog and shows none of its worlds. The systems of
//! the game add their own targets (a battle, the border of the known, a
//! pirate area) with one line in [`MARKS`].

use polis_config::{GameMs, Param, Settings};

use crate::stages;
use crate::universe::{PER_MILLE, Place, SystemRef};
use crate::world::{PlayerId, World};

/// What kind of object a chart entry is.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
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
    /// A target a system of the game adds, by its kind (`battle`, `astro`,
    /// `piraten`, …); it shows where its parent is open.
    #[serde(untagged)]
    Mark(String),
}

/// One object of the map.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ChartObject {
    /// The kind.
    pub kind: Kind,
    /// The id in the form of the study: `g`, `g:s`, `g:s:p`; a mark names
    /// its own.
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
    /// Whether the player knows it; a system in the fog is not known.
    pub known: bool,
}

/// The map of one player.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Chart {
    /// Every object, parents before their children.
    pub objects: Vec<ChartObject>,
    /// The id of the player's capital.
    pub home: Option<String>,
    /// The positions of a world per turn of its orbit.
    pub angle_steps: i64,
}

/// The targets one system of the game adds to the map of a viewer.
pub type MarkFn = fn(&World, &Settings, GameMs, Option<PlayerId>) -> Vec<ChartObject>;

/// Every system that adds targets to the map: one line each.
pub const MARKS: &[MarkFn] = &[
    crate::trade::marks::marks,
    crate::fleets::marks::marks,
    crate::outside::marks,
    crate::monuments::marks,
    crate::monuments::belt_marks,
    crate::void::marks,
    crate::gates::marks::gate_marks,
    crate::gates::marks::ordal_mark,
    crate::gates::marks::stream_marks,
    crate::intel::border::marks,
    crate::ground::marks::fronts,
];

/// The orbit of the world at `position` around its star (map units).
#[must_use]
pub fn orbit_of(settings: &Settings, moment: GameMs, position: u32) -> i64 {
    settings.value(Param::ChartOrbitFirst, moment)
        + i64::from(position.max(1) - 1) * settings.value(Param::ChartOrbitStep, moment)
}

/// The map of the universe of `world` as `viewer` sees it; without a viewer
/// every system lies in the fog.
#[must_use]
pub fn chart(world: &World, settings: &Settings, moment: GameMs, viewer: Option<PlayerId>) -> Chart {
    chart_with(MARKS, world, settings, moment, viewer)
}

/// The name of a world of the own system the player does not know yet: it is
/// drawn greyed, without real information (the first hours).
pub const UNKNOWN_WORLD: &str = "Unbekannte Welt";

/// The name of such a world whose existence is still a question, like Pluto.
pub const QUESTION_WORLD: &str = "?";

/// The map of `viewer` at `stage` (okf/features/v3-first-hours.md; part 2 of
/// „Einstieg und Tutorial“):
///
/// * below Koordinaten only the own system, its galaxy as the frame and what
///   lies in the system (its worlds, its marks); nothing else is sent, so the
///   page holds nothing a reader of its props could find;
/// * below the first flight the other worlds of the own system are greyed:
///   not known, not owned, without their name; the outermost
///   `chart.question_worlds` of them carry [`QUESTION_WORLD`], the others
///   [`UNKNOWN_WORLD`];
/// * from Koordinaten on the other systems lie in the fog as in [`chart`];
///   from the first flight on the map is the one of [`chart`].
#[must_use]
pub fn chart_at(world: &World, settings: &Settings, moment: GameMs, viewer: Option<PlayerId>, stage: usize) -> Chart {
    chart_at_with(MARKS, world, settings, moment, viewer, stage)
}

fn chart_at_with(
    marks: &[MarkFn],
    world: &World,
    settings: &Settings,
    moment: GameMs,
    viewer: Option<PlayerId>,
    stage: usize,
) -> Chart {
    let mut drawn = chart_with(marks, world, settings, moment, viewer);
    let home_system = viewer
        .and_then(|player| world.players.get(&player))
        .and_then(|player| player.capital)
        .map(Place::system_ref);
    let Some(own_system) = home_system else {
        return drawn;
    };
    if stage >= stages::FLIGHT {
        return drawn;
    }
    let system = own_system.to_string();
    let galaxy = own_system.galaxy.to_string();
    if stage < stages::COORDINATES {
        drawn.objects.retain(|object| {
            object.path == galaxy || object.path == system || object.parent.as_deref() == Some(system.as_str())
        });
    }
    let unknown_worlds = |objects: &[ChartObject]| -> Vec<usize> {
        objects
            .iter()
            .enumerate()
            .filter(|(_index, object)| {
                object.kind == Kind::Planet && object.parent.as_deref() == Some(system.as_str()) && !object.owned
            })
            .map(|(index, _object)| index)
            .collect()
    };
    // What happens on a world the player does not know yet (a battle, a
    // campaign) is not drawn either: its mark would name the world.
    let hidden: Vec<String> = unknown_worlds(&drawn.objects)
        .into_iter()
        .map(|index| drawn.objects[index].path.clone())
        .collect();
    // A front's mark carries the world in its own path (`<g:s:p>:front`).
    let on_hidden = |path: &str| {
        hidden.iter().any(|world| world == path)
            || crate::ground::marks::place_of(path).is_some_and(|place| hidden.contains(&place.to_string()))
    };
    drawn
        .objects
        .retain(|object| !matches!(object.kind, Kind::Mark(_)) || !on_hidden(&object.path));
    // The outermost worlds ask a question, like Pluto; the others are unknown.
    let mut grey = unknown_worlds(&drawn.objects);
    grey.sort_by_key(|index| std::cmp::Reverse(drawn.objects[*index].orbit));
    let questions = usize::try_from(settings.value(Param::ChartQuestionWorlds, moment)).unwrap_or(0);
    for (rank, index) in grey.into_iter().enumerate() {
        let object = &mut drawn.objects[index];
        object.known = false;
        if rank < questions {
            QUESTION_WORLD
        } else {
            UNKNOWN_WORLD
        }
        .clone_into(&mut object.name);
    }
    drawn
}

fn chart_with(marks: &[MarkFn], world: &World, settings: &Settings, moment: GameMs, viewer: Option<PlayerId>) -> Chart {
    let universe = &world.universe;
    let star = settings.value(Param::ChartStarRadius, moment);
    let body = settings.value(Param::ChartPlanetRadius, moment);
    let is_known = |system: SystemRef| viewer.is_some_and(|player| universe.knows(player, system));
    let mut objects = Vec::new();
    for (number, galaxy) in &universe.galaxies {
        let diagonal =
            (galaxy.width.saturating_mul(galaxy.width) + galaxy.height.saturating_mul(galaxy.height)).isqrt();
        let extent = i64::midpoint(0, diagonal);
        objects.push(ChartObject {
            kind: Kind::Galaxy,
            path: number.to_string(),
            parent: None,
            pos_x: i64::midpoint(galaxy.east, galaxy.east + galaxy.width),
            pos_y: i64::midpoint(galaxy.south, galaxy.south + galaxy.height),
            radius: extent,
            extent,
            orbit: 0,
            angle_step: 0,
            name: galaxy.name.clone(),
            owned: false,
            known: true,
        });
        for (here, system) in universe.systems.iter().filter(|(here, _)| here.galaxy == *number) {
            let known = is_known(*here);
            // The worlds of the system are one range of the map (galaxy,
            // system, orbit): a walk over every world for every system cost
            // half of the game page at 2,000 players.
            let worlds: Vec<_> = if known {
                let first = Place {
                    galaxy: here.galaxy,
                    system: here.system,
                    position: 0,
                };
                let last = Place {
                    position: u32::MAX,
                    ..first
                };
                universe.planets.range(first..=last).collect()
            } else {
                Vec::new()
            };
            let outermost = worlds
                .iter()
                .map(|(place, _)| orbit_of(settings, moment, place.position) + body)
                .max()
                .unwrap_or(star);
            objects.push(ChartObject {
                kind: Kind::System,
                path: here.to_string(),
                parent: Some(number.to_string()),
                pos_x: system.east,
                pos_y: system.south,
                radius: star,
                extent: outermost.max(star),
                orbit: 0,
                angle_step: 0,
                name: format!("System {here}"),
                owned: false,
                known,
            });
            for (place, planet) in worlds {
                objects.push(ChartObject {
                    kind: Kind::Planet,
                    path: place.to_string(),
                    parent: Some(here.to_string()),
                    pos_x: system.east,
                    pos_y: system.south,
                    radius: body,
                    extent: body,
                    orbit: orbit_of(settings, moment, place.position),
                    angle_step: planet.turn_permille,
                    name: planet.name.clone(),
                    owned: viewer.is_some() && planet.owner == viewer,
                    known: true,
                });
            }
        }
    }
    for mark in marks {
        objects.extend(mark(world, settings, moment, viewer));
    }
    let home = viewer
        .and_then(|player| world.players.get(&player))
        .and_then(|player| player.capital)
        .map(|capital| capital.to_string());
    Chart {
        objects,
        home,
        angle_steps: PER_MILLE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Command;

    fn world() -> (World, Settings) {
        let settings = Settings::defaults();
        let mut world = World::default();
        for name in ["Lea", "Tom"] {
            world
                .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        (world, settings)
    }

    fn of<'chart>(chart: &'chart Chart, kind: &Kind) -> Vec<&'chart ChartObject> {
        chart.objects.iter().filter(|object| &object.kind == kind).collect()
    }

    #[test]
    fn every_galaxy_and_system_is_on_the_map() {
        let (world, settings) = world();
        let map = chart(&world, &settings, GameMs(0), Some(PlayerId(1)));
        assert_eq!(of(&map, &Kind::Galaxy).len(), world.universe.galaxies.len());
        assert_eq!(of(&map, &Kind::System).len(), world.universe.systems.len());
        assert_eq!(map.angle_steps, PER_MILLE);
        assert_eq!(map.objects[0].path, "1");
        assert_eq!(map.objects[0].name, "Galaxie 1");
        assert_eq!(map.objects[1].path, "1:1");
        assert_eq!(map.objects[1].parent.as_deref(), Some("1"));
        for (index, object) in map.objects.iter().enumerate() {
            if let Some(parent) = &object.parent {
                assert!(
                    map.objects[..index].iter().any(|other| &other.path == parent),
                    "{parent}"
                );
            }
        }
    }

    #[test]
    fn a_galaxy_is_the_circle_round_its_rectangle() {
        let (world, settings) = world();
        let map = chart(&world, &settings, GameMs(0), None);
        let galaxy = &world.universe.galaxies[&2];
        let drawn = of(&map, &Kind::Galaxy)[1];
        assert_eq!(drawn.pos_x, galaxy.east + galaxy.width / 2);
        assert_eq!(drawn.pos_y, galaxy.south + galaxy.height / 2);
        let squared = galaxy.width * galaxy.width + galaxy.height * galaxy.height;
        assert!((drawn.extent * 2 - squared.isqrt()).abs() <= 1);
        assert!(drawn.extent > galaxy.width / 2);
        assert_eq!(drawn.radius, drawn.extent);
        assert_eq!(drawn.name, galaxy.name);
    }

    #[test]
    fn the_fog_hides_the_worlds_of_unknown_systems() {
        let (world, settings) = world();
        let map = chart(&world, &settings, GameMs(0), Some(PlayerId(1)));
        let known: Vec<_> = of(&map, &Kind::System)
            .into_iter()
            .filter(|system| system.known)
            .collect();
        assert_ne!(known.len(), 0);
        assert!(known.len() < world.universe.systems.len());
        assert_ne!(of(&map, &Kind::Planet).len(), 0);
        for planet in of(&map, &Kind::Planet) {
            let parent = map
                .objects
                .iter()
                .find(|object| Some(&object.path) == planet.parent.as_ref())
                .unwrap();
            assert!(parent.known, "{} im Nebel", planet.path);
        }
        let guest = chart(&world, &settings, GameMs(0), None);
        assert!(of(&guest, &Kind::System).iter().all(|system| !system.known));
        assert_eq!(of(&guest, &Kind::Planet).len(), 0);
        assert_eq!(guest.home, None);
    }

    #[test]
    fn the_viewer_sees_the_own_capital() {
        let (world, settings) = world();
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        let map = chart(&world, &settings, GameMs(0), Some(PlayerId(1)));
        assert_eq!(map.home, Some(capital.to_string()));
        let own: Vec<_> = map.objects.iter().filter(|object| object.owned).collect();
        assert_eq!(own.len(), 1);
        assert_eq!(own[0].path, capital.to_string());
        assert_eq!(own[0].name, world.universe.planets[&capital].name);
        let other = chart(&world, &settings, GameMs(0), Some(PlayerId(2)));
        assert_ne!(other.home, map.home);
        assert_eq!(chart(&world, &settings, GameMs(0), Some(PlayerId(9))).home, None);
    }

    #[test]
    fn worlds_go_round_their_star_on_their_orbit() {
        let (world, settings) = world();
        let map = chart(&world, &settings, GameMs(0), Some(PlayerId(1)));
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        let star = &world.universe.systems[&capital.system_ref()];
        let drawn = map
            .objects
            .iter()
            .find(|object| object.path == capital.to_string())
            .unwrap();
        assert_eq!((drawn.pos_x, drawn.pos_y), (star.east, star.south));
        assert_eq!(drawn.orbit, 24 + 8 * i64::from(capital.position - 1));
        assert_eq!(drawn.angle_step, world.universe.planets[&capital].turn_permille);
        assert_eq!((drawn.radius, drawn.extent), (4, 4));
        let system = map
            .objects
            .iter()
            .find(|object| object.path == capital.system_ref().to_string())
            .unwrap();
        let outermost = map
            .objects
            .iter()
            .filter(|object| object.parent.as_ref() == Some(&system.path))
            .map(|object| object.orbit + 4)
            .max()
            .unwrap();
        assert_eq!(system.extent, outermost);
        assert_eq!(system.radius, 12);
        assert_eq!(system.name, format!("System {}", capital.system_ref()));
        let foggy = map
            .objects
            .iter()
            .find(|object| object.kind == Kind::System && !object.known)
            .unwrap();
        assert_eq!(foggy.extent, 12);
        assert_eq!(orbit_of(&settings, GameMs(0), 0), 24);
        assert_eq!(orbit_of(&settings, GameMs(0), 3), 40);
    }

    fn battle(_world: &World, _settings: &Settings, _moment: GameMs, viewer: Option<PlayerId>) -> Vec<ChartObject> {
        vec![ChartObject {
            kind: Kind::Mark("battle".to_owned()),
            path: format!("1:1:{}", viewer.map_or(0, |player| player.0)),
            parent: Some("1:1".to_owned()),
            pos_x: 1,
            pos_y: 2,
            radius: 3,
            extent: 3,
            orbit: 0,
            angle_step: 0,
            name: "Schlacht".to_owned(),
            owned: false,
            known: true,
        }]
    }

    #[test]
    fn the_systems_add_their_marks() {
        let (world, settings) = world();
        let map = chart_with(&[battle], &world, &settings, GameMs(0), Some(PlayerId(1)));
        let marks = of(&map, &Kind::Mark("battle".to_owned()));
        assert_eq!(marks.len(), 1);
        assert_eq!(marks[0].path, "1:1:1");
        assert_eq!(map.objects.last().unwrap().name, "Schlacht");
        assert_eq!(
            serde_json::to_value(&marks[0].kind).unwrap(),
            serde_json::json!("battle")
        );
        assert_eq!(serde_json::to_value(Kind::System).unwrap(), serde_json::json!("sys"));
        assert_eq!(serde_json::from_str::<Kind>("\"gal\"").unwrap(), Kind::Galaxy);
        assert_eq!(
            serde_json::from_str::<Kind>("\"astro\"").unwrap(),
            Kind::Mark("astro".to_owned())
        );
        let registered: usize = MARKS
            .iter()
            .map(|mark| mark(&world, &settings, GameMs(0), Some(PlayerId(1))).len())
            .sum();
        assert_eq!(
            chart(&world, &settings, GameMs(0), Some(PlayerId(1))).objects.len(),
            map.objects.len() - 1 + registered
        );
    }

    // Part 2 of „Einstieg und Tutorial“: the map of the first hours
    // (okf/features/v3-first-hours.md, E/v3-first-hours/8), written red.

    use crate::stages::{COORDINATES, FLIGHT, LANDING, LAST};
    use crate::universe::Planet;
    use crate::universe::goods::PlanetKind;

    const LEA: PlayerId = PlayerId(1);
    /// The number of the question marks; the admin may change it.
    const QUESTIONS: &str = "chart.question_worlds";

    /// Lea's realm with two more worlds beyond the outermost orbit of her
    /// system, so the own system has unknown worlds; returns the capital and
    /// the outermost world.
    fn own_system() -> (World, Settings, crate::universe::Place, crate::universe::Place) {
        let (mut world, settings) = world();
        let capital = world.players[&LEA].capital.unwrap();
        let outermost = world
            .universe
            .planets
            .keys()
            .filter(|place| place.system_ref() == capital.system_ref())
            .map(|place| place.position)
            .max()
            .unwrap();
        let mut last = capital;
        for step in 1..=2 {
            last = crate::universe::Place {
                position: outermost + step,
                ..capital
            };
            world
                .universe
                .planets
                .insert(last, Planet::unclaimed(format!("Welt {last}"), PlanetKind::Gas, 0, 2));
        }
        (world, settings, capital, last)
    }

    fn others_in_system(map: &Chart, capital: crate::universe::Place) -> Vec<&ChartObject> {
        let system = capital.system_ref().to_string();
        of(map, &Kind::Planet)
            .into_iter()
            .filter(|planet| planet.parent.as_deref() == Some(system.as_str()) && planet.path != capital.to_string())
            .collect()
    }

    /// A mark that sits on another world of the system of Lea, as a battle does.
    fn mark_on_a_neighbour(world: &World, _: &Settings, _: GameMs, viewer: Option<PlayerId>) -> Vec<ChartObject> {
        let capital = viewer
            .and_then(|player| world.players.get(&player))
            .and_then(|player| player.capital);
        let Some(capital) = capital else {
            return Vec::new();
        };
        world
            .universe
            .planets
            .iter()
            .filter(|(place, planet)| {
                place.system_ref() == capital.system_ref() && **place != capital && planet.owner.is_none()
            })
            .map(|(place, planet)| ChartObject {
                kind: Kind::Mark("battle".to_owned()),
                path: place.to_string(),
                parent: Some(capital.system_ref().to_string()),
                pos_x: 0,
                pos_y: 0,
                radius: 0,
                extent: 0,
                orbit: 0,
                angle_step: 0,
                name: format!("Schlacht um {}", planet.name),
                owned: false,
                known: true,
            })
            .collect()
    }

    /// The mark of a front on another world of the system of Lea.
    fn front_on_a_neighbour(
        world: &World,
        settings: &Settings,
        moment: GameMs,
        viewer: Option<PlayerId>,
    ) -> Vec<ChartObject> {
        mark_on_a_neighbour(world, settings, moment, viewer)
            .into_iter()
            .map(|mark| {
                let place: crate::universe::Place = mark.path.parse().unwrap();
                ChartObject {
                    kind: Kind::Mark(crate::ground::marks::FRONT.to_owned()),
                    path: crate::ground::marks::path_of(place),
                    ..mark
                }
            })
            .collect()
    }

    #[test]
    fn a_front_on_a_world_not_known_yet_is_not_drawn() {
        let (world, settings, _, _) = own_system();
        let marked = |stage| {
            chart_at_with(&[front_on_a_neighbour], &world, &settings, GameMs(0), Some(LEA), stage)
                .objects
                .iter()
                .filter(|object| object.kind == Kind::Mark(crate::ground::marks::FRONT.to_owned()))
                .count()
        };
        assert_eq!(marked(COORDINATES), 0, "its name would name the world");
        assert!(marked(FLIGHT) > 0, "after the first flight the worlds are known");
    }

    #[test]
    fn a_mark_on_a_world_not_known_yet_is_not_drawn() {
        let (world, settings, _, _) = own_system();
        let marked = |stage| {
            chart_at_with(&[mark_on_a_neighbour], &world, &settings, GameMs(0), Some(LEA), stage)
                .objects
                .iter()
                .filter(|object| matches!(object.kind, Kind::Mark(_)))
                .count()
        };
        assert_eq!(marked(COORDINATES), 0, "it would name the world");
        assert!(marked(FLIGHT) > 0, "after the first flight the worlds are known");
    }

    #[test]
    fn the_landing_shows_only_the_own_system() {
        let (world, settings, capital, _) = own_system();
        let map = chart_at(&world, &settings, GameMs(0), Some(LEA), LANDING);
        let system = capital.system_ref().to_string();
        let galaxy = capital.galaxy.to_string();
        for object in &map.objects {
            let inside = object.path == galaxy || object.path == system || object.parent.as_deref() == Some(&system);
            assert!(
                inside,
                "{} ({:?}) lies outside the own system",
                object.path, object.kind
            );
        }
        let systems = of(&map, &Kind::System);
        assert_eq!(systems.len(), 1, "no other system is sent");
        assert!(systems[0].known, "the own system is known");
        assert_eq!(of(&map, &Kind::Galaxy).len(), 1, "only the own galaxy as the frame");
        let worlds = world
            .universe
            .planets
            .keys()
            .filter(|place| place.system_ref() == capital.system_ref())
            .count();
        assert_eq!(
            of(&map, &Kind::Planet).len(),
            worlds,
            "every world of the own system is drawn"
        );
        assert_eq!(map.home, Some(capital.to_string()));
    }

    #[test]
    fn the_other_worlds_of_the_own_system_are_grey_until_the_first_flight() {
        let (world, settings, capital, outermost) = own_system();
        for stage in [LANDING, COORDINATES] {
            let map = chart_at(&world, &settings, GameMs(0), Some(LEA), stage);
            let own = map
                .objects
                .iter()
                .find(|object| object.path == capital.to_string())
                .unwrap();
            assert!(own.owned && own.known, "the own world at stage {stage}");
            assert_eq!(own.name, world.universe.planets[&capital].name);
            let others = others_in_system(&map, capital);
            assert!(others.len() >= 2, "stage {stage}: the other worlds are drawn");
            for other in &others {
                let place: crate::universe::Place = other.path.parse().unwrap();
                assert!(!other.known, "stage {stage}: {} is greyed", other.path);
                assert!(!other.owned, "stage {stage}: no owner shown for {}", other.path);
                assert_ne!(other.name, world.universe.planets[&place].name, "no real name");
                assert!(
                    other.name == UNKNOWN_WORLD || other.name == QUESTION_WORLD,
                    "stage {stage}: {} is called {}",
                    other.path,
                    other.name
                );
            }
            let questions: Vec<_> = others
                .iter()
                .filter(|other| other.name == QUESTION_WORLD)
                .map(|other| other.path.clone())
                .collect();
            assert_eq!(
                questions,
                vec![outermost.to_string()],
                "stage {stage}: the outermost world carries the question mark, like Pluto"
            );
        }
    }

    #[test]
    fn the_coordinates_add_the_fog_of_today() {
        let (world, settings, capital, _) = own_system();
        let today = chart(&world, &settings, GameMs(0), Some(LEA));
        let map = chart_at(&world, &settings, GameMs(0), Some(LEA), COORDINATES);
        let systems = |chart: &Chart| -> Vec<(String, bool)> {
            of(chart, &Kind::System)
                .iter()
                .map(|system| (system.path.clone(), system.known))
                .collect()
        };
        assert_eq!(systems(&map), systems(&today), "every system as today, with its fog");
        let system = capital.system_ref().to_string();
        let foreign = |chart: &Chart| -> Vec<ChartObject> {
            of(chart, &Kind::Planet)
                .into_iter()
                .filter(|planet| planet.parent.as_deref() != Some(system.as_str()))
                .cloned()
                .collect()
        };
        assert_eq!(
            foreign(&map),
            foreign(&today),
            "the worlds of the other known systems as today"
        );
        assert!(others_in_system(&map, capital).iter().all(|other| !other.known));
    }

    #[test]
    fn from_the_first_flight_the_map_is_the_one_of_today() {
        let (world, settings, capital, _) = own_system();
        for stage in [FLIGHT, LAST] {
            let map = chart_at(&world, &settings, GameMs(0), Some(LEA), stage);
            assert_eq!(map, chart(&world, &settings, GameMs(0), Some(LEA)), "stage {stage}");
            assert!(others_in_system(&map, capital).iter().all(|other| other.known));
        }
    }

    #[test]
    fn the_question_marks_are_a_number_of_the_admin() {
        let (world, mut settings, capital, _) = own_system();
        let param = Param::from_code(QUESTIONS).expect("the number chart.question_worlds in params.toml");
        assert_eq!(settings.value(param, GameMs(0)), 1, "one question mark at first");
        settings.change(param, 0, GameMs(0), false).unwrap();
        let none = chart_at(&world, &settings, GameMs(0), Some(LEA), LANDING);
        let others = others_in_system(&none, capital);
        assert_ne!(others.len(), 0);
        assert!(
            others.iter().all(|other| other.name == UNKNOWN_WORLD),
            "no question mark"
        );
        settings.change(param, 50, GameMs(0), false).unwrap();
        let all = chart_at(&world, &settings, GameMs(0), Some(LEA), LANDING);
        let others = others_in_system(&all, capital);
        assert_ne!(others.len(), 0);
        assert!(
            others.iter().all(|other| other.name == QUESTION_WORLD),
            "a question mark on each"
        );
    }

    fn home_mark(world: &World, settings: &Settings, moment: GameMs, viewer: Option<PlayerId>) -> Vec<ChartObject> {
        let Some(capital) = viewer
            .and_then(|player| world.players.get(&player))
            .and_then(|player| player.capital)
        else {
            return Vec::new();
        };
        let mut mark = battle(world, settings, moment, viewer).remove(0);
        mark.path = format!("{}:heim", capital.system_ref());
        mark.parent = Some(capital.system_ref().to_string());
        vec![mark]
    }

    fn far_mark(world: &World, settings: &Settings, moment: GameMs, viewer: Option<PlayerId>) -> Vec<ChartObject> {
        let own = viewer
            .and_then(|player| world.players.get(&player))
            .and_then(|player| player.capital)
            .map(crate::universe::Place::system_ref);
        let far = world.universe.systems.keys().find(|here| Some(**here) != own).unwrap();
        let mut mark = battle(world, settings, moment, viewer).remove(0);
        mark.path = format!("{far}:fern");
        mark.parent = Some(far.to_string());
        vec![mark]
    }

    #[test]
    fn the_landing_keeps_only_the_marks_of_the_own_system() {
        let (world, settings, capital, _) = own_system();
        let map = chart_at_with(&[home_mark, far_mark], &world, &settings, GameMs(0), Some(LEA), LANDING);
        let marks: Vec<String> = of(&map, &Kind::Mark("battle".to_owned()))
            .iter()
            .map(|mark| mark.path.clone())
            .collect();
        assert_eq!(marks, vec![format!("{}:heim", capital.system_ref())]);
        let later = chart_at_with(
            &[home_mark, far_mark],
            &world,
            &settings,
            GameMs(0),
            Some(LEA),
            COORDINATES,
        );
        assert_eq!(
            of(&later, &Kind::Mark("battle".to_owned())).len(),
            2,
            "both from Koordinaten on"
        );
    }
}
