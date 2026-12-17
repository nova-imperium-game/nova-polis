//! The scenarios of scouting and espionage (okf/features/intel.md): the
//! realm of the study, a foreign realm „Kaltmark“ with the world Eisenfall,
//! an old Auspex report on it, a probe of „Nyx“ caught at Nox, a system in
//! the fog and the trace map with one own and one held-back trace. The
//! situations are test data in `server/seeds/intel.json`.

use std::collections::BTreeMap;

use polis_core::intel::{Finding, Report};
use polis_core::universe::{Facility, Good, PlanetKind};
use polis_core::{Command, GameMs, Place, Planet, PlayerId, SystemRef, World};
use serde::Deserialize;

use super::Seed;
use super::universe::{furnish, worlds};

/// The scenarios of scouting.
pub const SCENARIOS: &[&str] = &[
    "ausspaehen",
    "bericht-lesen",
    "erkunden",
    "grenze-des-bekannten",
    "schieber-berichte",
    "spur-eintragen",
];

const DATA: &str = include_str!("../../../seeds/intel.json");

/// The foreign world of the scenarios.
#[derive(Clone, Debug, Deserialize)]
pub struct Target {
    /// Where it lies.
    pub place: Place,
    /// The name.
    pub name: String,
    /// The kind.
    pub kind: PlanetKind,
    /// The workshop slots.
    pub slots: i64,
    /// The stock.
    pub stock: BTreeMap<Good, i64>,
    /// The buildings.
    pub facilities: BTreeMap<Facility, i64>,
}

/// The situations of the scenarios.
#[derive(Clone, Debug, Deserialize)]
pub struct Data {
    /// The scenario of the worlds whose realm Lea holds.
    pub realm: String,
    /// The name of the foreign realm.
    pub foe: String,
    /// The name of the realm whose probe was caught.
    pub intruder: String,
    /// The foreign world.
    pub target: Target,
    /// How old the report on it is.
    pub report_age_ms: i64,
    /// How long ago the probe was caught.
    pub caught_age_ms: i64,
    /// The own world where it was caught.
    pub caught_world: String,
    /// The system that lies in the fog.
    pub fog_system: SystemRef,
    /// The trace Lea found and did not share.
    pub found_trace: String,
    /// The trace the other realm holds back.
    pub held_trace: String,
}

/// The situations.
///
/// # Errors
///
/// Fails when the data file does not read.
pub fn data() -> laravel::Result<Data> {
    Ok(serde_json::from_str(DATA)?)
}

/// Puts `data`'s foreign world into the universe for `owner`, known to `player`.
pub fn place_target(world: &mut World, data: &Data, owner: PlayerId, player: PlayerId) {
    let spec = &data.target;
    let planet = world
        .universe
        .planets
        .entry(spec.place)
        .or_insert_with(|| Planet::unclaimed(spec.name.clone(), spec.kind, 0, spec.slots));
    planet.name.clone_from(&spec.name);
    planet.kind = spec.kind;
    planet.slots = spec.slots;
    planet.stock.clone_from(&spec.stock);
    planet.facilities.clone_from(&spec.facilities);
    world.universe.grant(spec.place, Some(owner));
    world.universe.reveal(player, spec.place.system_ref());
}

/// Files a report for `owner` taken `elapsed` ms before the world's time.
pub fn file_old(world: &mut World, owner: PlayerId, elapsed: i64, finding: Finding) {
    let taken = GameMs(world.settled.0 - elapsed);
    world.intel.last_id += 1;
    let id = world.intel.last_id;
    world.intel.reports.push(Report {
        id,
        owner,
        taken,
        finding,
    });
}

/// The true report on the foreign world.
#[must_use]
pub fn spied(world: &World, data: &Data) -> Finding {
    let planet = &world.universe.planets[&data.target.place];
    Finding::Spied {
        world: data.target.place,
        holder: planet.owner,
        stock: planet.stock.clone(),
        facilities: planet.facilities.clone(),
        workshops: 0,
        genuine: true,
    }
}

/// Builds the situation of `scenario` in `world`; `other` is the seat of the
/// second realm.
///
/// # Errors
///
/// Fails when the worlds of the realm do not read or lack the world Nox.
pub fn situation(world: &mut World, scenario: &str, data: &Data, other: PlayerId) -> laravel::Result<()> {
    let lea_seat = PlayerId(1);
    furnish(world, lea_seat, &worlds(&data.realm)?);
    match scenario {
        "ausspaehen" | "bericht-lesen" => {
            place_target(world, data, other, lea_seat);
            let finding = spied(world, data);
            file_old(world, lea_seat, data.report_age_ms, finding);
        }
        "schieber-berichte" => {
            let nox_world = world
                .universe
                .worlds_of(lea_seat)
                .find(|(_, planet)| planet.name == data.caught_world)
                .map(|(place, _)| *place)
                .ok_or_else(|| laravel::Error::msg("no world to catch at"))?;
            file_old(
                world,
                lea_seat,
                data.caught_age_ms,
                Finding::Caught {
                    world: nox_world,
                    intruder: other,
                    deceived: false,
                },
            );
        }
        // the realm alone: the border lies on its nearest unknown system
        "grenze-des-bekannten" => {}
        "erkunden" => {
            if let Some(known) = world.universe.knowledge.get_mut(&lea_seat) {
                known.remove(&data.fog_system);
            }
            if let Some(sighted) = world.intel.sightings.get_mut(&lea_seat) {
                sighted.remove(&data.fog_system);
            }
        }
        _ => {
            let systems: Vec<SystemRef> = world.universe.systems.keys().copied().collect();
            world
                .intel
                .traces
                .place(&systems, &mut polis_core::rng::Rng::new(other.0.into()));
            world.intel.traces.appeared = Some(world.settled);
            world
                .intel
                .traces
                .found
                .insert(data.found_trace.clone(), vec![lea_seat]);
            world.intel.traces.found.insert(data.held_trace.clone(), vec![other]);
        }
    }
    Ok(())
}

/// Seeds `scenario`.
///
/// # Errors
///
/// Fails when the data or the store does.
pub async fn seed(scenario: &str, seed: &Seed) -> laravel::Result<()> {
    let data = data()?;
    let name = if scenario == "ausspaehen" || scenario == "bericht-lesen" {
        data.foe.clone()
    } else {
        data.intruder.clone()
    };
    seed.play(Command::Join { name })
        .await?
        .map_err(|refusal| laravel::Error::msg(refusal.to_string()))?;
    let scenario = scenario.to_owned();
    let mut outcome = Ok(());
    seed.edit(|world| {
        let other = world.players.keys().next_back().copied().unwrap_or(PlayerId(1));
        outcome = situation(world, &scenario, &data, other);
    })
    .await?;
    outcome?;
    // The council of the study (fixed traits), so a test that wears a seat
    // down does not depend on drawn traits.
    if scenario == "bericht-lesen" {
        Box::pin(super::politics::seed("flut-leer", seed)).await?;
    }
    Ok(())
}
