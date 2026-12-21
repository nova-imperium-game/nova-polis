//! The places in the void on the map (okf/features/v3-study-ideas.md §2): the
//! black hole in the core of every galaxy, „Der Schlund“ between two
//! neighbouring galaxies and the supernova remnant „Aschenkrone“ behind the
//! last galaxy. What Astronomie shows decides who sees them: a core once the
//! realm sees its galaxy, the rest at the Galaxienhaufen. They are marks of
//! the map only; flight routes and expeditions to them come later.

use polis_config::{GameMs, Param, Settings};

use crate::chart::{ChartObject, Kind};
use crate::gates::drift::centre;
use crate::research::astronomy;
use crate::research::astronomy::{cluster_level, galaxy_level, neighbour_level};
use crate::universe::GalaxyKind;
use crate::world::{PlayerId, World};

/// The art of the mark of a galaxy's core black hole; its path is
/// `kern:<galaxy>`.
pub const CORE_ART: &str = "kern";
/// The art of the mark of a black hole between galaxies; its path is
/// `schlund:<first>-<second>`.
pub const GULF_ART: &str = "schlund";
/// The art of the mark of the supernova remnant; its path is `aschenkrone`.
pub const ASH_ART: &str = "aschenkrone";

fn object(style: &str, path: String, name: String, spot: (i64, i64), radius: i64) -> ChartObject {
    ChartObject {
        kind: Kind::Mark(style.to_owned()),
        path,
        parent: None,
        pos_x: spot.0,
        pos_y: spot.1,
        radius,
        extent: radius,
        orbit: 0,
        angle_step: 0,
        name,
        owned: false,
        known: true,
    }
}

/// Whether Astronomie of `level` shows the galaxy `number` below the
/// Galaxienhaufen: the own galaxy from its level, its neighbour
/// ([`astronomy::neighbour_galaxy`]) a level later.
fn reaches(level: i64, home: u32, neighbour: Option<u32>, number: u32) -> bool {
    (number == home && level >= galaxy_level()) || (Some(number) == neighbour && level >= neighbour_level())
}

/// The places in the void `viewer` sees, by what its Astronomie shows.
#[must_use]
pub fn marks(world: &World, settings: &Settings, moment: GameMs, viewer: Option<PlayerId>) -> Vec<ChartObject> {
    let Some(player) = viewer else {
        return Vec::new();
    };
    let level = astronomy(world, player);
    let radius = settings.value(Param::ChartPlanetRadius, moment);
    let value = |param| settings.value(param, moment);
    let universe = &world.universe;
    let everything = level >= cluster_level();
    let home = world
        .players
        .get(&player)
        .and_then(|realm| realm.capital)
        .map(|capital| capital.galaxy);
    let neighbour = home.and_then(|home| astronomy::neighbour_galaxy(universe, home));
    let mut objects = Vec::new();
    let mut centres = Vec::new();
    for (number, galaxy) in &universe.galaxies {
        let Some(middle) = centre(universe, *number) else {
            continue;
        };
        centres.push((*number, middle, galaxy.width));
        if everything || home.is_some_and(|home| reaches(level, home, neighbour, *number)) {
            objects.push(object(
                CORE_ART,
                format!("{CORE_ART}:{number}"),
                format!(
                    "Schwarzes Loch im Kern der Galaxie {number} ({})",
                    GalaxyKind::of_galaxy(*number).label()
                ),
                middle,
                radius,
            ));
        }
    }
    if !everything {
        return objects;
    }
    for (index, (&(first, from, _), &(second, towards, _))) in centres.iter().zip(centres.iter().skip(1)).enumerate() {
        let spot = (
            i64::midpoint(from.0, towards.0),
            i64::midpoint(from.1, towards.1).saturating_add(value(Param::VoidSchlundOffset)),
        );
        let name = if index == 0 {
            "Der Schlund".to_owned()
        } else {
            format!("Schlund zwischen Galaxie {first} und {second}")
        };
        objects.push(object(
            GULF_ART,
            format!("{GULF_ART}:{first}-{second}"),
            name,
            spot,
            radius,
        ));
    }
    if let Some((_, last, width)) = centres.last() {
        let spot = (
            last.0
                .saturating_add(i64::midpoint(0, *width))
                .saturating_add(value(Param::VoidAshEast)),
            last.1.saturating_add(value(Param::VoidAshSouth)),
        );
        objects.push(object(
            ASH_ART,
            ASH_ART.to_owned(),
            "Aschenkrone".to_owned(),
            spot,
            radius,
        ));
    }
    objects
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::research::astronomy::{deepest, neighbour_level};
    use crate::universe::GalaxyKind;
    use crate::world::Command;

    const LEA: PlayerId = PlayerId(1);

    fn world_at(level: i64) -> (World, Settings) {
        let settings = Settings::defaults();
        let mut world = World::default();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        world.research.realms.entry(LEA).or_default().astronomy = level;
        (world, settings)
    }

    fn arts(objects: &[ChartObject]) -> Vec<String> {
        objects
            .iter()
            .map(|object| match &object.kind {
                Kind::Mark(art) => art.clone(),
                other => format!("{other:?}"),
            })
            .collect()
    }

    #[test]
    fn the_levels_of_the_ladder_are_in_order() {
        assert_eq!(neighbour_level(), galaxy_level() + 1);
        assert_eq!(cluster_level(), neighbour_level() + 1);
        assert_eq!(cluster_level() + 1, deepest());
    }

    #[test]
    fn the_galaxies_take_the_kinds_in_turn() {
        assert_eq!(GalaxyKind::of_galaxy(1), GalaxyKind::Spiral);
        assert_eq!(GalaxyKind::of_galaxy(2), GalaxyKind::IrregularDwarf);
        assert_eq!(GalaxyKind::of_galaxy(3), GalaxyKind::Elliptical);
        assert_eq!(GalaxyKind::of_galaxy(4), GalaxyKind::Spiral);
        assert_eq!(GalaxyKind::of_galaxy(0), GalaxyKind::Spiral);
        assert_eq!(GalaxyKind::Spiral.label(), "Spiralgalaxie");
        assert_eq!(GalaxyKind::IrregularDwarf.label(), "Irreguläre Zwerggalaxie");
        assert_eq!(GalaxyKind::Elliptical.label(), "Elliptische Galaxie");
    }

    #[test]
    fn nobody_sees_the_void_without_astronomie_or_a_seat() {
        let (world, settings) = world_at(galaxy_level() - 1);
        assert_eq!(marks(&world, &settings, GameMs(0), None), Vec::new());
        assert_eq!(marks(&world, &settings, GameMs(0), Some(LEA)), Vec::new());
    }

    #[test]
    fn the_own_galaxy_shows_its_core_and_nothing_else() {
        let (world, settings) = world_at(galaxy_level());
        let seen = marks(&world, &settings, GameMs(0), Some(LEA));
        assert_eq!(arts(&seen), vec![CORE_ART.to_owned()]);
        let home = world.players[&LEA].capital.unwrap().galaxy;
        assert_eq!(seen[0].path, format!("kern:{home}"));
        assert!(seen[0].name.starts_with("Schwarzes Loch im Kern der Galaxie"));
        let (centre_east, centre_south) = centre(&world.universe, home).unwrap();
        assert_eq!((seen[0].pos_x, seen[0].pos_y), (centre_east, centre_south));
        assert_eq!(seen[0].radius, settings.value(Param::ChartPlanetRadius, GameMs(0)));
        assert_eq!(seen[0].parent, None);
        assert!(seen[0].known && !seen[0].owned);
    }

    #[test]
    fn the_galaxienhaufen_shows_every_core_the_gulfs_and_the_ash() {
        let (world, settings) = world_at(cluster_level());
        let seen = marks(&world, &settings, GameMs(0), Some(LEA));
        let galaxies = world.universe.galaxies.len();
        assert!(galaxies >= 3, "the default universe has several galaxies");
        let cores = seen
            .iter()
            .filter(|object| object.kind == Kind::Mark(CORE_ART.to_owned()))
            .count();
        let gulfs: Vec<&ChartObject> = seen
            .iter()
            .filter(|object| object.kind == Kind::Mark(GULF_ART.to_owned()))
            .collect();
        assert_eq!(cores, galaxies);
        assert_eq!(gulfs.len(), galaxies - 1);
        assert_eq!(gulfs[0].name, "Der Schlund");
        assert_eq!(gulfs[0].path, "schlund:1-2");
        assert_eq!(gulfs[1].name, "Schlund zwischen Galaxie 2 und 3");
        let first = centre(&world.universe, 1).unwrap();
        let second = centre(&world.universe, 2).unwrap();
        assert_eq!(
            (gulfs[0].pos_x, gulfs[0].pos_y),
            (
                i64::midpoint(first.0, second.0),
                i64::midpoint(first.1, second.1) + settings.value(Param::VoidSchlundOffset, GameMs(0))
            )
        );
        let ash = seen.last().unwrap();
        assert_eq!(ash.kind, Kind::Mark(ASH_ART.to_owned()));
        assert_eq!(ash.name, "Aschenkrone");
        let last = world.universe.galaxies.keys().max().copied().unwrap();
        let (east, south) = centre(&world.universe, last).unwrap();
        let width = world.universe.galaxies[&last].width;
        assert_eq!(
            ash.pos_x,
            east + width / 2 + settings.value(Param::VoidAshEast, GameMs(0))
        );
        assert_eq!(ash.pos_y, south + settings.value(Param::VoidAshSouth, GameMs(0)));
        assert_eq!(seen.len(), cores + gulfs.len() + 1);
    }

    #[test]
    fn the_next_galaxy_shows_its_core_one_level_later_and_no_further_one() {
        let (mut world, settings) = world_at(neighbour_level());
        let home = world.players[&LEA].capital.unwrap().galaxy;
        let paths = |world: &World| -> Vec<String> {
            marks(world, &settings, GameMs(0), Some(LEA))
                .into_iter()
                .map(|object| object.path)
                .collect()
        };
        assert_eq!(
            paths(&world),
            vec![format!("kern:{home}"), format!("kern:{}", home + 1)]
        );
        world.research.realms.entry(LEA).or_default().astronomy = galaxy_level();
        assert_eq!(paths(&world), vec![format!("kern:{home}")]);
        world.players.get_mut(&LEA).unwrap().capital = None;
        assert_eq!(paths(&world), Vec::<String>::new());
    }

    #[test]
    fn a_capital_in_the_last_galaxy_sees_the_core_of_the_one_before() {
        let (mut world, settings) = world_at(neighbour_level());
        let last = *world.universe.galaxies.keys().last().unwrap();
        let before = *world.universe.galaxies.keys().rev().nth(1).unwrap();
        let capital = world.players[&LEA].capital.unwrap();
        world.players.get_mut(&LEA).unwrap().capital = Some(crate::universe::Place {
            galaxy: last,
            ..capital
        });
        let paths: Vec<String> = marks(&world, &settings, GameMs(0), Some(LEA))
            .into_iter()
            .map(|object| object.path)
            .collect();
        assert_eq!(paths, vec![format!("kern:{before}"), format!("kern:{last}")]);
        assert_eq!(astronomy::neighbour_galaxy(&world.universe, last), Some(before));
    }

    #[test]
    fn the_marks_are_on_the_map() {
        let (world, settings) = world_at(cluster_level());
        let objects = crate::chart::chart(&world, &settings, GameMs(0), Some(LEA)).objects;
        for art in [CORE_ART, GULF_ART, ASH_ART] {
            let found = objects.iter().find(|object| object.kind == Kind::Mark(art.to_owned()));
            let found = found.unwrap_or_else(|| panic!("{art} is not on the map"));
            assert_eq!(found.extent, found.radius);
        }
    }
}
