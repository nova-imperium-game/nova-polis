// Edges of the range of a raid that tests/raid.rs does not pin (#797): the
// slant beyond the edge, fleets without fighters, and what the window reads.

#[cfg(test)]
use super::{KALT, LEA, place, play, sample};
use crate::fleets::design::Hull;
use crate::fleets::{Fleet, Model, Stance, Task};
use crate::trade::raid::{nest, ready};
use crate::trade::{Terms, TradeCommand};
use crate::universe::{Place, StarSystem, SystemRef};
use crate::world::{PlayerId, Refusal, World};
use polis_config::{GameMs, Param};

fn fleet_on(world: &mut World, owner: PlayerId, at: Place, hull: Hull, count: i64) -> u32 {
    world.navy.add_fleet(Fleet {
        owner,
        name: "Geschwader".to_owned(),
        home: place(1),
        place: at,
        ships: std::iter::once((Model::Standard(hull), count)).collect(),
        stance: Stance::default(),
        focus: crate::fleets::battle::Focus::default(),
        commander: None,
        task: Task::Idle,
    })
}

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

#[test]
fn a_star_beyond_the_edge_on_the_slant_does_not_count_and_the_edge_does() {
    let (mut world, settings) = sample();
    let range = settings.value(Param::TradeRaidRange, GameMs(0));
    let (east, south) = nest(&world, 1).unwrap();
    let terms = Terms::new(&settings, GameMs(0));
    let edge = star_at(&mut world, 10, (east - range * 3 / 5, south - range * 4 / 5));
    let out = star_at(&mut world, 11, (east - range * 3 / 5, south - range * 4 / 5 - 2));
    fleet_on(&mut world, LEA, edge, Hull::Hunter, 3);
    fleet_on(&mut world, LEA, out, Hull::Hunter, 5);
    assert_eq!(ready(&world, &terms, LEA, 1), (3, 0));
}

#[test]
fn fleets_without_fighters_and_foreign_or_unknown_ones_are_neither_ready_nor_tired() {
    let (mut world, settings) = sample();
    world.gates.guilds = crate::gates::guild::founding(&settings, GameMs(0));
    let terms = Terms::new(&settings, GameMs(0));
    let high = settings.value(Param::TradeRaidFightersHigh, GameMs(0));
    fleet_on(&mut world, LEA, place(1), Hull::Frigate, 5);
    fleet_on(&mut world, KALT, place(1), Hull::Hunter, 5);
    assert_eq!(ready(&world, &terms, LEA, 1), (0, 0));
    assert_eq!(ready(&world, &terms, LEA, 99), (0, 0), "an unknown area");
    let hunters = fleet_on(&mut world, LEA, place(1), Hull::Hunter, high);
    assert_eq!(ready(&world, &terms, LEA, 1), (high, 0));
    let twin = world.trade.areas[&1].clone();
    world.trade.areas.insert(2, twin);
    play(
        &mut world,
        &settings,
        0,
        TradeCommand::RaidNest { player: LEA, area: 1 },
    )
    .unwrap();
    assert_eq!(
        world.trade.tired.keys().copied().collect::<Vec<_>>(),
        vec![hunters],
        "only the fleet whose fighters counted is tired"
    );
    let later = Terms::new(&settings, GameMs(1));
    assert_eq!(ready(&world, &later, LEA, 2), (0, high));
}

#[test]
fn a_raid_without_a_star_at_the_nest_counts_nobody() {
    let (mut world, settings) = sample();
    world.trade.areas.get_mut(&1).unwrap().centre = SystemRef { galaxy: 9, system: 9 };
    fleet_on(&mut world, LEA, place(1), Hull::Hunter, 50);
    assert!(matches!(
        play(
            &mut world,
            &settings,
            0,
            TradeCommand::RaidNest { player: LEA, area: 1 }
        ),
        Err(Refusal::FewFighters { have: 0, .. })
    ));
}
