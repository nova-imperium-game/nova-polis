// The raid of a nest and the regard of realms (trade/raid.rs).
//
// Written first for the range and the rest of a raid (issue #797,
// „Geklärt“): this part does not compile until they are built. The API these
// tests expect:
// * `trade::raid::nest(world, area) -> Option<(i64, i64)>`: the map
//   position of the nest of a pirate area, half its radius east of the star
//   of its centre (as `trade/marks.rs` draws it); `None` for an unknown area
//   or a centre without a star;
// * `trade.raid_range` (`Param::TradeRaidRange`, map units, start 3000 as
//   `fleets.supply_range`): only fighters of idle own fleets whose system
//   star is at most this far from the nest count (distance in whole map
//   units, floored, as `trade::distance`);
// * `trade.raid_cooldown_ms` (`Param::TradeRaidCooldownMs`, start 6 h game
//   time): every fleet whose fighters counted for a raid is tired from the
//   moment of the raid until that moment plus the cooldown (rested again at
//   exactly that moment) and its fighters count for no other raid; frigates
//   alone do not raid, fleets out of range do not tire; the tiredness is
//   kept with the world (saved);
// * the refusals: `Refusal::FewFighters { needed, have }` counts the rested
//   fighters in range; `Refusal::FleetsTired { needed, have, tired }` when
//   the rested ones are too few but the tired ones in range would make up
//   the difference (waiting helps), with `tired` the fighters of tired fleets
//   in range.

use super::{HOUR, KALT, LEA, open, place, play, sample};
use crate::fleets::design::Hull;
use crate::fleets::{Fleet, Stance};
use crate::fleets::{Model, Task};
use crate::gates::guild;
use crate::trade::raid::{FULL, fighters, nest, regard};
use crate::trade::{PirateArea, Trade};
use crate::trade::{TradeCommand, TradeEvent};
use crate::universe::{Place, StarSystem, SystemRef};
use crate::world::EventKind;
use crate::world::{PlayerId, Refusal, World};
#[cfg(test)]
use polis_config::{GameMs, Param, Settings};

const NOW: GameMs = GameMs(0);

fn station(world: &mut World, owner: PlayerId, hull: Hull, count: i64) {
    world.navy.add_fleet(Fleet {
        owner,
        name: "Jagdgeschwader".to_owned(),
        home: place(1),
        place: place(1),
        ships: std::iter::once((Model::Standard(hull), count)).collect(),
        stance: Stance::default(),
        focus: crate::fleets::battle::Focus::default(),
        commander: None,
        task: Task::Idle,
    });
}

#[test]
fn fighters_count_idle_interceptors_and_hunters_of_the_owner_only() {
    let (mut world, _) = sample();
    station(&mut world, LEA, Hull::Interceptor, 2);
    station(&mut world, LEA, Hull::Hunter, 3);
    station(&mut world, LEA, Hull::Frigate, 9);
    station(&mut world, KALT, Hull::Hunter, 5);
    assert_eq!(fighters(&world, LEA), 5);
    assert_eq!(fighters(&world, KALT), 5);
}

#[test]
fn fighters_of_an_own_design_count_by_their_hull() {
    let (mut world, _) = sample();
    let design = world.navy.add_design(crate::fleets::design::Design {
        owner: LEA,
        name: "Eigener Jagdkreuzer".to_owned(),
        hull: Hull::Hunter,
        parts: crate::fleets::design::Parts::new(),
        ordered: None,
        ready: None,
    });
    world.navy.add_fleet(Fleet {
        owner: LEA,
        name: "Eigene Jäger".to_owned(),
        home: place(1),
        place: place(1),
        ships: std::iter::once((Model::Custom(design), 4)).collect(),
        stance: Stance::default(),
        focus: crate::fleets::battle::Focus::default(),
        commander: None,
        task: Task::Idle,
    });
    assert_eq!(fighters(&world, LEA), 4);
}

#[test]
fn the_regard_is_kept_once_set_and_moves_from_the_start_value() {
    let (mut world, settings) = sample();
    let start = settings.value(Param::TradeRegardStart, NOW);
    assert_eq!(regard(&world, &settings, NOW, KALT, LEA), start);
    world.trade.shift_regard(start, KALT, LEA, -7);
    assert_eq!(regard(&world, &settings, NOW, KALT, LEA), start - 7);
    world.trade.shift_regard(start - 7, KALT, LEA, 500);
    assert_eq!(regard(&world, &settings, NOW, KALT, LEA), FULL);
    world.trade.shift_regard(FULL, KALT, LEA, -500);
    assert_eq!(regard(&world, &settings, NOW, KALT, LEA), 0);
    assert_eq!(regard(&world, &settings, NOW, LEA, KALT), start);
}

#[test]
fn an_empty_ledger_of_regard_is_not_written() {
    let (mut world, _) = sample();
    let plain = serde_json::to_value(&world.trade).unwrap();
    assert!(plain.get("regard").is_none());
    world.trade.shift_regard(50, KALT, LEA, -1);
    let kept: Trade = serde_json::from_value(serde_json::to_value(&world.trade).unwrap()).unwrap();
    assert_eq!(kept.regard, world.trade.regard);
    let old: Trade = serde_json::from_value(plain).unwrap();
    assert!(old.regard.is_empty());
}

#[test]
fn whoever_raids_his_own_nest_takes_nothing_ill_of_himself() {
    let (mut world, settings) = sample();
    world.gates.guilds = crate::gates::guild::founding(&settings, NOW);
    world.trade.areas.get_mut(&1).unwrap().patron = Some(LEA);
    station(&mut world, LEA, Hull::Hunter, 100);
    let before = world.gates.standing(&settings, NOW, guild::MAIN, LEA);
    let events = play(
        &mut world,
        &settings,
        0,
        TradeCommand::RaidNest { player: LEA, area: 1 },
    )
    .unwrap();
    assert_eq!(
        events[0].kind,
        EventKind::Trade(TradeEvent::NestRaided {
            player: LEA,
            area: 1,
            patron: Some(LEA)
        })
    );
    assert!(world.trade.regard.is_empty());
    assert_eq!(
        world.gates.standing(&settings, NOW, guild::MAIN, LEA),
        before + settings.value(Param::TradeRaidGuildStanding, NOW)
    );
}

#[test]
fn a_refused_raid_changes_nothing() {
    let (mut world, settings) = sample();
    world.gates.guilds = crate::gates::guild::founding(&settings, NOW);
    station(&mut world, LEA, Hull::Hunter, 1);
    let before = world.clone();
    assert!(
        play(
            &mut world,
            &settings,
            0,
            TradeCommand::RaidNest { player: LEA, area: 1 }
        )
        .is_err()
    );
    assert_eq!(world.trade, before.trade);
    assert_eq!(world.gates, before.gates);
    assert_eq!(
        Refusal::FewFighters { needed: 12, have: 1 }.to_string(),
        "Zum Ausheben braucht es 12 Jäger in Reichweite des Nests, es stehen 1 bereit"
    );
    assert_eq!(Refusal::UnknownArea.to_string(), "Dieses Piratengebiet gibt es nicht");
}

#[test]
fn a_route_to_an_own_world_is_a_corridor_too_and_marks_both_ends() {
    let (mut world, settings) = sample();
    open(&mut world, &settings, 1, 4, crate::universe::Good::Adamant);
    let there = place(4).system_ref();
    assert!(crate::influence::systems_of(&world, &settings, NOW, LEA).contains(&there));
    assert!(!crate::influence::systems_of(&world, &settings, NOW, KALT).contains(&there));
    assert!(
        crate::influence::shares(&world, &settings, NOW, there)
            .iter()
            .any(|(holder, _)| *holder == crate::influence::Holder::Realm(LEA))
    );
}

// ---------------------------------------------------------------------------
// Range and rest of a raid (#797)

/// A system of galaxy 1 that the sample does not have, with its star.
fn star_at(world: &mut World, system: u32, (east, south): (i64, i64)) -> Place {
    world
        .universe
        .systems
        .insert(SystemRef { galaxy: 1, system }, StarSystem { east, south });
    Place {
        galaxy: 1,
        system,
        position: 1,
    }
}

/// An idle fleet of `owner` with `count` hunters standing on `at`.
fn hunters_on(world: &mut World, owner: PlayerId, at: Place, count: i64) -> u32 {
    world.navy.add_fleet(Fleet {
        owner,
        name: "Jagdgeschwader".to_owned(),
        home: place(1),
        place: at,
        ships: std::iter::once((Model::Standard(Hull::Hunter), count)).collect(),
        stance: Stance::default(),
        focus: crate::fleets::battle::Focus::default(),
        commander: None,
        task: Task::Idle,
    })
}

/// A second nest without a patron on the system of the Aschennest (1:2).
fn twin_nest(world: &mut World, area: u32, pressure: i64) {
    world.trade.areas.insert(
        area,
        PirateArea {
            name: format!("Zwillingsnest {area}"),
            centre: place(2).system_ref(),
            radius: 100,
            pressure,
            patron: None,
        },
    );
}

fn raid_at(world: &mut World, settings: &Settings, moment: i64, area: u32) -> Result<Vec<crate::Event>, Refusal> {
    play(world, settings, moment, TradeCommand::RaidNest { player: LEA, area })
}

fn value(settings: &Settings, param: Param) -> i64 {
    settings.value(param, NOW)
}

#[test]
fn the_range_and_the_rest_of_a_raid_start_as_in_the_clarification() {
    let settings = Settings::defaults();
    assert_eq!(value(&settings, Param::TradeRaidRange), 3000);
    assert_eq!(
        value(&settings, Param::TradeRaidRange),
        value(&settings, Param::FleetsSupplyRange),
        "as far as the supply of a fleet reaches"
    );
    assert_eq!(value(&settings, Param::TradeRaidCooldownMs), 6 * HOUR, "6 h game time");
}

#[test]
fn the_nest_sits_half_the_radius_east_of_the_star_of_the_centre() {
    let (mut world, _) = sample();
    // the Aschennest: centre 1:2 at (600, 0), radius 100
    assert_eq!(nest(&world, 1), Some((650, 0)));
    world.trade.areas.insert(
        2,
        PirateArea {
            name: "Glutriff".to_owned(),
            centre: place(4).system_ref(),
            radius: 101,
            pressure: 0,
            patron: None,
        },
    );
    assert_eq!(nest(&world, 2), Some((3050, 3000)), "half the radius, rounded down");
    world.trade.areas.insert(
        3,
        PirateArea {
            name: "Nirgendnest".to_owned(),
            centre: SystemRef { galaxy: 9, system: 9 },
            radius: 100,
            pressure: 0,
            patron: None,
        },
    );
    assert_eq!(nest(&world, 3), None, "a centre without a star");
    assert_eq!(nest(&world, 99), None, "an unknown area");
}

#[test]
fn only_fighters_within_the_range_of_the_nest_count_and_the_edge_belongs_to_it() {
    let (mut world, settings) = sample();
    world.gates.guilds = crate::gates::guild::founding(&settings, NOW);
    let range = value(&settings, Param::TradeRaidRange);
    let high = value(&settings, Param::TradeRaidFightersHigh);
    let (east, south) = nest(&world, 1).unwrap();
    assert_eq!(range % 5, 0, "a 3-4-5 triangle hits the edge exactly");
    // exactly on the edge, east: counts (and is beyond the range of the centre)
    let edge = star_at(&mut world, 10, (east + range, south));
    hunters_on(&mut world, LEA, edge, high - 2);
    // one map unit beyond, east and west: does not count, even where the
    // centre (600, 0) is within the range
    let beyond = star_at(&mut world, 11, (east + range + 1, south));
    hunters_on(&mut world, LEA, beyond, high);
    let west = star_at(&mut world, 12, (east - range - 1, south));
    assert!(
        east - 50 - (east - range - 1) <= range,
        "the centre is within reach of the west"
    );
    hunters_on(&mut world, LEA, west, high);
    // Kaltmark's hunters right on the nest do not count for Lea
    let close = star_at(&mut world, 13, (east, south));
    hunters_on(&mut world, KALT, close, high);
    assert_eq!(
        fighters(&world, LEA),
        high - 2 + high + high,
        "fighters() still counts every idle one"
    );
    assert_eq!(
        raid_at(&mut world, &settings, 0, 1),
        Err(Refusal::FewFighters {
            needed: high,
            have: high - 2
        })
    );
    // exactly on the edge on the slant (3-4-5): counts
    let slant = star_at(&mut world, 14, (east - range * 3 / 5, south - range * 4 / 5));
    hunters_on(&mut world, LEA, slant, 1);
    assert_eq!(
        raid_at(&mut world, &settings, 0, 1),
        Err(Refusal::FewFighters {
            needed: high,
            have: high - 1
        })
    );
    // one more within the range: enough
    hunters_on(&mut world, LEA, place(1), 1);
    let fleets = world.navy.fleets.clone();
    let events = raid_at(&mut world, &settings, 0, 1).unwrap();
    assert_eq!(
        events[0].kind,
        EventKind::Trade(TradeEvent::NestRaided {
            player: LEA,
            area: 1,
            patron: Some(KALT)
        })
    );
    assert_eq!(world.navy.fleets, fleets, "no ship is lost, no fleet moves");
}

#[test]
fn a_fleet_that_raided_is_tired_until_the_cooldown_has_passed() {
    let (mut world, settings) = sample();
    world.gates.guilds = crate::gates::guild::founding(&settings, NOW);
    let high = value(&settings, Param::TradeRaidFightersHigh);
    let rest = value(&settings, Param::TradeRaidCooldownMs);
    let strong = value(&settings, Param::TradeRaidStrongPermille);
    twin_nest(&mut world, 2, strong);
    hunters_on(&mut world, LEA, place(1), high);
    let raided = HOUR;
    raid_at(&mut world, &settings, raided, 1).unwrap();
    // one millisecond before the end of the rest: still tired, nothing moves
    let before = world.clone();
    assert_eq!(
        raid_at(&mut world, &settings, raided + rest - 1, 2),
        Err(Refusal::FleetsTired {
            needed: high,
            have: 0,
            tired: high
        })
    );
    assert!(world.trade.areas.contains_key(&2), "refused: the nest stays");
    assert_eq!(world.trade.regard, before.trade.regard);
    assert_eq!(world.gates, before.gates);
    // exactly at the end of the rest: rested, the fleet counts again
    let events = raid_at(&mut world, &settings, raided + rest, 2).unwrap();
    assert_eq!(
        events[0].kind,
        EventKind::Trade(TradeEvent::NestRaided {
            player: LEA,
            area: 2,
            patron: None
        })
    );
}

#[test]
fn only_the_fleets_that_raided_tire_and_a_rested_one_counts_at_once() {
    let (mut world, settings) = sample();
    world.gates.guilds = crate::gates::guild::founding(&settings, NOW);
    let high = value(&settings, Param::TradeRaidFightersHigh);
    let range = value(&settings, Param::TradeRaidRange);
    let strong = value(&settings, Param::TradeRaidStrongPermille);
    twin_nest(&mut world, 2, strong);
    twin_nest(&mut world, 3, strong);
    twin_nest(&mut world, 4, strong);
    let (east, south) = nest(&world, 1).unwrap();
    let first = hunters_on(&mut world, LEA, place(1), high);
    // far off during the first raid: does not raid and does not tire
    let distant = star_at(&mut world, 10, (east + range + 1, south));
    let second = hunters_on(&mut world, LEA, distant, high);
    // frigates alone in range: no fighters, they do not raid
    world.navy.add_fleet(Fleet {
        owner: LEA,
        name: "Fregatten".to_owned(),
        home: place(1),
        place: place(1),
        ships: std::iter::once((Model::Standard(Hull::Frigate), 5)).collect(),
        stance: Stance::default(),
        focus: crate::fleets::battle::Focus::default(),
        commander: None,
        task: Task::Idle,
    });
    raid_at(&mut world, &settings, 0, 1).unwrap();
    // the far fleet comes into range: it was not tired, it counts at once
    world.navy.fleets.get_mut(&second).unwrap().place = place(2);
    raid_at(&mut world, &settings, 1, 2).unwrap();
    // now both are tired
    assert_eq!(
        raid_at(&mut world, &settings, 2, 3),
        Err(Refusal::FleetsTired {
            needed: high,
            have: 0,
            tired: high + high
        })
    );
    // the first rests one millisecond earlier than the second
    let rest = value(&settings, Param::TradeRaidCooldownMs);
    assert_eq!(
        raid_at(&mut world, &settings, rest - 1, 3),
        Err(Refusal::FleetsTired {
            needed: high,
            have: 0,
            tired: high + high
        })
    );
    raid_at(&mut world, &settings, rest, 3).unwrap();
    assert_eq!(
        raid_at(&mut world, &settings, rest, 4),
        Err(Refusal::FleetsTired {
            needed: high,
            have: 0,
            tired: high + high
        }),
        "the first raided again, the second is tired until {}",
        rest + 1
    );
    raid_at(&mut world, &settings, rest + 1, 4).unwrap();
    assert!(world.navy.fleets.contains_key(&first));
}

#[test]
fn the_refusal_names_tired_fleets_only_where_waiting_helps() {
    let (mut world, settings) = sample();
    world.gates.guilds = crate::gates::guild::founding(&settings, NOW);
    let (low, high) = (
        value(&settings, Param::TradeRaidFightersLow),
        value(&settings, Param::TradeRaidFightersHigh),
    );
    let strong = value(&settings, Param::TradeRaidStrongPermille);
    assert!(low < high);
    // a weak twin of the Aschennest, raided with exactly enough for it
    twin_nest(&mut world, 2, strong - 1);
    hunters_on(&mut world, LEA, place(1), low);
    raid_at(&mut world, &settings, 0, 2).unwrap();
    // the strong Aschennest: even rested they would be too few
    assert_eq!(
        raid_at(&mut world, &settings, 1, 1),
        Err(Refusal::FewFighters { needed: high, have: 0 })
    );
    // with fresh hunters that, with the tired ones, would be enough
    hunters_on(&mut world, LEA, place(1), high - low);
    assert_eq!(
        raid_at(&mut world, &settings, 1, 1),
        Err(Refusal::FleetsTired {
            needed: high,
            have: high - low,
            tired: low
        })
    );
    assert_eq!(
        Refusal::FleetsTired {
            needed: 12,
            have: 4,
            tired: 8
        }
        .to_string(),
        "Zum Ausheben braucht es 12 Jäger in Reichweite des Nests, es stehen 4 bereit, 8 sind vom letzten Ausheben noch erschöpft"
    );
}

#[test]
fn the_rest_of_a_fleet_is_kept_with_the_world() {
    let (mut world, settings) = sample();
    world.gates.guilds = crate::gates::guild::founding(&settings, NOW);
    let high = value(&settings, Param::TradeRaidFightersHigh);
    let strong = value(&settings, Param::TradeRaidStrongPermille);
    twin_nest(&mut world, 2, strong);
    hunters_on(&mut world, LEA, place(1), high);
    raid_at(&mut world, &settings, 0, 1).unwrap();
    let mut kept: World = serde_json::from_value(serde_json::to_value(&world).unwrap()).unwrap();
    assert_eq!(kept, world);
    assert_eq!(
        raid_at(&mut kept, &settings, 1, 2),
        Err(Refusal::FleetsTired {
            needed: high,
            have: 0,
            tired: high
        })
    );
}
