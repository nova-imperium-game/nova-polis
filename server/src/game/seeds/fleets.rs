//! The scenarios of the fleets: the realm of the study (Aurelia, Kestrel,
//! Nox) with its fleets and commanders, the draft „Stachelschwein“, and the
//! enemy Haus Kaltmark on its world 1:29:7. The data are test data in
//! `server/seeds/fleets.json`, not numbers of the game.

use std::collections::BTreeMap;

use laravel::time::SignedDuration;
use polis_core::fleets::battle::Focus;
use polis_core::fleets::design::{Design, Hull, Parts};
use polis_core::fleets::{Commander, Fleet, Flight, Mission, Model, Ring, Sighting, Stance, Task};
use polis_core::universe::{Good, PlanetKind, StarSystem};
use polis_core::{Command, GameMs, Place, Planet, PlayerId, World};
use serde::Deserialize;

use super::Seed;
use super::universe::{WorldSpec, furnish};

/// The scenarios of the fleets.
pub const SCENARIOS: &[&str] = &[
    "schiffe-bauen",
    "schiff-entwerfen",
    "flotte-haltung",
    "angriff-abwehren",
    "tagesbeginn",
    "tagesbeginn-handy",
    "angreifen",
];

/// The scenarios with a hostile fleet on its way to Nox.
const UNDER_ATTACK: &[&str] = &["angriff-abwehren", "tagesbeginn", "tagesbeginn-handy"];

const DATA: &str = include_str!("../../../seeds/fleets.json");

/// A fleet of the realm.
#[derive(Clone, Debug, Deserialize)]
struct FleetSpec {
    name: String,
    world: String,
    ships: BTreeMap<String, i64>,
    stance: Stance,
    focus: Focus,
    commander: Option<Commander>,
}

/// The draft of the scenario.
#[derive(Clone, Debug, Deserialize)]
struct DesignSpec {
    name: String,
    hull: Hull,
    parts: Parts,
}

/// The enemy and its world.
#[derive(Clone, Debug, Deserialize)]
struct EnemySpec {
    name: String,
    world: String,
    place: Place,
    kind: PlanetKind,
    stock: BTreeMap<Good, i64>,
    ring: i64,
    ships: BTreeMap<String, i64>,
    seen_hours_ago: i64,
}

/// The hostile flight.
#[derive(Clone, Debug, Deserialize)]
struct AttackSpec {
    target: String,
    ships: BTreeMap<String, i64>,
    left_hours: i64,
    flown_hours: i64,
}

/// Everything of the scenarios.
#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Data {
    realm: Vec<WorldSpec>,
    rings: BTreeMap<String, i64>,
    fleets: Vec<FleetSpec>,
    design: DesignSpec,
    enemy: EnemySpec,
    attack: AttackSpec,
}

pub(crate) fn data() -> laravel::Result<Data> {
    Ok(serde_json::from_str(DATA)?)
}

fn hours(count: i64) -> i64 {
    i64::try_from(SignedDuration::from_hours(count).as_millis()).unwrap_or(i64::MAX)
}

fn ships(codes: &BTreeMap<String, i64>) -> BTreeMap<Model, i64> {
    codes
        .iter()
        .filter_map(|(code, many)| Some((Model::parse(code)?, *many)))
        .collect()
}

fn place_of(world: &World, player: PlayerId, name: &str) -> Option<Place> {
    world
        .universe
        .worlds_of(player)
        .find(|(_, planet)| planet.name == name)
        .map(|(place, _)| *place)
}

/// Builds the situation of the fleets for `player` against `enemy`.
pub(crate) fn stage(world: &mut World, player: PlayerId, enemy: PlayerId, data: &Data, attacked: bool) {
    furnish(world, player, &data.realm);
    let moment = world.settled;
    for (name, level) in &data.rings {
        if let Some(place) = place_of(world, player, name) {
            world.navy.rings.insert(
                place,
                Ring {
                    level: *level,
                    lost: 0,
                    raising: None,
                },
            );
        }
    }
    for spec in &data.fleets {
        let Some(home) = place_of(world, player, &spec.world) else {
            continue;
        };
        world.navy.add_fleet(Fleet {
            owner: player,
            name: format!("{} {}", spec.name, spec.world),
            home,
            place: home,
            ships: ships(&spec.ships),
            stance: spec.stance,
            focus: spec.focus,
            commander: spec.commander.clone(),
            task: Task::Idle,
        });
    }
    world.navy.add_design(Design {
        owner: player,
        name: data.design.name.clone(),
        hull: data.design.hull,
        parts: data.design.parts.clone(),
        ordered: None,
        ready: None,
    });
    enemy_world(world, player, enemy, data, moment);
    if attacked {
        attack(world, player, enemy, data, moment);
    }
}

/// The world of the enemy with its ring and guard, and what the realm saw of it.
fn enemy_world(world: &mut World, player: PlayerId, enemy: PlayerId, data: &Data, moment: GameMs) {
    let target = data.enemy.place;
    let capital = world.players.get(&player).and_then(|seat| seat.capital);
    if let Some(star) = capital.and_then(|capital| world.universe.systems.get(&capital.system_ref()).copied()) {
        world.universe.systems.entry(target.system_ref()).or_insert(StarSystem {
            east: star.east,
            south: star.south,
        });
    }
    let mut planet = Planet::unclaimed(data.enemy.world.clone(), data.enemy.kind, 0, 1);
    planet.stock.clone_from(&data.enemy.stock);
    world.universe.planets.insert(target, planet);
    world.universe.grant(target, Some(enemy));
    world.universe.reveal(player, target.system_ref());
    world.navy.rings.insert(
        target,
        Ring {
            level: data.enemy.ring,
            lost: 0,
            raising: None,
        },
    );
    let guard = ships(&data.enemy.ships);
    let settings = polis_core::Settings::defaults();
    let rules = polis_core::fleets::design::Rules {
        settings: &settings,
        moment,
    };
    let hulls: BTreeMap<Hull, i64> = guard
        .iter()
        .filter_map(|(model, many)| Some((world.navy.hull(*model)?, *many)))
        .collect();
    let guard_fleet = Fleet {
        owner: enemy,
        name: format!("Wache {}", data.enemy.world),
        home: target,
        place: target,
        ships: guard,
        stance: Stance::Hold,
        focus: Focus::Small,
        commander: None,
        task: Task::Idle,
    };
    let attack = world.navy.attack(&guard_fleet, rules);
    world.navy.add_fleet(guard_fleet);
    let lances = world.navy.rings.get(&target).map_or(0, |ring| ring.lances(rules));
    world.navy.sightings.entry(player).or_default().insert(
        target,
        Sighting {
            seen: GameMs(moment.0 - hours(data.enemy.seen_hours_ago)),
            lances,
            ships: hulls,
            attack,
        },
    );
}

/// The hostile fleet on its way to the target of the scenario.
fn attack(world: &mut World, player: PlayerId, enemy: PlayerId, data: &Data, moment: GameMs) {
    let target = data.enemy.place;
    let Some(victim) = place_of(world, player, &data.attack.target) else {
        return;
    };
    world.navy.add_fleet(Fleet {
        owner: enemy,
        name: format!("Sturmflotte {}", data.enemy.world),
        home: target,
        place: target,
        ships: ships(&data.attack.ships),
        stance: Stance::Hold,
        focus: Focus::Towers,
        commander: None,
        task: Task::Flight(Flight {
            target: victim,
            mission: Mission::Assault,
            depart: GameMs(moment.0 - hours(data.attack.flown_hours)),
            arrive: GameMs(moment.0 + hours(data.attack.left_hours)),
            loot: BTreeMap::new(),
        }),
    });
}

/// Seeds `scenario`.
///
/// # Errors
///
/// Fails when the data or the store does.
pub async fn seed(scenario: &str, seed: &Seed) -> laravel::Result<()> {
    let data = data()?;
    let joined = seed
        .play(Command::Join {
            name: data.enemy.name.clone(),
        })
        .await?
        .map_err(|refusal| laravel::Error::msg(refusal.to_string()))?;
    let enemy = joined
        .iter()
        .find_map(|event| match &event.kind {
            polis_core::EventKind::Joined { player, .. } => Some(*player),
            _ => None,
        })
        .ok_or_else(|| laravel::Error::msg("the enemy took no seat"))?;
    let player = seed.player;
    let attacked = UNDER_ATTACK.contains(&scenario);
    seed.edit(move |world| stage(world, player, enemy, &data, attacked))
        .await
}

#[cfg(test)]
mod tests {
    use polis_core::Settings;

    use super::*;

    fn staged(attacked: bool) -> World {
        let settings = Settings::defaults();
        let mut world = World::default();
        for name in ["Lea", "Haus Kaltmark"] {
            world
                .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        stage(&mut world, PlayerId(1), PlayerId(2), &data().unwrap(), attacked);
        world
    }

    #[test]
    fn the_realm_has_its_fleets_and_the_enemy_its_world() {
        let world = staged(false);
        let target: Place = "1:29:7".parse().unwrap();
        assert_eq!(world.universe.planets[&target].owner, Some(PlayerId(2)));
        assert!(world.universe.knows(PlayerId(1), target.system_ref()));
        let own: Vec<&Fleet> = world.navy.fleets_of(PlayerId(1)).map(|(_, fleet)| fleet).collect();
        assert_eq!(own.len(), 2);
        assert_eq!(own[0].name, "Heimatflotte Aurelia");
        assert!(own[0].commander.is_some());
        let seen = &world.navy.sightings[&PlayerId(1)][&target];
        assert_eq!(seen.ships[&Hull::Frigate], 6);
        assert!(seen.lances > 0 && seen.attack > 0);
        assert!(world.navy.designs.values().any(|found| found.name == "Stachelschwein"));
        assert!(
            !world
                .navy
                .fleets
                .values()
                .any(|fleet| matches!(fleet.task, Task::Flight(_)))
        );
    }

    #[test]
    fn under_attack_a_fleet_flies_to_nox() {
        let world = staged(true);
        let nox = place_of(&world, PlayerId(1), "Nox").unwrap();
        let flying = world
            .navy
            .fleets
            .values()
            .find_map(|fleet| match &fleet.task {
                Task::Flight(flight) => Some((fleet.owner, flight.target, flight.arrive)),
                _ => None,
            })
            .unwrap();
        assert_eq!(flying, (PlayerId(2), nox, GameMs(hours(5))));
        assert_eq!(world.navy.rings[&nox].level, 2);
    }
}
