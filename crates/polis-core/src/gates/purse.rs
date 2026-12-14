//! The stock of a realm that pays for gates and Ordal: the store of its
//! capital, the world it was founded on.

use crate::universe::{Good, Planet};
use crate::world::{PlayerId, World};

fn capital(world: &mut World, player: PlayerId) -> Option<&mut Planet> {
    let place = world.players.get(&player)?.capital?;
    world.universe.planets.get_mut(&place)
}

/// What the capital of `player` holds of `good`; zero without a capital.
#[must_use]
pub fn held(world: &World, player: PlayerId, good: Good) -> i64 {
    world
        .players
        .get(&player)
        .and_then(|seat| seat.capital)
        .and_then(|place| world.universe.planets.get(&place))
        .map_or(0, |planet| planet.stock_of(good))
}

/// Takes `amount` of `good` from the capital of `player`; false (and nothing
/// taken) when it does not hold that much.
pub fn spend(world: &mut World, player: PlayerId, good: Good, amount: i64) -> bool {
    let Some(planet) = capital(world, player) else {
        return amount <= 0;
    };
    let stock = planet.stock.entry(good).or_default();
    if *stock < amount {
        return false;
    }
    *stock -= amount;
    true
}

/// Gives `amount` of `good` to the capital of `player`, if it has one.
pub fn credit(world: &mut World, player: PlayerId, good: Good, amount: i64) {
    if let Some(planet) = capital(world, player) {
        *planet.stock.entry(good).or_default() += amount;
    }
}

#[cfg(test)]
mod tests {
    use polis_config::{GameMs, Settings};

    use super::*;
    use crate::world::Command;

    #[test]
    fn the_capital_pays_and_earns() {
        let mut world = World::default();
        let settings = Settings::defaults();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        let lea = PlayerId(1);
        let start = held(&world, lea, Good::Adamant);
        assert!(start > 0);
        assert!(spend(&mut world, lea, Good::Adamant, start));
        assert_eq!(held(&world, lea, Good::Adamant), 0);
        assert!(!spend(&mut world, lea, Good::Adamant, 1));
        credit(&mut world, lea, Good::Adamant, 7);
        assert_eq!(held(&world, lea, Good::Adamant), 7);
        assert!(spend(&mut world, lea, Good::Adamant, 7));
        assert_eq!(held(&world, lea, Good::Adamant), 0);
        let nobody = PlayerId(9);
        assert_eq!(held(&world, nobody, Good::Adamant), 0);
        assert!(spend(&mut world, nobody, Good::Adamant, 0));
        assert!(!spend(&mut world, nobody, Good::Adamant, 1));
        credit(&mut world, nobody, Good::Adamant, 5);
        assert_eq!(held(&world, nobody, Good::Adamant), 0);
    }
}
