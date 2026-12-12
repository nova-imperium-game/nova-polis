//! The bots of the fleets (build plan B2): a bot whose strategy acts in the
//! fleets builds a ship at its capital, raises the ring of a world under
//! attack, and sends an idle fleet against the capital of a neighbour once it
//! outguns its defence.

use polis_config::{GameMs, Settings};
use polis_core::fleets::design::{Hull, Rules};
use polis_core::fleets::{FleetCommand, Mission, Model, Task};
use polis_core::rng::Rng;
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
    let hull = Hull::ALL[usize::try_from(random.below(Hull::ALL.len() as u64)).unwrap_or_default()];
    Some(Command::Fleet(FleetCommand::OrderShips {
        player,
        world: capital,
        model: Model::Standard(hull),
        count: 1,
    }))
}

#[cfg(test)]
mod tests {
    use polis_core::fleets::FleetEvent;
    use polis_core::{EventKind, Good};

    use super::*;

    fn two() -> (World, Settings) {
        let settings = Settings::defaults();
        let mut world = World::default();
        for name in ["A", "B"] {
            world
                .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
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
}
