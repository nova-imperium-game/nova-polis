// The couplings of trade and pirates with influence, relations and the
// guild (studie-v3/metrik/zusammenspiel.js Z01–Z07, issue #220, „Geklärt“).
// Written first: RaidNest, the regard of realms and their numbers are not
// built yet, so this module does not compile until they are.
//
// The API these tests expect:
// * `TradeCommand::RaidNest { player, area }` (system Pirates) with the event
//   `TradeEvent::NestRaided { player, area, patron }`; refused with
//   `Refusal::UnknownArea` and `Refusal::FewFighters { needed, have }`;
// * `trade::regard(world, settings, moment, holder, subject)`: how `holder`
//   regards `subject`, 0–100, from `trade.regard_start`;
// * the numbers `trade.regard_start` (`Param::TradeRegardStart`),
//   `trade.raid_patron_regard` (`Param::TradeRaidPatronRegard`, how far the
//   regard of the patron falls) and `trade.raid_guild_standing`
//   (`Param::TradeRaidGuildStanding`, how far the standing with the main
//   guild of the gates rises);
// * every own route to a world is a corridor of influence (`Lane::Trade`)
//   from the system it loads at to its target system, derived from
//   `World.trade.routes` and not stored in `World.influence.corridors`;
// * since #797 only fighters of fleets within `trade.raid_range` of the
//   nest count (tests/raid.rs); every fleet here stands within it.

#[cfg(test)]
use std::collections::BTreeMap;

use polis_config::{GameMs, Param, Settings};

use super::{KALT, LEA, open, place, play, sample};
use crate::fleets::battle::Focus;
use crate::fleets::design::Hull;
use crate::fleets::{Fleet, Mission, Model, Stance, Task};
use crate::gates::guild::{self, MAIN};
use crate::influence::{self, Holder};
use crate::trade::routes::route_risk;
use crate::trade::{PirateArea, Terms, TradeCommand, TradeEvent, regard};
use crate::universe::{Good, SystemRef};
use crate::world::{EventKind, PlayerId, Refusal, World};

const NOW: GameMs = GameMs(0);
/// The power that holds a share in the market of Eisenfall (1:3).
const KARTELL: &str = "Kartell";
/// Its share, as Kaltmark's in the study (jsZ48).
const KARTELL_SHARE: i64 = 44;

fn system(number: u32) -> SystemRef {
    place(number).system_ref()
}

/// The sample of trade with the guilds of the gates and the route Aurelia
/// (1:1) → Eisenfall (1:3) through Kaltmark's Aschennest on 1:2.
fn with_route() -> (World, Settings, u32) {
    let (mut world, settings) = sample();
    world.gates.guilds = guild::founding(&settings, NOW);
    let route = open(&mut world, &settings, 1, 3, Good::Promethium);
    (world, settings, route)
}

/// As [`with_route`], but the market of Eisenfall is held by Lea's route
/// and the Kartell alone: Kaltmark sits on Ferne (1:4), far off.
fn contested_market() -> (World, Settings, u32) {
    let (mut world, settings, route) = with_route();
    world.players.get_mut(&KALT).unwrap().capital = Some(place(4));
    world
        .influence
        .powers
        .entry(system(3))
        .or_default()
        .insert(KARTELL.to_owned(), KARTELL_SHARE);
    (world, settings, route)
}

fn escort(world: &mut World, settings: &Settings, route: u32) {
    play(
        world,
        settings,
        0,
        TradeCommand::Escort {
            player: LEA,
            route,
            active: true,
        },
    )
    .unwrap();
}

fn raid(world: &mut World, settings: &Settings, area: u32) -> Result<Vec<crate::Event>, Refusal> {
    play(world, settings, 0, TradeCommand::RaidNest { player: LEA, area })
}

fn fleet(world: &mut World, owner: PlayerId, ships: &[(Hull, i64)], task: Task) -> u32 {
    world.navy.add_fleet(Fleet {
        owner,
        name: "Jagdgeschwader".to_owned(),
        home: place(1),
        place: place(1),
        ships: ships
            .iter()
            .map(|(hull, count)| (Model::Standard(*hull), *count))
            .collect::<BTreeMap<_, _>>(),
        stance: Stance::default(),
        focus: Focus::default(),
        commander: None,
        task,
    })
}

fn flying() -> Task {
    Task::Flight(crate::fleets::Flight {
        target: place(3),
        mission: Mission::Station,
        depart: NOW,
        arrive: GameMs(1),
        loot: BTreeMap::new(),
    })
}

fn value(settings: &Settings, param: Param) -> i64 {
    settings.value(param, NOW)
}

fn ours(world: &World, settings: &Settings, at: u32) -> influence::Standing {
    influence::standing(world, settings, NOW, LEA, system(at))
}

fn guild_standing(world: &World, settings: &Settings) -> i64 {
    world.gates.standing(settings, NOW, MAIN, LEA)
}

/// The loss of the next trip of a route, in units of its cargo.
fn next_trip_loss(world: &mut World, settings: &Settings, route: u32) -> (i64, Option<u32>) {
    let way = 1200 * value(settings, Param::TradeTravelMsPerUnit);
    world.advance(settings, GameMs(way));
    let trip = world.trade.routes[&route].last.clone().unwrap();
    (trip.lost, trip.area)
}

#[test]
fn z01_geleit_senkt_den_verlust_im_piratengebiet() {
    let (mut world, settings, route) = with_route();
    let terms = Terms::new(&settings, NOW);
    let before = route_risk(&world, &terms, &world.trade.routes[&route]);
    assert_eq!(before, (700, Some(1)));
    escort(&mut world, &settings, route);
    let after = route_risk(&world, &terms, &world.trade.routes[&route]);
    let cut = 700 * value(&settings, Param::TradeEscortCutPermille) / 1000;
    assert_eq!(after, (700 - cut, Some(1)));
    assert!(after.0 < before.0);
    // the next trip of 4000 loses the share after the escort
    assert_eq!(
        next_trip_loss(&mut world, &settings, route),
        (4000 * (700 - cut) / 1000, Some(1))
    );
}

#[test]
fn every_own_route_to_a_world_is_a_trade_corridor_derived_from_the_routes() {
    let (mut world, settings) = sample();
    let (jump, plundered) = (
        value(&settings, Param::InfluenceLossJump),
        value(&settings, Param::InfluenceLossPlundered),
    );
    let source = value(&settings, Param::InfluenceSource);
    assert!(!influence::reach(&world, &settings, NOW, LEA).contains_key(&system(3)));
    let route = open(&mut world, &settings, 1, 3, Good::Promethium);
    assert!(world.influence.corridors.is_empty(), "no stored copy");
    let reach = |world: &World, at: u32| influence::reach(world, &settings, NOW, LEA).get(&system(at)).copied();
    assert_eq!(reach(&world, 3), Some(source - plundered), "through the Aschennest");
    // a route that passes no pirate area is a plain jump
    open(&mut world, &settings, 1, 4, Good::Adamant);
    assert_eq!(reach(&world, 4), Some(source - jump));
    // a detour flies around the area: not plundered
    play(
        &mut world,
        &settings,
        0,
        TradeCommand::Detour {
            player: LEA,
            route,
            active: true,
        },
    )
    .unwrap();
    assert_eq!(reach(&world, 3), Some(source - jump));
    // an area that takes nothing plunders nothing
    play(
        &mut world,
        &settings,
        0,
        TradeCommand::Detour {
            player: LEA,
            route,
            active: false,
        },
    )
    .unwrap();
    world.trade.areas.get_mut(&1).unwrap().pressure = 0;
    assert_eq!(reach(&world, 3), Some(source - jump));
    // the corridor is the route's own: Kaltmark gains nothing by it, and it
    // goes with the route
    assert_eq!(
        influence::reach(&world, &settings, NOW, KALT).get(&system(1)),
        None,
        "Kaltmark's influence does not flow along Lea's route"
    );
    play(
        &mut world,
        &settings,
        0,
        TradeCommand::CloseRoute { player: LEA, route },
    )
    .unwrap();
    assert_eq!(reach(&world, 3), None);
}

#[test]
fn a_route_to_a_consumer_is_no_corridor() {
    let (mut world, settings) = sample();
    crate::trade::register(
        &mut world,
        "flotte:raub",
        crate::trade::Consumer {
            owner: LEA,
            name: "Raubgeschwader".to_owned(),
            system: system(4),
            need: 1,
            store: 0,
            counted: NOW,
        },
    );
    play(
        &mut world,
        &settings,
        0,
        TradeCommand::OpenRoute {
            player: LEA,
            from: place(1),
            target: crate::trade::Target::Consumer("flotte:raub".to_owned()),
            good: Good::Promethium,
            cargo: 1000,
        },
    )
    .unwrap();
    assert!(!influence::reach(&world, &settings, NOW, LEA).contains_key(&system(4)));
}

#[test]
fn z02_geleit_hebt_den_einfluss_entlang_der_route_und_beendet_den_streit() {
    let (mut world, settings, route) = contested_market();
    let before = ours(&world, &settings, 3);
    assert_eq!(before.ours, 55, "{:?}", before.shares);
    assert!(before.contested, "the Kartell holds 44 %: {:?}", before.shares);
    escort(&mut world, &settings, route);
    let after = ours(&world, &settings, 3);
    assert_eq!(after.ours, 62, "{:?}", after.shares);
    assert!(!after.contested, "{:?}", after.shares);
    assert_eq!(after.shares[1], (Holder::Power(KARTELL.to_owned()), 38));
    assert!(world.influence.corridors.is_empty(), "derived, not stored");
}

#[test]
fn z03_geleit_verschlechtert_keine_beziehung() {
    let (mut world, settings, route) = with_route();
    let regards = |world: &World| {
        [(LEA, KALT), (KALT, LEA)].map(|(holder, subject)| regard(world, &settings, NOW, holder, subject))
    };
    let start = value(&settings, Param::TradeRegardStart);
    assert_eq!(regards(&world), [start, start]);
    let houses = world.houses.clone();
    let guilds = world.gates.guilds.clone();
    let standing = guild_standing(&world, &settings);
    escort(&mut world, &settings, route);
    assert_eq!(regards(&world), [start, start], "no regard between realms moves");
    assert_eq!(world.houses, houses, "no relation of a house moves");
    assert_eq!(world.gates.guilds, guilds, "no standing with a guild moves");
    assert_eq!(guild_standing(&world, &settings), standing);
}

#[test]
fn z05_nest_ausheben_kostet_ansehen_beim_schutzherrn_und_bringt_ansehen_bei_der_gilde() {
    let (mut world, settings, _) = with_route();
    let (start, fall, rise) = (
        value(&settings, Param::TradeRegardStart),
        value(&settings, Param::TradeRaidPatronRegard),
        value(&settings, Param::TradeRaidGuildStanding),
    );
    assert!(fall > 0 && rise > 0, "the raid moves both");
    let high = value(&settings, Param::TradeRaidFightersHigh);
    assert!(
        700 >= value(&settings, Param::TradeRaidStrongPermille),
        "the Aschennest is strong"
    );
    // one short: interceptors and hunters of a standing fleet of Lea count;
    // a flying fleet, a frigate and Kaltmark's hunters do not
    let hunters = fleet(
        &mut world,
        LEA,
        &[
            (Hull::Interceptor, high / 2),
            (Hull::Hunter, high - high / 2 - 1),
            (Hull::Frigate, 30),
        ],
        Task::Idle,
    );
    fleet(&mut world, LEA, &[(Hull::Interceptor, high)], flying());
    fleet(&mut world, KALT, &[(Hull::Hunter, high)], Task::Idle);
    let guild_before = guild_standing(&world, &settings);
    assert_eq!(
        raid(&mut world, &settings, 1),
        Err(Refusal::FewFighters {
            needed: high,
            have: high - 1
        })
    );
    assert!(world.trade.areas.contains_key(&1), "refused: the nest stays");
    assert_eq!(raid(&mut world, &settings, 99), Err(Refusal::UnknownArea));
    *world
        .navy
        .fleets
        .get_mut(&hunters)
        .unwrap()
        .ships
        .entry(Model::Standard(Hull::Hunter))
        .or_default() += 1;
    let fleets = world.navy.fleets.clone();
    let events = raid(&mut world, &settings, 1).unwrap();
    assert_eq!(
        events[0].kind,
        EventKind::Trade(TradeEvent::NestRaided {
            player: LEA,
            area: 1,
            patron: Some(KALT),
        })
    );
    assert!(!world.trade.areas.contains_key(&1), "the area is gone");
    assert_eq!(world.navy.fleets, fleets, "no ship is lost");
    assert_eq!(
        regard(&world, &settings, NOW, KALT, LEA),
        (start - fall).clamp(0, 100),
        "Kaltmark takes it ill"
    );
    assert_eq!(
        regard(&world, &settings, NOW, LEA, KALT),
        start,
        "only the patron's regard moves"
    );
    let ceiling = value(&settings, Param::GatesFull);
    assert_eq!(
        guild_standing(&world, &settings),
        (guild_before + rise).min(ceiling),
        "the guild thanks it"
    );
    assert_eq!(
        world.gates.standing(&settings, NOW, MAIN, KALT),
        value(&settings, Param::GatesStandingStart)
    );
    assert_eq!(
        TradeCommand::RaidNest { player: LEA, area: 1 }.system(),
        crate::System::Pirates
    );
}

#[test]
fn a_free_nest_costs_no_regard_and_a_weak_one_needs_fewer_fighters() {
    let (mut world, settings, _) = with_route();
    let strong = value(&settings, Param::TradeRaidStrongPermille);
    let (low, high) = (
        value(&settings, Param::TradeRaidFightersLow),
        value(&settings, Param::TradeRaidFightersHigh),
    );
    assert!(low < high);
    world.trade.areas.insert(
        2,
        PirateArea {
            name: "Glutriff".to_owned(),
            centre: system(4),
            radius: 100,
            pressure: strong - 1,
            patron: None,
        },
    );
    world.trade.areas.insert(
        3,
        PirateArea {
            name: "Rußbank".to_owned(),
            centre: system(4),
            radius: 100,
            pressure: strong,
            patron: None,
        },
    );
    // both nests sit on Ferne (1:4), beyond the range of a raid from
    // Aurelia (1:1): the hunters stand on Ferne (#797)
    let hunters = fleet(&mut world, LEA, &[(Hull::Hunter, low)], Task::Idle);
    world.navy.fleets.get_mut(&hunters).unwrap().place = place(4);
    assert_eq!(
        raid(&mut world, &settings, 3),
        Err(Refusal::FewFighters {
            needed: high,
            have: low
        }),
        "strong from trade.raid_strong_permille on"
    );
    let start = value(&settings, Param::TradeRegardStart);
    let guild_before = guild_standing(&world, &settings);
    let events = raid(&mut world, &settings, 2).unwrap();
    assert_eq!(
        events[0].kind,
        EventKind::Trade(TradeEvent::NestRaided {
            player: LEA,
            area: 2,
            patron: None,
        })
    );
    assert!(!world.trade.areas.contains_key(&2));
    assert!(world.trade.areas.contains_key(&1) && world.trade.areas.contains_key(&3));
    assert_eq!(
        [
            regard(&world, &settings, NOW, KALT, LEA),
            regard(&world, &settings, NOW, LEA, KALT)
        ],
        [start, start],
        "without a patron nobody takes it ill"
    );
    assert_eq!(
        guild_standing(&world, &settings),
        guild_before + value(&settings, Param::TradeRaidGuildStanding)
    );
}

#[test]
fn the_regard_of_the_patron_stays_between_zero_and_a_hundred() {
    let (mut world, mut settings, _) = with_route();
    let fall = value(&settings, Param::TradeRaidPatronRegard);
    settings.change(Param::TradeRegardStart, fall - 1, NOW, false).unwrap();
    fleet(
        &mut world,
        LEA,
        &[(Hull::Hunter, value(&settings, Param::TradeRaidFightersHigh))],
        Task::Idle,
    );
    raid(&mut world, &settings, 1).unwrap();
    assert_eq!(regard(&world, &settings, NOW, KALT, LEA), 0);
    // a later start value does not lift a regard that was set
    settings.change(Param::TradeRegardStart, 100, NOW, false).unwrap();
    assert_eq!(regard(&world, &settings, NOW, KALT, LEA), 0);
    assert_eq!(regard(&world, &settings, NOW, LEA, KALT), 100);
}

#[test]
fn z06_nest_ausheben_macht_die_route_wieder_befahrbar() {
    let (mut world, settings, route) = with_route();
    let terms = Terms::new(&settings, NOW);
    assert_eq!(route_risk(&world, &terms, &world.trade.routes[&route]), (700, Some(1)));
    fleet(
        &mut world,
        LEA,
        &[(Hull::Interceptor, value(&settings, Param::TradeRaidFightersHigh))],
        Task::Idle,
    );
    raid(&mut world, &settings, 1).unwrap();
    assert_eq!(route_risk(&world, &terms, &world.trade.routes[&route]), (0, None));
    let kalt_before = super::stock(&world, 3, Good::Promethium);
    assert_eq!(next_trip_loss(&mut world, &settings, route), (0, None));
    assert_eq!(
        world.trade.routes[&route].last.as_ref().map(|trip| trip.delivered),
        Some(4000)
    );
    // no loot for the former patron on Eisenfall (the market buys the cargo)
    assert_eq!(super::stock(&world, 3, Good::Promethium), kalt_before);
}

#[test]
fn z07_nest_ausheben_laesst_den_einfluss_wieder_fliessen() {
    let (mut world, settings, _) = contested_market();
    assert_eq!(ours(&world, &settings, 3).ours, 55);
    fleet(
        &mut world,
        LEA,
        &[(Hull::Hunter, value(&settings, Param::TradeRaidFightersHigh))],
        Task::Idle,
    );
    raid(&mut world, &settings, 1).unwrap();
    let after = ours(&world, &settings, 3);
    assert_eq!(after.ours, 62, "no longer plundered: {:?}", after.shares);
    assert!(!after.contested);
}
