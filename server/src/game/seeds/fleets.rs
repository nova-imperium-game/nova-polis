//! The scenarios of the fleets: the realm of the study (Aurelia, Kestrel,
//! Nox) with its fleets and commanders, the draft „Stachelschwein“, and the
//! enemy Haus Kaltmark on its world 1:29:7. The data are test data in
//! `server/seeds/fleets.json`, not numbers of the game.

use std::collections::{BTreeMap, BTreeSet};

use laravel::time::SignedDuration;
use polis_core::fleets::battle::Focus;
use polis_core::fleets::captains::Contract;
use polis_core::fleets::design::{Design, Hull, Parts};
use polis_core::fleets::marque::Marque;
use polis_core::fleets::mother::{Mother, Site};
use polis_core::fleets::union::{Member, Union};
use polis_core::fleets::{Battle, Commander, Fleet, Flight, Losses, Mission, Model, Ring, Sighting, Stance, Task};
use polis_core::trade::{Leg, PirateArea, Route, Target};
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
    "ring-ausbauen",
    "schlacht-karte",
    "schlacht-befehl",
    "verband",
    "mutterschiff",
    "freie-kapitaene",
    "kaperbrief",
];

/// The scenario where the realm holds as many captains as it may.
const CAPTAINS: &str = "freie-kapitaene";

/// The scenario with a pirate area to issue a letter in, and a letter
/// against the realm.
const MARQUE: &str = "kaperbrief";

/// The scenario with a joint attack ready to start.
const UNION: &str = "verband";

/// The scenario with two mother ships.
const MOTHERS: &str = "mutterschiff";

/// The scenarios with a running battle at the world of an ally.
const IN_BATTLE: &[&str] = &["schlacht-karte", "schlacht-befehl"];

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

/// A fleet in the running battle.
#[derive(Clone, Debug, Deserialize)]
struct FighterSpec {
    name: String,
    ships: BTreeMap<String, i64>,
    start: i64,
    focus: Focus,
}

/// The running battle at the world of an ally.
#[derive(Clone, Debug, Deserialize)]
struct BattleSpec {
    ally: String,
    world: String,
    place: Place,
    kind: PlanetKind,
    ring: i64,
    round: i64,
    next_minutes: i64,
    lost: Losses,
    attacker: FighterSpec,
    ally_fleet: FighterSpec,
    own_fleet: FighterSpec,
}

/// A fleet of the joint attack.
#[derive(Clone, Debug, Deserialize)]
struct ShipsSpec {
    name: String,
    ships: BTreeMap<String, i64>,
}

/// The joint attack on the enemy's world, with an ally.
#[derive(Clone, Debug, Deserialize)]
struct UnionSpec {
    ally: String,
    lead: ShipsSpec,
    ally_fleet: ShipsSpec,
}

/// A mother ship of the realm.
#[derive(Clone, Debug, Deserialize)]
struct MotherSpec {
    name: String,
    site: Site,
    salvage: i64,
    freighters: i64,
    carries: Option<ShipsSpec>,
}

/// Who has hired which captains of the pool.
#[derive(Clone, Debug, Deserialize)]
struct CaptainsSpec {
    own: Vec<u32>,
    enemy: Vec<u32>,
}

/// A pirate area of the scenario.
#[derive(Clone, Debug, Deserialize)]
struct AreaSpec {
    name: String,
    radius: i64,
    pressure: i64,
    #[serde(default)]
    taken: i64,
}

/// A route of the enemy through the free area.
#[derive(Clone, Debug, Deserialize)]
struct RouteSpec {
    name: String,
    load: i64,
    freighters: i64,
    hours: i64,
}

/// The letters of marque of the scenario.
#[derive(Clone, Debug, Deserialize)]
struct MarqueSpec {
    free: AreaSpec,
    hostile: AreaSpec,
    route: RouteSpec,
}

/// Everything of the scenarios.
#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Data {
    realm: Vec<WorldSpec>,
    places: BTreeMap<String, Place>,
    rings: BTreeMap<String, i64>,
    fleets: Vec<FleetSpec>,
    design: DesignSpec,
    enemy: EnemySpec,
    attack: AttackSpec,
    battle: BattleSpec,
    union: UnionSpec,
    mothers: Vec<MotherSpec>,
    captains: CaptainsSpec,
    marque: MarqueSpec,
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

/// Moves the own world `name` to the place the study gives it.
fn settle_at(world: &mut World, player: PlayerId, name: &str, target: Place) {
    let Some(from) = place_of(world, player, name) else {
        return;
    };
    let star = world.universe.systems.get(&from.system_ref()).copied();
    if let (Some(planet), Some(star)) = (world.universe.planets.remove(&from), star) {
        world.universe.systems.entry(target.system_ref()).or_insert(star);
        world.universe.planets.insert(target, planet);
        world.universe.reveal(player, target.system_ref());
        if let Some(entry) = world.universe.sky.get_mut(&target.system_ref()) {
            entry.belt = false;
        }
    }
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
    for (name, target) in &data.places {
        settle_at(world, player, name, *target);
    }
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

/// The battle of Kaltmark against the world of the ally, where a fleet of
/// the realm helps to defend.
pub(crate) fn battle(world: &mut World, player: PlayerId, enemy: PlayerId, ally: PlayerId, data: &Data) {
    let spec = &data.battle;
    let moment = world.settled;
    if let Some(star) = world
        .players
        .get(&player)
        .and_then(|seat| seat.capital)
        .and_then(|capital| world.universe.systems.get(&capital.system_ref()).copied())
    {
        world.universe.systems.entry(spec.place.system_ref()).or_insert(star);
    }
    world
        .universe
        .planets
        .insert(spec.place, Planet::unclaimed(spec.world.clone(), spec.kind, 0, 1));
    world.universe.grant(spec.place, Some(ally));
    world.universe.reveal(player, spec.place.system_ref());
    world.navy.rings.insert(
        spec.place,
        Ring {
            level: spec.ring,
            lost: 0,
            raising: None,
        },
    );
    let id = world.navy.take_id();
    let mut start = BTreeMap::new();
    for (owner, fighter) in [
        (enemy, &spec.attacker),
        (ally, &spec.ally_fleet),
        (player, &spec.own_fleet),
    ] {
        let fleet = world.navy.add_fleet(Fleet {
            owner,
            name: fighter.name.clone(),
            home: spec.place,
            place: spec.place,
            ships: ships(&fighter.ships),
            stance: Stance::Hold,
            focus: fighter.focus,
            commander: None,
            task: Task::Battle(id),
        });
        start.insert(fleet, fighter.start);
    }
    let minute = i64::try_from(SignedDuration::from_mins(1).as_millis()).unwrap_or(i64::MAX);
    let settings = polis_core::Settings::defaults();
    let rules = polis_core::fleets::design::Rules {
        settings: &settings,
        moment,
    };
    let lances = world.navy.rings.get(&spec.place).map_or(0, |ring| ring.lances(rules));
    world.navy.battles.insert(
        id,
        Battle {
            place: spec.place,
            attacker: enemy,
            defender: Some(ally),
            begun: GameMs(moment.0 - hours(spec.round)),
            round: spec.round,
            next: GameMs(moment.0 + spec.next_minutes * minute),
            start,
            lances,
            wear: BTreeMap::new(),
            lost: spec.lost,
            orders: BTreeMap::new(),
            allies: BTreeSet::new(),
        },
    );
}

fn idle(owner: PlayerId, spec: &ShipsSpec, home: Place, task: Task) -> Fleet {
    Fleet {
        owner,
        name: spec.name.clone(),
        home,
        place: home,
        ships: ships(&spec.ships),
        stance: Stance::Hold,
        focus: Focus::Small,
        commander: None,
        task,
    }
}

/// The joint attack of the realm and the ally on the enemy's world: both
/// sent a fleet and reported ready, the player leads.
pub(crate) fn union(world: &mut World, player: PlayerId, ally: PlayerId, data: &Data) {
    let homes = (
        world.players.get(&player).and_then(|seat| seat.capital),
        world.players.get(&ally).and_then(|seat| seat.capital),
    );
    let (Some(home), Some(ally_home)) = homes else {
        return;
    };
    let spec = &data.union;
    let ours = world.navy.add_fleet(idle(player, &spec.lead, home, Task::Idle));
    let theirs = world
        .navy
        .add_fleet(idle(ally, &spec.ally_fleet, ally_home, Task::Idle));
    let ready = |fleet| Member {
        fleets: BTreeSet::from([fleet]),
        ready: true,
    };
    let id = world.navy.take_id();
    world.navy.unions.insert(
        id,
        Union {
            name: format!("Sturm auf {}", data.enemy.world),
            leader: player,
            target: data.enemy.place,
            members: BTreeMap::from([(player, ready(ours)), (ally, ready(theirs))]),
            arrive: None,
        },
    );
}

/// The mother ships of the realm, one waiting in the orbit, one mining; the
/// realm knows the deep sites.
pub(crate) fn mothers(world: &mut World, player: PlayerId, data: &Data) {
    let Some(home) = world.players.get(&player).and_then(|seat| seat.capital) else {
        return;
    };
    let settings = polis_core::Settings::defaults();
    let deep = settings.value(polis_core::Param::FleetsMotherAstronomyDeep, world.settled);
    world.research.realms.entry(player).or_default().astronomy = deep;
    let span = settings.value(polis_core::Param::FleetsMotherDeliveryMs, world.settled);
    for spec in &data.mothers {
        let id = world.navy.take_id();
        world.navy.mothers.insert(
            id,
            Mother {
                owner: player,
                name: spec.name.clone(),
                home,
                site: spec.site,
                salvage: spec.salvage,
                freighters: spec.freighters,
                moving: None,
                next: (spec.site != Site::Orbit).then(|| GameMs(world.settled.0 + span)),
            },
        );
        if let Some(carried) = &spec.carries {
            world.navy.add_fleet(idle(player, carried, home, Task::Carried(id)));
        }
    }
}

/// The captains of the pool that the realm and the enemy hired at the start
/// of the round; their fleets wait at the capitals.
pub(crate) fn captains(world: &mut World, player: PlayerId, enemy: PlayerId, data: &Data) {
    let settings = polis_core::Settings::defaults();
    let rules = polis_core::fleets::design::Rules {
        settings: &settings,
        moment: world.settled,
    };
    let offers = world.navy.offers(rules);
    let wage = rules.value(polis_core::Param::FleetsCaptainWage);
    let until = GameMs(world.settled.0 + rules.value(polis_core::Param::FleetsCaptainTermMs));
    let hires = data.captains.own.iter().map(|index| (player, *index));
    for (owner, index) in hires.chain(data.captains.enemy.iter().map(|index| (enemy, *index))) {
        let home = world.players.get(&owner).and_then(|seat| seat.capital);
        let (Some(home), Some((_, offer))) = (home, offers.iter().find(|(found, _)| *found == index)) else {
            continue;
        };
        let mut captain = offer.clone();
        let spec = ShipsSpec {
            name: format!("Kompanie {}", captain.name),
            ships: BTreeMap::new(),
        };
        let mut fleet = idle(owner, &spec, home, Task::Idle);
        fleet.ships = std::mem::take(&mut captain.ships);
        let fleet = world.navy.add_fleet(fleet);
        captain.contract = Some(Contract {
            player: owner,
            fleet,
            until,
            wage,
        });
        world.navy.captains.insert(index, captain);
    }
}

fn pirate_area(world: &mut World, spec: &AreaSpec, centre: Place) -> u32 {
    let id = world.trade.next_id();
    world.trade.areas.insert(
        id,
        PirateArea {
            name: spec.name.clone(),
            centre: centre.system_ref(),
            radius: spec.radius,
            pressure: spec.pressure,
            patron: None,
        },
    );
    id
}

/// Two pirate areas instead of the drawn ones: a free one on the realm's
/// capital, which a route of the enemy ends in, and one on the enemy's
/// capital, where the enemy's letter raids the realm.
pub(crate) fn marque(world: &mut World, player: PlayerId, enemy: PlayerId, data: &Data) {
    let homes = (
        world.players.get(&player).and_then(|seat| seat.capital),
        world.players.get(&enemy).and_then(|seat| seat.capital),
    );
    let (Some(home), Some(enemy_home)) = homes else {
        return;
    };
    let spec = &data.marque;
    world.trade.areas.clear();
    pirate_area(world, &spec.free, home);
    let hostile = pirate_area(world, &spec.hostile, enemy_home);
    let route = world.trade.next_id();
    world.trade.routes.insert(
        route,
        Route {
            owner: enemy,
            name: spec.route.name.clone(),
            from: enemy_home,
            target: Target::World(home),
            good: Good::Promethium,
            load: spec.route.load,
            freighters: spec.route.freighters,
            escorted: false,
            detour: false,
            insured: false,
            stage: Leg::Outbound {
                arrives: GameMs(world.settled.0 + hours(spec.route.hours)),
                cargo: spec.route.load,
            },
            last: None,
        },
    );
    let settings = polis_core::Settings::defaults();
    let term = settings.value(polis_core::Param::FleetsMarqueTermMs, world.settled);
    let letter = world.navy.take_id();
    world.navy.marques.insert(
        letter,
        Marque {
            issuer: enemy,
            area: hostile,
            target: player,
            until: GameMs(world.settled.0 + term),
            taken: spec.hostile.taken,
        },
    );
}

async fn join(seed: &Seed, name: &str) -> laravel::Result<PlayerId> {
    let joined = seed
        .play(Command::Join { name: name.to_owned() })
        .await?
        .map_err(|refusal| laravel::Error::msg(refusal.to_string()))?;
    joined
        .iter()
        .find_map(|event| match &event.kind {
            polis_core::EventKind::Joined { player, .. } => Some(*player),
            _ => None,
        })
        .ok_or_else(|| laravel::Error::msg(format!("{name} took no seat")))
}

/// Seeds `scenario`.
///
/// # Errors
///
/// Fails when the data or the store does.
pub async fn seed(scenario: &str, seed: &Seed) -> laravel::Result<()> {
    let data = data()?;
    let enemy = join(seed, &data.enemy.name).await?;
    let ally = if IN_BATTLE.contains(&scenario) {
        Some(join(seed, &data.battle.ally).await?)
    } else {
        None
    };
    let partner = if scenario == UNION {
        Some(join(seed, &data.union.ally).await?)
    } else {
        None
    };
    let player = seed.player;
    let attacked = UNDER_ATTACK.contains(&scenario);
    let carriers = scenario == MOTHERS;
    let (hired, letters) = (scenario == CAPTAINS, scenario == MARQUE);
    Box::pin(seed.edit(move |world| {
        stage(world, player, enemy, &data, attacked);
        if let Some(ally) = ally {
            battle(world, player, enemy, ally, &data);
        }
        if let Some(partner) = partner {
            union(world, player, partner, &data);
        }
        if carriers {
            mothers(world, player, &data);
        }
        if hired {
            captains(world, player, enemy, &data);
        }
        if letters {
            marque(world, player, enemy, &data);
        }
    }))
    .await?;
    // The council of the study (fixed traits), so a test that wears a seat
    // down does not depend on drawn traits.
    if scenario == "angreifen" {
        Box::pin(super::politics::seed("flut-leer", seed)).await?;
    }
    Ok(())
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

    #[test]
    fn the_captains_and_the_letters_of_the_scenarios() {
        let data = data().unwrap();
        let mut world = staged(false);
        captains(&mut world, PlayerId(1), PlayerId(2), &data);
        assert_eq!(world.navy.engaged(PlayerId(1)), 2);
        assert_eq!(world.navy.engaged(PlayerId(2)), 1);
        let led = world.navy.captains[&0].contract.clone().unwrap();
        assert_eq!(world.navy.fleets[&led.fleet].name, "Kompanie Vask Orrin");
        assert!(world.navy.captains[&0].ships.is_empty());
        let mut world = staged(false);
        marque(&mut world, PlayerId(1), PlayerId(2), &data);
        let names: Vec<&str> = world.trade.areas.values().map(|area| area.name.as_str()).collect();
        assert_eq!(names, ["Aschennest", "Rostgürtel"]);
        assert_eq!(world.trade.routes.len(), 1);
        let letter = world.navy.marques.values().next().unwrap();
        assert_eq!(
            (letter.issuer, letter.target, letter.taken),
            (PlayerId(2), PlayerId(1), 840)
        );
        let settings = Settings::defaults();
        let rules = polis_core::fleets::design::Rules {
            settings: &settings,
            moment: world.settled,
        };
        assert!(polis_core::fleets::marque::fair_target(
            &world.universe,
            rules,
            PlayerId(1),
            PlayerId(2)
        ));
    }
}
