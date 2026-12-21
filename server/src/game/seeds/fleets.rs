//! The scenarios of the fleets: the realm of the study (Aurelia, Kestrel,
//! Nox) with its fleets and commanders, the draft „Stachelschwein“, and the
//! enemy Haus Kaltmark on its world 1:29:7. The data are test data in
//! `server/seeds/fleets.json`, not numbers of the game.

use std::collections::BTreeMap;

use laravel::time::SignedDuration;
use polis_core::fleets::battle::Focus;
use polis_core::fleets::design::{Design, Hull, Parts};
use polis_core::fleets::ledger::{Ledger, Line, Round, Side, Summary};
use polis_core::fleets::{
    Battle, Commander, Fleet, Flight, Losses, Mission, Model, Navy, Ring, Sighting, Stance, Task,
};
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
    "schlachtbuch",
];

/// The scenarios with a running battle at the world of an ally.
const IN_BATTLE: &[&str] = &["schlacht-karte", "schlacht-befehl", "schlachtbuch"];

/// The scenarios in which the battle is fought to its end.
const FOUGHT: &[&str] = &["schlachtbuch"];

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
    /// The ships it lost in the whole battle, from its first design.
    lost: i64,
    /// Of those, the ships it lost in the last round.
    last_lost: i64,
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
    let mut fought = Vec::new();
    for (owner, fighter, side) in [
        (enemy, &spec.attacker, Side::Attacker),
        (ally, &spec.ally_fleet, Side::Defender),
        (player, &spec.own_fleet, Side::Defender),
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
        fought.push((side, fleet, fighter));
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
            ledger: ledger(&world.navy, rules, &fought, lances, spec.round),
        },
    );
}

/// The lines of one fleet: its designs at the start of a stretch of
/// `rounds` rounds, in which its first design lost `gone.1` of the `gone.0`
/// ships it lacks now. Damage and
/// shields follow from the designs, the structure damage from the losses.
fn fleet_lines(
    navy: &Navy,
    rules: polis_core::fleets::design::Rules<'_>,
    side: Side,
    fleet: u32,
    gone: (i64, i64),
    rounds: i64,
) -> Vec<Line> {
    let Some(found) = navy.fleets.get(&fleet) else {
        return Vec::new();
    };
    found
        .ships
        .iter()
        .enumerate()
        .map(|(index, (model, many))| {
            let (before, lost) = if index == 0 { gone } else { (0, 0) };
            let ships = many + before;
            let stats = navy.stats(*model, rules);
            let dealt = ships * stats.attack * rounds;
            Line {
                side,
                fleet,
                model: Some(*model),
                ships,
                dealt,
                absorbed: (ships * stats.shield * rounds).min(dealt),
                taken: lost * stats.structure,
                lost,
            }
        })
        .collect()
}

/// The ledger of the running battle: the rounds before the last one as one
/// summary, the last round in detail; the ships lost add up to
/// [`Battle::lost`].
fn ledger(
    navy: &Navy,
    rules: polis_core::fleets::design::Rules<'_>,
    fought: &[(Side, u32, &FighterSpec)],
    lances: i64,
    round: i64,
) -> Ledger {
    let ring = |rounds: i64| Line {
        side: Side::Defender,
        fleet: 0,
        model: None,
        ships: lances,
        dealt: lances * rules.value(polis_core::Param::FleetsRingLanceDamage) * rounds,
        absorbed: 0,
        taken: 0,
        lost: 0,
    };
    let mut earlier = vec![ring(round - 1)];
    let mut last = vec![ring(1)];
    for (side, fleet, fighter) in fought {
        earlier.extend(fleet_lines(
            navy,
            rules,
            *side,
            *fleet,
            (fighter.lost, fighter.lost - fighter.last_lost),
            round - 1,
        ));
        last.extend(fleet_lines(
            navy,
            rules,
            *side,
            *fleet,
            (fighter.last_lost, fighter.last_lost),
            1,
        ));
    }
    Ledger {
        earlier: Some(Summary {
            first: 1,
            last: round - 1,
            lines: earlier,
            retreats: Vec::new(),
        }),
        rounds: vec![Round {
            number: round,
            lines: last,
            orders: BTreeMap::new(),
            retreats: Vec::new(),
        }],
    }
}

/// Starts the battle afresh, the attacker fighting to the bitter end, and
/// fights it to its end by `moment`: the report and its ledger are the
/// rounds as the rules play them.
fn fight_out(world: &mut World, settings: &polis_core::Settings, moment: GameMs, attacker: PlayerId) {
    let rules = polis_core::fleets::design::Rules { settings, moment };
    let Some(id) = world.navy.battles.keys().next().copied() else {
        return;
    };
    let sizes: BTreeMap<u32, i64> = world
        .navy
        .fleets
        .iter()
        .filter(|(_, fleet)| fleet.task == Task::Battle(id))
        .map(|(fleet, found)| (*fleet, found.size()))
        .collect();
    let rounds = rules.value(polis_core::Param::FleetsBattleRounds);
    let span = (rounds - 1) * rules.value(polis_core::Param::FleetsBattleRoundMs);
    let Some(fight) = world.navy.battles.get_mut(&id) else {
        return;
    };
    fight.round = 0;
    fight.lost = Losses::default();
    fight.start = sizes;
    fight.begun = GameMs(moment.0 - span);
    fight.next = fight.begun;
    fight.orders.insert(
        attacker,
        polis_core::fleets::orders::Sheet {
            from: 1,
            hold: true,
            ..polis_core::fleets::orders::Sheet::default()
        },
    );
    world.advance(settings, moment);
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
    let player = seed.player;
    let attacked = UNDER_ATTACK.contains(&scenario);
    let ended = FOUGHT.contains(&scenario);
    Box::pin(seed.edit_with(move |world, settings, moment| {
        stage(world, player, enemy, &data, attacked);
        if let Some(ally) = ally {
            battle(world, player, enemy, ally, &data);
            if ended {
                fight_out(world, settings, moment, enemy);
            }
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
}
