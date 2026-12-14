//! The scenarios of the jump gates and of Ordal: gates near the realm of the
//! study in the state of each scenario. The data is in
//! `server/seeds/gates.json`, test data and not numbers of the game.

use std::collections::BTreeMap;

use polis_core::gates::{Gate, GateId, Span, Stage, drift, guild, milli};
use polis_core::ordal::Holder;
use polis_core::universe::SystemRef;
use polis_core::{GameMs, PlayerId, World};
use serde::Deserialize;

use super::Seed;

/// The scenarios of the gates and of Ordal.
pub const SCENARIOS: &[&str] = &[
    "tor-auftrag",
    "tor-sprung",
    "tor-wartung",
    "tor-verschleiss",
    "weg-zwischen-galaxien",
    "ordal",
    "ordal-preis",
];

const DATA: &str = include_str!("../../../seeds/gates.json");

/// A gate of a scenario.
#[derive(Clone, Debug, Deserialize)]
pub struct GateSpec {
    /// `home` (the capital's system) or `g:s`.
    pub from: String,
    /// `near` (the nearest system of the home galaxy), `home` or `g:s`.
    pub target: String,
    /// `inner` or `bridge`; by default from the galaxies.
    #[serde(default)]
    pub span: Option<String>,
    /// The condition of each side in points.
    pub condition: Vec<i64>,
    /// The freight of the last week from each side, in tonnes.
    #[serde(default)]
    pub freight: Vec<i64>,
    /// Whether it is a wreck.
    #[serde(default)]
    pub wreck: bool,
    /// Overdue for so long, in ms of game time.
    #[serde(default)]
    pub overdue_ms: Option<i64>,
}

/// Ordal in a scenario.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct OrdalSpec {
    /// Whether the player of the scenario holds it.
    #[serde(default)]
    pub player_holds: bool,
    /// The player's Richtquarz in units.
    #[serde(default)]
    pub stock: i64,
    /// The unrest in points.
    #[serde(default)]
    pub unrest: Option<i64>,
}

/// One scenario.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Scene {
    /// The gates to add.
    #[serde(default)]
    pub gates: Vec<GateSpec>,
    /// Whether the bridges of the start go.
    #[serde(default)]
    pub replace_bridges: bool,
    /// Dark matter of the main guild in units.
    #[serde(default)]
    pub guild_matter: Option<i64>,
    /// Richtquarz of the main guild in units.
    #[serde(default)]
    pub guild_quartz: Option<i64>,
    /// Ordal.
    #[serde(default)]
    pub ordal: Option<OrdalSpec>,
    /// Adamant on the capital of the player.
    #[serde(default)]
    pub adamant: Option<i64>,
}

/// The data of `scenario`.
///
/// # Errors
///
/// Fails when the data file does not read or lacks the scenario.
pub fn stage_of(scenario: &str) -> laravel::Result<Scene> {
    let mut scenarios: BTreeMap<String, serde_json::Value> = serde_json::from_str(DATA)?;
    let entry = scenarios
        .remove(scenario)
        .ok_or_else(|| laravel::Error::msg(format!("no gates for {scenario}")))?;
    Ok(serde_json::from_value(entry)?)
}

fn nearest(world: &World, home: SystemRef) -> Option<SystemRef> {
    let star = world.universe.systems.get(&home)?;
    world
        .universe
        .systems
        .iter()
        .filter(|(system, _)| system.galaxy == home.galaxy && **system != home)
        .min_by_key(|(_, other)| drift::length(other.east - star.east, other.south - star.south))
        .map(|(system, _)| *system)
}

fn resolve(world: &World, home: SystemRef, text: &str) -> Option<SystemRef> {
    match text {
        "home" => Some(home),
        "near" => nearest(world, home),
        other => other.parse().ok(),
    }
}

/// Puts `stage` into `world` for `player`.
pub fn furnish(world: &mut World, player: PlayerId, stage: &Scene) {
    let Some(home) = world
        .players
        .get(&player)
        .and_then(|seat| seat.capital)
        .map(polis_core::Place::system_ref)
    else {
        return;
    };
    let moment = world.settled;
    let full = world.gates.gates.values().map(Gate::weakest).max().unwrap_or_default();
    if stage.replace_bridges {
        world.gates.gates.retain(|_, gate| gate.span == Span::Inner);
    }
    for spec in &stage.gates {
        let (Some(from), Some(target)) = (resolve(world, home, &spec.from), resolve(world, home, &spec.target)) else {
            continue;
        };
        if let Some(old) = world.gates.between(from, target) {
            world.gates.gates.remove(&old);
        }
        let span = match spec.span.as_deref() {
            Some("bridge") => Span::Bridge,
            Some(_) => Span::Inner,
            None if from.galaxy == target.galaxy => Span::Inner,
            None => Span::Bridge,
        };
        let mut gate = Gate::new(from, target, span, full, moment);
        for (side, condition) in gate.sides.iter_mut().zip(&spec.condition) {
            side.condition = milli(*condition);
        }
        for (side, freight) in gate.sides.iter_mut().zip(&spec.freight) {
            side.recent = vec![*freight];
        }
        if spec.wreck {
            gate.stage = Stage::Wreck;
        }
        gate.overdue = spec.overdue_ms.map(|overdue_for| GameMs(moment.0 - overdue_for));
        if let Some(overdue_for) = spec.overdue_ms {
            gate.fed_at = GameMs(moment.0 - overdue_for);
        }
        let id: GateId = world.gates.next_id();
        world.gates.gates.insert(id, gate);
    }
    if let Some(main) = world.gates.guilds.get_mut(&guild::MAIN) {
        if let Some(matter) = stage.guild_matter {
            main.matter = milli(matter);
        }
        if let Some(quartz) = stage.guild_quartz {
            main.quartz = milli(quartz);
        }
    }
    if let Some(amount) = stage.adamant
        && let Some(capital) = world.players.get(&player).and_then(|seat| seat.capital)
        && let Some(planet) = world.universe.planets.get_mut(&capital)
    {
        planet.stock.insert(polis_core::universe::Good::Adamant, amount);
    }
    if let Some(spec) = &stage.ordal {
        if spec.player_holds {
            world.ordal.holder = Holder::Realm(player);
        }
        if spec.stock > 0 {
            world.ordal.stock.insert(player, milli(spec.stock));
        }
        if let Some(unrest) = spec.unrest {
            world.ordal.unrest = milli(unrest);
        }
    }
}

/// Seeds `scenario`.
///
/// # Errors
///
/// Fails when the data or the store does.
pub async fn seed(scenario: &str, seed: &Seed) -> laravel::Result<()> {
    let stage = stage_of(scenario)?;
    let player = seed.player;
    seed.edit(move |world| furnish(world, player, &stage)).await
}

#[cfg(test)]
pub(crate) mod tests {
    use polis_core::gates::{GateId, Span, Stage};
    use polis_core::ordal::Holder;
    use polis_core::universe::Good;
    use polis_core::{Command, GameMs, Settings};

    use super::*;

    pub fn staged(scenario: &str) -> World {
        let mut world = World::default();
        for name in ["Lea", "Tom"] {
            world
                .apply(
                    &Settings::defaults(),
                    GameMs(0),
                    &Command::Join { name: name.to_owned() },
                )
                .unwrap();
        }
        furnish(&mut world, PlayerId(1), &stage_of(scenario).unwrap());
        world
    }

    fn home(world: &World) -> SystemRef {
        world.players[&PlayerId(1)].capital.unwrap().system_ref()
    }

    #[test]
    fn every_scenario_has_its_data() {
        for scenario in SCENARIOS {
            assert!(stage_of(scenario).is_ok(), "{scenario}");
        }
        assert!(stage_of("gibt-es-nicht").is_err());
    }

    #[test]
    fn the_gates_start_at_home() {
        let world = staged("tor-sprung");
        let home = home(&world);
        let id = world.gates.between(home, "1:40".parse().unwrap()).unwrap();
        let gate = &world.gates.gates[&id];
        assert_eq!(gate.side(home).unwrap().condition, 92_000);
        assert_eq!(gate.side(home).unwrap().recent, vec![4200]);
        assert_eq!(gate.stage, Stage::Open);
        let world = staged("tor-auftrag");
        let near = nearest(&world, home).unwrap();
        assert_eq!(near.galaxy, home.galaxy);
        assert!(world.gates.between(home, near).is_some());
        let wreck = world
            .gates
            .gates
            .values()
            .find(|gate| gate.stage == Stage::Wreck)
            .unwrap();
        assert!(wreck.touches(home));
        assert_eq!(
            world.universe.planets[&world.players[&PlayerId(1)].capital.unwrap()].stock_of(Good::Adamant),
            300_000
        );
    }

    #[test]
    fn an_overdue_gate_and_a_guild_without_dark_matter() {
        let world = staged("tor-wartung");
        let id = world.gates.between(home(&world), "1:39".parse().unwrap()).unwrap();
        let gate = &world.gates.gates[&id];
        assert_eq!(gate.overdue, Some(GameMs(-172_800_000)));
        assert_eq!(gate.fed_at, GameMs(-172_800_000));
        assert_eq!(world.gates.main_guild().unwrap().matter, 0);
    }

    #[test]
    fn the_worn_bridge_replaces_the_bridges_of_the_start() {
        let world = staged("tor-verschleiss");
        let bridges: Vec<(GateId, &polis_core::gates::Gate)> = world
            .gates
            .gates
            .iter()
            .filter(|(_, gate)| gate.span == Span::Bridge)
            .map(|(id, gate)| (*id, gate))
            .collect();
        assert_eq!(bridges.len(), 1);
        let side = bridges[0].1.side("1:27".parse().unwrap()).unwrap();
        assert_eq!((side.condition, side.week_freight()), (52_000, 35_000));
        assert_eq!(world.gates.main_guild().unwrap().quartz, 0);
    }

    #[test]
    fn ordal_is_free_or_held_by_lea() {
        let world = staged("ordal");
        assert_eq!(world.ordal.holder, Holder::Free);
        assert_eq!(world.ordal.unrest, 42_000);
        let world = staged("ordal-preis");
        assert_eq!(world.ordal.holder, Holder::Realm(PlayerId(1)));
        assert_eq!(world.ordal.stock[&PlayerId(1)], 14_000);
        let before = staged("weg-zwischen-galaxien");
        assert_eq!(before.ordal.unrest, 30_000, "nothing changed");
    }

    #[test]
    fn a_seat_without_a_capital_gets_nothing() {
        let mut world = World::default();
        furnish(&mut world, PlayerId(1), &stage_of("tor-sprung").unwrap());
        assert!(world.gates.gates.is_empty());
        let world = staged("tor-sprung");
        assert_eq!(resolve(&world, home(&world), "nirgends"), None);
        assert_eq!(resolve(&world, home(&world), "home"), Some(home(&world)));
    }
}
