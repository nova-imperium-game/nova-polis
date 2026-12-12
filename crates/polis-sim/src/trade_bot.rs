//! What the bots do in trade, convoys, pirates and supply (build plan B1).

use polis_config::{GameMs, Param, Settings};
use polis_core::rng::Rng;
use polis_core::trade::{Target, TradeCommand, distance};
use polis_core::{Command, Good, Place, PlayerId, System, World};

/// The command of a bot in a system of trade, if it has one.
#[must_use]
pub fn decide(
    world: &World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    system: System,
    random: &mut Rng,
) -> Option<Command> {
    let capital = world.players.get(&player)?.capital?;
    let route = world
        .trade
        .routes
        .iter()
        .find(|(_, route)| route.owner == player)
        .map(|(id, _)| *id);
    let value = |param| settings.value(param, moment);
    let command = match (system, route) {
        (System::Trade, None) => TradeCommand::OpenRoute {
            player,
            from: capital,
            target: Target::World(nearest_market(world, player, capital)?),
            good: Good::Adamant,
            cargo: value(Param::TradeFreighterCapacity),
        },
        (System::Trade, Some(_)) if random.next_u64() & 1 == 0 => TradeCommand::Exchange {
            player,
            world: capital,
            give: Good::Adamant,
            take: Good::Psikristall,
            amount: value(Param::TradeFreighterCapacity),
        },
        (System::Trade, Some(route)) => TradeCommand::Insure {
            player,
            route,
            active: random.next_u64() & 1 == 0,
        },
        (System::Pirates, Some(route)) => TradeCommand::Escort {
            player,
            route,
            active: random.next_u64() & 1 == 0,
        },
        (System::Pirates, None) => TradeCommand::BuildFreighter { player, world: capital },
        (System::Supply, _) => TradeCommand::SetMinimum {
            player,
            good: Good::Promethium,
            amount: value(Param::TradeMinimumLow),
        },
        _ => return None,
    };
    Some(Command::Trade(command))
}

/// The nearest world of another realm in the galaxy of `home`.
fn nearest_market(world: &World, player: PlayerId, home: Place) -> Option<Place> {
    world
        .universe
        .planets
        .iter()
        .filter(|(place, planet)| place.galaxy == home.galaxy && planet.owner.is_some_and(|owner| owner != player))
        .filter_map(|(place, _)| Some((distance(world, home.system_ref(), place.system_ref())?, *place)))
        .min()
        .map(|(_, place)| place)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trader_opens_a_route_to_a_neighbour_and_then_protects_it() {
        let settings = Settings::defaults();
        let mut world = World::default();
        for name in ["Eins", "Zwei", "Drei", "Vier"] {
            world
                .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        let mut random = Rng::new(1);
        let first = decide(&world, &settings, GameMs(0), PlayerId(1), System::Trade, &mut random).unwrap();
        world.apply(&settings, GameMs(0), &first).unwrap();
        assert_eq!(world.trade.routes.len(), 1);
        let escort = decide(&world, &settings, GameMs(0), PlayerId(1), System::Pirates, &mut random).unwrap();
        assert!(matches!(escort, Command::Trade(TradeCommand::Escort { .. })));
        assert!(decide(&world, &settings, GameMs(0), PlayerId(9), System::Trade, &mut random).is_none());
        assert!(decide(&world, &settings, GameMs(0), PlayerId(1), System::Fleets, &mut random).is_none());
    }
}
