// The raid of a nest and the regard of realms (trade/raid.rs).

use super::{KALT, LEA, open, place, play, sample};
use crate::fleets::design::Hull;
use crate::fleets::{Fleet, Stance};
use crate::fleets::{Model, Task};
use crate::gates::guild;
use crate::trade::Trade;
use crate::trade::raid::{FULL, fighters, regard};
use crate::trade::{TradeCommand, TradeEvent};
use crate::world::EventKind;
use crate::world::{PlayerId, Refusal, World};
#[cfg(test)]
use polis_config::{GameMs, Param};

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
        "Zum Ausheben braucht es 12 Jäger, es stehen 1 bereit"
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
