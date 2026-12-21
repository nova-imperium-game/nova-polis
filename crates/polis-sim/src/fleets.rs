//! The bots of the fleets (build plan B2): a bot whose strategy acts in the
//! fleets builds a ship at its capital, raises the ring of a world under
//! attack, and sends an idle fleet against the capital of a neighbour once it
//! outguns its defence.

use polis_config::{GameMs, Param, Settings};
use polis_core::fleets::design::{Hull, Rules};
use polis_core::fleets::orders::{Energy, Sheet};
use polis_core::fleets::{FleetCommand, Mission, Model, Task};
use polis_core::rng::Rng;
use polis_core::universe::SystemRef;
use polis_core::{Command, PlayerId, World};

/// The fleet command of `player` at `moment`.
#[must_use]
pub fn decide(
    world: &World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    random: &mut Rng,
) -> Option<Command> {
    let rules = Rules { settings, moment };
    let capital = world.players.get(&player).and_then(|seat| seat.capital)?;
    let navy = &world.navy;
    let unordered = navy.fleets_of(player).find_map(|(_, fleet)| match fleet.task {
        Task::Battle(battle)
            if navy
                .battles
                .get(&battle)
                .is_some_and(|fight| !fight.orders.contains_key(&player)) =>
        {
            Some(battle)
        }
        Task::Battle(_) | Task::Idle | Task::Flight(_) => None,
    });
    if let Some(battle) = unordered {
        return Some(Command::Fleet(FleetCommand::OrderBattle {
            player,
            battle,
            sheet: Sheet {
                energy: Energy::Weapons,
                ..Sheet::default()
            },
        }));
    }
    let threatened = navy.fleets.values().find_map(|fleet| match &fleet.task {
        Task::Flight(flight)
            if fleet.owner != player
                && flight.mission == Mission::Assault
                && world
                    .universe
                    .planets
                    .get(&flight.target)
                    .and_then(|planet| planet.owner)
                    == Some(player) =>
        {
            Some(flight.target)
        }
        Task::Idle | Task::Battle(_) | Task::Flight(_) => None,
    });
    if let Some(place) = threatened {
        return Some(Command::Fleet(FleetCommand::RaiseRing { player, world: place }));
    }
    if let Some(command) = belt(world, settings, moment, player, capital) {
        return Some(command);
    }
    let others: Vec<(PlayerId, polis_core::Place)> = world
        .players
        .iter()
        .filter(|(seat, _)| **seat != player)
        .filter_map(|(seat, other)| Some((*seat, other.capital?)))
        .collect();
    let idle = navy
        .fleets_of(player)
        .find(|(_, fleet)| fleet.task == Task::Idle && fleet.size() > 0);
    if let (Some((id, fleet)), false) = (idle, others.is_empty()) {
        let pick = usize::try_from(random.below(others.len() as u64)).unwrap_or_default();
        let (enemy, target) = others[pick];
        if navy.attack(fleet, rules) > navy.defence(target, Some(enemy), rules) {
            return Some(Command::Fleet(FleetCommand::Launch {
                player,
                fleet: *id,
                target,
                mission: Mission::Assault,
            }));
        }
    }
    // The Bergungsschiff only mines belts; no bot builds it yet.
    let warships: Vec<Hull> = Hull::ALL
        .iter()
        .copied()
        .filter(|hull| *hull != Hull::Salvage)
        .collect();
    let hull = warships[usize::try_from(random.below(warships.len() as u64)).unwrap_or_default()];
    Some(Command::Fleet(FleetCommand::OrderShips {
        player,
        world: capital,
        model: Model::Standard(hull),
        count: 1,
    }))
}

/// The belt of the realm: with a Bergungsschiff standing in the system of
/// one of its worlds, claim the free open belt there; else order one
/// Bergungsschiff when the capital's system has a free belt and the realm
/// has none (E/v3-politics/6).
fn belt(
    world: &World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    capital: polis_core::Place,
) -> Option<Command> {
    let open = moment.0 >= settings.value(Param::SkyBeltOpenMs, moment);
    let free = |system: &SystemRef| {
        world.universe.sky.get(system).is_some_and(|entry| entry.belt)
            && !world.universe.belt_claims.contains_key(system)
    };
    if open {
        let claim = world
            .universe
            .worlds_of(player)
            .map(|(place, _)| place.system_ref())
            .find(|system| free(system) && world.navy.salvage_in(player, *system));
        if let Some(system) = claim {
            return Some(Command::ClaimBelt { player, system });
        }
    }
    let salvage = |model: &Model| world.navy.hull(*model) == Some(Hull::Salvage);
    let owns_one = world
        .navy
        .fleets_of(player)
        .any(|(_, fleet)| fleet.ships.iter().any(|(model, count)| *count > 0 && salvage(model)));
    let in_the_yard = world
        .navy
        .orders
        .iter()
        .any(|order| order.owner == player && order.delivered < order.count && salvage(&order.model));
    let owns_one = owns_one || in_the_yard;
    if !owns_one && free(&capital.system_ref()) {
        return Some(Command::Fleet(FleetCommand::OrderShips {
            player,
            world: capital,
            model: Model::Standard(Hull::Salvage),
            count: 1,
        }));
    }
    None
}

#[cfg(test)]
mod tests {
    use polis_core::fleets::FleetEvent;
    use polis_core::{EventKind, Good};

    use std::collections::BTreeMap;

    use super::*;

    fn two() -> (World, Settings) {
        let settings = Settings::defaults();
        let mut world = World::default();
        for name in ["A", "B"] {
            world
                .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        // The ordinary bot orders warships; the belt has tests of its own.
        for entry in world.universe.sky.values_mut() {
            entry.belt = false;
        }
        for seat in [PlayerId(1), PlayerId(2)] {
            polis_core::research::teach(&mut world, seat, polis_core::research::Tech::Communication1);
        }
        (world, settings)
    }

    #[test]
    fn a_bot_builds_then_attacks_and_defends() {
        let (mut world, settings) = two();
        let mut random = Rng::new(1);
        let first = decide(&world, &settings, GameMs(0), PlayerId(1), &mut random).unwrap();
        assert_eq!(decide(&world, &settings, GameMs(0), PlayerId(9), &mut random), None);
        assert!(matches!(
            first,
            Command::Fleet(FleetCommand::OrderShips { count: 1, .. })
        ));
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        world
            .universe
            .planets
            .get_mut(&capital)
            .unwrap()
            .stock
            .insert(Good::Promethium, 1_000_000);
        world
            .apply(
                &settings,
                GameMs(0),
                &Command::Fleet(FleetCommand::OrderShips {
                    player: PlayerId(1),
                    world: capital,
                    model: Model::Standard(Hull::Interceptor),
                    count: 1,
                }),
            )
            .unwrap();
        world.advance(&settings, GameMs(1_000_000));
        let attack = decide(&world, &settings, GameMs(1_000_000), PlayerId(1), &mut random).unwrap();
        let Command::Fleet(FleetCommand::Launch { target, .. }) = attack else {
            panic!("{attack:?}")
        };
        assert_eq!(Some(target), world.players[&PlayerId(2)].capital);
        let events = world.apply(&settings, GameMs(1_000_000), &attack).unwrap();
        assert!(matches!(events[0].kind, EventKind::Fleet(FleetEvent::Launched { .. })));
        let defend = decide(&world, &settings, GameMs(1_000_000), PlayerId(2), &mut random).unwrap();
        assert_eq!(
            defend,
            Command::Fleet(FleetCommand::RaiseRing {
                player: PlayerId(2),
                world: target
            })
        );
        let alone = decide(&world, &settings, GameMs(1_000_000), PlayerId(1), &mut random).unwrap();
        assert!(
            matches!(alone, Command::Fleet(FleetCommand::OrderShips { .. })),
            "the fleet is away"
        );
    }

    #[test]
    fn a_weak_fleet_stays_home() {
        let (mut world, settings) = two();
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        let enemy = world.players[&PlayerId(2)].capital.unwrap();
        world.navy.rings.insert(
            enemy,
            polis_core::fleets::Ring {
                level: 10,
                lost: 0,
                raising: None,
            },
        );
        world
            .apply(
                &settings,
                GameMs(0),
                &Command::Fleet(FleetCommand::OrderShips {
                    player: PlayerId(1),
                    world: capital,
                    model: Model::Standard(Hull::Interceptor),
                    count: 1,
                }),
            )
            .unwrap();
        world.advance(&settings, GameMs(1_000_000));
        let mut random = Rng::new(2);
        let command = decide(&world, &settings, GameMs(1_000_000), PlayerId(1), &mut random).unwrap();
        assert!(matches!(command, Command::Fleet(FleetCommand::OrderShips { .. })));
    }

    fn idle_fleet(world: &mut World, owner: PlayerId, ships: BTreeMap<Model, i64>) -> u32 {
        let place = world.players[&owner].capital.unwrap();
        world.navy.add_fleet(polis_core::fleets::Fleet {
            owner,
            name: "Probe".to_owned(),
            home: place,
            place,
            ships,
            stance: polis_core::fleets::Stance::Hold,
            focus: polis_core::fleets::battle::Focus::Small,
            commander: None,
            task: Task::Idle,
        })
    }

    fn flying(world: &mut World, owner: PlayerId, target: polis_core::Place, mission: Mission) {
        let id = idle_fleet(world, owner, BTreeMap::from([(Model::Standard(Hull::Interceptor), 1)]));
        world.navy.fleets.get_mut(&id).unwrap().task = Task::Flight(polis_core::fleets::Flight {
            target,
            mission,
            depart: GameMs(0),
            arrive: GameMs(1_000_000),
            loot: BTreeMap::new(),
        });
    }

    fn orders_ships(command: Option<&Command>) -> bool {
        matches!(command, Some(Command::Fleet(FleetCommand::OrderShips { .. })))
    }

    #[test]
    fn only_an_enemy_assault_raises_the_ring() {
        let (mut world, settings) = two();
        let own = world.players[&PlayerId(1)].capital.unwrap();
        flying(&mut world, PlayerId(1), own, Mission::Assault);
        flying(&mut world, PlayerId(2), own, Mission::Station);
        let mut random = Rng::new(3);
        let command = decide(&world, &settings, GameMs(0), PlayerId(1), &mut random);
        assert!(orders_ships(command.as_ref()), "{command:?}");
    }

    #[test]
    fn an_empty_fleet_is_passed_over() {
        let (mut world, settings) = two();
        idle_fleet(&mut world, PlayerId(1), BTreeMap::new());
        let armed = idle_fleet(
            &mut world,
            PlayerId(1),
            BTreeMap::from([(Model::Standard(Hull::Interceptor), 5)]),
        );
        let mut random = Rng::new(5);
        let command = decide(&world, &settings, GameMs(0), PlayerId(1), &mut random);
        assert!(
            matches!(command, Some(Command::Fleet(FleetCommand::Launch { fleet, .. })) if fleet == armed),
            "{command:?}"
        );
    }

    #[test]
    fn an_unarmed_fleet_does_not_attack() {
        let (mut world, settings) = two();
        let design = world.navy.add_design(polis_core::fleets::design::Design {
            owner: PlayerId(1),
            name: "Hülle".to_owned(),
            hull: Hull::Frigate,
            parts: polis_core::fleets::design::Parts::new(),
            ordered: None,
            ready: Some(GameMs(0)),
        });
        idle_fleet(&mut world, PlayerId(1), BTreeMap::from([(Model::Custom(design), 5)]));
        let mut random = Rng::new(4);
        let command = decide(&world, &settings, GameMs(0), PlayerId(1), &mut random);
        assert!(orders_ships(command.as_ref()), "{command:?}");
    }

    #[test]
    fn a_fighting_bot_gives_its_orders_once() {
        let (mut world, settings) = two();
        let id = idle_fleet(
            &mut world,
            PlayerId(1),
            BTreeMap::from([(Model::Standard(Hull::Interceptor), 5)]),
        );
        world.navy.fleets.get_mut(&id).unwrap().task = Task::Battle(9);
        let place = world.players[&PlayerId(2)].capital.unwrap();
        world.navy.battles.insert(
            9,
            polis_core::fleets::Battle {
                place,
                attacker: PlayerId(1),
                defender: Some(PlayerId(2)),
                begun: GameMs(0),
                round: 1,
                next: GameMs(0),
                start: BTreeMap::new(),
                lances: 0,
                wear: BTreeMap::new(),
                lost: polis_core::fleets::Losses::default(),
                orders: BTreeMap::new(),
            },
        );
        let mut random = Rng::new(6);
        let order = decide(&world, &settings, GameMs(0), PlayerId(1), &mut random);
        assert_eq!(
            order,
            Some(Command::Fleet(FleetCommand::OrderBattle {
                player: PlayerId(1),
                battle: 9,
                sheet: Sheet {
                    energy: Energy::Weapons,
                    ..Sheet::default()
                }
            }))
        );
        world
            .navy
            .battles
            .get_mut(&9)
            .unwrap()
            .orders
            .insert(PlayerId(1), Sheet::default());
        let next = decide(&world, &settings, GameMs(0), PlayerId(1), &mut random);
        assert!(orders_ships(next.as_ref()), "{next:?}");
        world.navy.battles.clear();
        let lost = decide(&world, &settings, GameMs(0), PlayerId(1), &mut random);
        assert!(orders_ships(lost.as_ref()), "a battle that is over: {lost:?}");
    }

    fn with_belt(world: &mut World, player: PlayerId) -> polis_core::universe::SystemRef {
        let capital = world.players[&player].capital.unwrap();
        let system = capital.system_ref();
        world.universe.sky.insert(
            system,
            polis_core::universe::SystemSky {
                kind: polis_core::universe::StarKind::YellowDwarf,
                belt: true,
            },
        );
        system
    }

    #[test]
    fn a_bot_with_a_free_belt_orders_one_salvage_ship_then_claims_it_when_open() {
        let (mut world, settings) = two();
        let system = with_belt(&mut world, PlayerId(1));
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        let mut random = Rng::new(1);
        let early = decide(&world, &settings, GameMs(0), PlayerId(1), &mut random);
        assert_eq!(
            early,
            Some(Command::Fleet(FleetCommand::OrderShips {
                player: PlayerId(1),
                world: capital,
                model: Model::Standard(Hull::Salvage),
                count: 1,
            }))
        );
        world.navy.add_fleet(polis_core::fleets::Fleet {
            owner: PlayerId(1),
            name: "Bergung".to_owned(),
            home: capital,
            place: capital,
            ships: BTreeMap::from([(Model::Standard(Hull::Salvage), 1)]),
            stance: polis_core::fleets::Stance::Hold,
            focus: polis_core::fleets::battle::Focus::Small,
            commander: None,
            task: Task::Idle,
        });
        let open = GameMs(settings.value(Param::SkyBeltOpenMs, GameMs(0)));
        let before = decide(&world, &settings, GameMs(open.0 - 1), PlayerId(1), &mut random);
        assert!(!matches!(before, Some(Command::ClaimBelt { .. })), "not open yet");
        assert_eq!(
            decide(&world, &settings, open, PlayerId(1), &mut random),
            Some(Command::ClaimBelt {
                player: PlayerId(1),
                system
            })
        );
    }

    fn orders_salvage(command: Option<&Command>) -> bool {
        matches!(
            command,
            Some(Command::Fleet(FleetCommand::OrderShips {
                model: Model::Standard(Hull::Salvage),
                ..
            }))
        )
    }

    #[test]
    fn a_bot_orders_no_second_salvage_ship_while_one_is_in_the_yard_but_again_after_a_loss() {
        let (mut world, settings) = two();
        with_belt(&mut world, PlayerId(1));
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        let mut random = Rng::new(1);
        world.navy.orders.push(polis_core::fleets::Order {
            owner: PlayerId(1),
            world: capital,
            model: Model::Standard(Hull::Salvage),
            count: 1,
            delivered: 0,
            start: GameMs(0),
            each_ms: 1000,
        });
        let waiting = decide(&world, &settings, GameMs(0), PlayerId(1), &mut random);
        assert!(!orders_salvage(waiting.as_ref()), "one is in the yard: {waiting:?}");
        world.navy.orders[0].delivered = 1;
        world.navy.add_fleet(polis_core::fleets::Fleet {
            owner: PlayerId(1),
            name: "Bergung".to_owned(),
            home: capital,
            place: capital,
            ships: BTreeMap::from([(Model::Standard(Hull::Salvage), 0)]),
            stance: polis_core::fleets::Stance::Hold,
            focus: polis_core::fleets::battle::Focus::Small,
            commander: None,
            task: Task::Idle,
        });
        let lost = decide(&world, &settings, GameMs(0), PlayerId(1), &mut random);
        assert!(orders_salvage(lost.as_ref()), "the ship was lost: {lost:?}");
    }

    #[test]
    fn no_bot_orders_a_salvage_ship_for_a_taken_belt() {
        let (mut world, settings) = two();
        let system = with_belt(&mut world, PlayerId(1));
        world.universe.belt_claims.insert(system, PlayerId(2));
        let mut random = Rng::new(1);
        for _ in 0..30 {
            let command = decide(&world, &settings, GameMs(0), PlayerId(1), &mut random);
            assert!(
                !matches!(
                    command,
                    Some(Command::Fleet(FleetCommand::OrderShips {
                        model: Model::Standard(Hull::Salvage),
                        ..
                    }))
                ),
                "{command:?}"
            );
        }
    }
}
