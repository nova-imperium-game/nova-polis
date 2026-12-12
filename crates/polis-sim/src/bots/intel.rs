//! The bot of scouting and espionage: explores unknown systems, spies on
//! foreign worlds it can see, guards its own worlds and shares the traces it
//! found (okf/features/intel.md).

use polis_core::intel::{self, Guard, IntelCommand, Sight, TRACES, Target};
use polis_core::rng::Rng;
use polis_core::{Command, GameMs, Place, PlayerId, SystemRef, World};

fn pick<T: Copy>(random: &mut Rng, items: &[T]) -> Option<T> {
    let index = usize::try_from(random.below(u64::try_from(items.len()).unwrap_or(0))).unwrap_or(0);
    items.get(index).copied()
}

/// What the bot tries.
#[derive(Clone, Copy, Debug)]
enum Choice {
    Explore,
    Spy,
    Guard,
    Share,
}

const CHOICES: &[Choice] = &[Choice::Explore, Choice::Spy, Choice::Guard, Choice::Share];

/// A command of scouting for `player`, if one makes sense.
pub fn decide(world: &World, player: PlayerId, moment: GameMs, random: &mut Rng) -> Option<Command> {
    let send = |target| IntelCommand::Send { player, target };
    let home = world.players.get(&player)?.capital?;
    let choice = match pick(random, CHOICES)? {
        Choice::Explore => {
            let unknown: Vec<SystemRef> = world
                .universe
                .systems
                .keys()
                .copied()
                .filter(|system| system.galaxy == home.galaxy && !world.universe.knows(player, *system))
                .collect();
            send(Target::System(pick(random, &unknown)?))
        }
        Choice::Spy => {
            let foreign: Vec<Place> = world
                .universe
                .planets
                .iter()
                .filter(|(place, planet)| {
                    planet.owner.is_some_and(|owner| owner != player)
                        && intel::sight(world, player, place.system_ref(), moment) != Sight::Hidden
                })
                .map(|(place, _)| *place)
                .collect();
            send(Target::World(pick(random, &foreign)?))
        }
        Choice::Guard if world.intel.guard_of(player) == Guard::Off => IntelCommand::Guard {
            player,
            guard: Guard::Watch,
        },
        Choice::Guard | Choice::Share => {
            let shareable: Vec<&str> = TRACES
                .iter()
                .filter(|trace| {
                    trace.needs.is_empty()
                        && world.intel.traces.found_by(player, trace.id)
                        && !world.intel.traces.shared.contains_key(trace.id)
                })
                .map(|trace| trace.id)
                .collect();
            IntelCommand::ShareTrace {
                player,
                trace: pick(random, &shareable)?.to_owned(),
            }
        }
    };
    Some(Command::Intel(choice))
}

#[cfg(test)]
mod tests {
    use polis_core::Settings;

    use super::*;

    #[test]
    fn the_bot_finds_something_to_do_in_a_fresh_round() {
        let settings = Settings::defaults();
        let mut world = World::default();
        for name in ["A", "B"] {
            world
                .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        let mut random = Rng::new(5);
        let mut accepted = 0;
        for step in 0..40 {
            if let Some(command) = decide(&world, PlayerId(1), GameMs(step), &mut random)
                && world.apply(&settings, GameMs(step), &command).is_ok()
            {
                accepted += 1;
            }
        }
        assert!(accepted > 0);
        assert!(decide(&world, PlayerId(9), GameMs(0), &mut random).is_none());
    }
}
