//! The scenarios of the jump gates and of Ordal: gates near the realm of the
//! study in the state of each scenario. The data is in
//! `server/seeds/gates.json`, test data and not numbers of the game.

use std::collections::BTreeMap;

use polis_core::gates::{Gate, GateId, Span, Stage, drift, guild, milli};
use polis_core::ordal::Holder;
use polis_core::universe::{PER_MILLE, SystemRef};
use polis_core::{GameMs, Param, PlayerId, Settings, World};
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
    "kopplung-z54",
    "kopplung-aufstand-siegt",
    "kopplung-z57",
    "kopplung-strom",
    "kopplung-z59",
    "kopplung-z61",
    "kopplung-z62",
    "kopplung-z63-tyrannei",
    "kopplung-z63-volk",
    "kopplung-z65",
    "kopplung-z66",
    "kopplung-z67",
    "kopplung-z68",
    "kopplung-z69",
    "kopplung-z70",
    "kopplung-z71",
    "kopplung-streik",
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
    /// Whether the guild locked it.
    #[serde(default)]
    pub locked: bool,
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
    /// The contract price with the main guild (Adamant a unit).
    #[serde(default)]
    pub contract: Option<i64>,
    /// `bund`: Ordal belongs to the Schürferbund (the sixth house arises).
    #[serde(default)]
    pub holder: Option<String>,
    /// The contract has lain under the fair price for so many days.
    #[serde(default)]
    pub contract_since_days: Option<i64>,
    /// The miners have risen this many days ago.
    #[serde(default)]
    pub rising_days_ago: Option<i64>,
}

/// A system moved beside the first bridge of a scenario.
#[derive(Clone, Debug, Deserialize)]
pub struct ExitSpec {
    /// The system to move, `g:s`.
    pub system: String,
    /// Its distance from the bridge as a share (‰) of the exit limit.
    pub share_of_limit: i64,
}

/// The members of the main guild in a scenario.
#[derive(Clone, Debug, Deserialize)]
pub struct StrikeSpec {
    /// How many members the guild has.
    pub members: i64,
}

/// A stream of dark matter in a scenario.
#[derive(Clone, Debug, Deserialize)]
pub struct StreamSpec {
    /// The two galaxies as `a-b`.
    pub between: String,
    /// The dark matter left in units.
    pub matter: i64,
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
    /// The mood of the capital (study points).
    #[serde(default)]
    pub capital_mood: Option<i64>,
    /// The form of rule of the capital: `tyrannei` or `volksherrschaft`.
    #[serde(default)]
    pub capital_form: Option<String>,
    /// Houses the realm knows, by code, with their standing.
    #[serde(default)]
    pub houses: BTreeMap<String, i64>,
    /// A system placed at a share of the exit limit from the first bridge.
    #[serde(default)]
    pub exit_target: Option<ExitSpec>,
    /// Members of the main guild with a living career (they may strike).
    #[serde(default)]
    pub strike_members: Option<StrikeSpec>,
    /// The streams of dark matter left in the scenario.
    #[serde(default)]
    pub streams: Vec<StreamSpec>,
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

/// Ordal as a scenario names it.
fn furnish_ordal(world: &mut World, player: PlayerId, spec: &OrdalSpec) {
    let moment = world.settled;
    if spec.player_holds {
        world.ordal.holder = Holder::Realm(player);
    }
    if spec.stock > 0 {
        world.ordal.stock.insert(player, milli(spec.stock));
    }
    if let Some(unrest) = spec.unrest {
        world.ordal.unrest = milli(unrest);
    }
    if spec.holder.as_deref() == Some("bund") {
        world.ordal.holder = Holder::Bund;
        polis_core::houses::arise_bund(world, &Settings::defaults(), moment);
    }
    world.ordal.contract = spec.contract.or(world.ordal.contract);
    if let Some(days) = spec.contract_since_days {
        // the pulses fall on whole days from the seed, so the weeks count exactly
        world.gates.pulsed = moment;
        world.ordal.underpaid = Some(GameMs(
            moment.0 - days * Settings::defaults().value(Param::GatesPulseMs, moment),
        ));
    }
    if let Some(days) = spec.rising_days_ago {
        world.ordal.rising = Some(GameMs(
            moment.0 - days * Settings::defaults().value(Param::GatesPulseMs, moment),
        ));
    }
}

/// The capital's mood and form of rule and the houses a scenario names.
fn furnish_realm(world: &mut World, player: PlayerId, stage: &Scene) {
    let settings = Settings::defaults();
    let moment = world.settled;
    if let Some(capital) = world.players.get(&player).and_then(|seat| seat.capital) {
        let form = match stage.capital_form.as_deref() {
            Some("tyrannei") => Some(polis_core::politics::Form::Tyranny),
            Some("volksherrschaft") => Some(polis_core::politics::Form::People),
            _ => None,
        };
        if let Some(form) = form {
            world.politics.make_mut().worlds.entry(capital).or_default().form = form;
        }
        if let Some(target) = stage.capital_mood {
            super::politics::tune(world, &settings, moment, capital, target);
        }
    }
    for (code, standing) in &stage.houses {
        let Some(house) = polis_core::houses::HouseId::from_code(code) else {
            continue;
        };
        if let Some(realm) = world.houses.realms.get_mut(&player) {
            let mut relation = super::houses::relation(moment, polis_core::houses::Stance::Rival, *standing, None);
            // no envoys during the scenario: only the deeds of the test move the standing
            relation.last_plea = GameMs(moment.0 + i64::from(i32::MAX));
            realm.houses.insert(house, relation);
        }
    }
    world.houses.quiet.forget();
}

/// Fills the main guild up to `members` members, the holder of Ordal and
/// `player` among them.
fn fill_guild(world: &mut World, player: PlayerId, members: i64) {
    let Some(main) = world.gates.guilds.get_mut(&guild::MAIN) else {
        return;
    };
    main.members.insert(player);
    let mut next = world.players.keys().next_back().map_or(1, |last| last.0 + 1);
    while i64::try_from(main.members.len()).unwrap_or(i64::MAX) < members {
        main.members.insert(PlayerId(next));
        next += 1;
    }
    let moment = world.settled;
    for member in main.members.clone() {
        world
            .gates
            .careers
            .insert(member, polis_core::gates::guild::Career { deeds: 1, last: moment });
    }
}

/// Moves the system of `spec` beside the middle of the first bridge of `stage`,
/// as far from it as the share of the exit limit says.
fn place_beside_bridge(world: &mut World, stage: &Scene, home: SystemRef, spec: &ExitSpec) {
    let Some(gate) = stage.gates.first() else { return };
    let (Some(from), Some(target), Some(moved)) = (
        resolve(world, home, &gate.from),
        resolve(world, home, &gate.target),
        resolve(world, home, &spec.system),
    ) else {
        return;
    };
    let (Some(start), Some(end)) = (world.universe.systems.get(&from), world.universe.systems.get(&target)) else {
        return;
    };
    let (east, south) = (end.east - start.east, end.south - start.south);
    let along = drift::length(east, south).max(1);
    let wanted = polis_core::gates::orders::exit_limit(world, &polis_core::Settings::defaults(), world.settled)
        * spec.share_of_limit
        / PER_MILLE;
    let middle = (
        i64::midpoint(start.east, end.east),
        i64::midpoint(start.south, end.south),
    );
    if let Some(star) = world.universe.systems.get_mut(&moved) {
        star.east = middle.0 - south * wanted / along;
        star.south = middle.1 + east * wanted / along;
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
        gate.locked = spec.locked;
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
        furnish_ordal(world, player, spec);
    }
    furnish_realm(world, player, stage);
    if let Some(spec) = &stage.exit_target {
        place_beside_bridge(world, stage, home, spec);
    }
    if let Some(strike) = &stage.strike_members {
        fill_guild(world, player, strike.members);
    }
    for spec in &stage.streams {
        let Some((first, second)) = spec.between.split_once('-') else {
            continue;
        };
        let (Ok(first), Ok(second)) = (first.parse::<u32>(), second.parse::<u32>()) else {
            continue;
        };
        for stream in &mut world.gates.streams {
            if (stream.first, stream.second) == (first, second) {
                stream.matter = milli(spec.matter);
            }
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
    seed.edit_with(move |world, settings, moment| {
        *world = world.as_of(settings, moment);
        furnish(world, player, &stage);
    })
    .await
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
    fn the_strike_scenario_ends_in_a_strike_after_a_day() {
        let mut world = staged("kopplung-streik");
        assert_eq!(world.gates.guilds[&guild::MAIN].members.len(), 4);
        assert!(world.ordal.underpaid.is_some());
        let settings = Settings::defaults();
        let later = GameMs(world.settled.0 + settings.value(Param::GatesPulseMs, world.settled));
        world.advance(&settings, later);
        assert!(
            world.gates.strike.is_some(),
            "{:?} {:?}",
            world.ordal.underpaid,
            world.ordal.contract
        );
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
