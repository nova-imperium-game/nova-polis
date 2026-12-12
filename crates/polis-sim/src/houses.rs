//! The bots of the houses, the succession and influence (B5): what a bot does
//! when its strategy picks one of these systems.

use polis_config::{GameMs, Settings};
use polis_core::houses::{Candidate, Deal, HouseCommand, Reunion};
use polis_core::influence::{self, BeaconKind, InfluenceCommand, Level};
use polis_core::rng::Rng;
use polis_core::{Command, PlayerId, System, World};

fn one_of<T: Copy>(random: &mut Rng, choices: &[T]) -> Option<T> {
    let count = u64::try_from(choices.len()).ok().filter(|count| *count > 0)?;
    choices.get(usize::try_from(random.below(count)).ok()?).copied()
}

/// The command of a bot in `system`, if it is one of these systems and the
/// bot finds something to do.
#[must_use]
pub fn decide(
    system: System,
    world: &World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    random: &mut Rng,
) -> Option<Command> {
    match system {
        System::Relations => relations(world, player, random).map(Command::Houses),
        System::Succession => succession(world, player, random).map(Command::Houses),
        System::Influence => influence_step(world, settings, moment, player, random).map(Command::Influence),
        _ => None,
    }
}

fn relations(world: &World, player: PlayerId, random: &mut Rng) -> Option<HouseCommand> {
    let realm = world.houses.realms.get(&player)?;
    if let Some((house, _)) = realm.houses.iter().find(|(_, relation)| relation.plea.is_some()) {
        let agree = random.below(1 + 1) == 0;
        return Some(HouseCommand::Answer {
            player,
            house: *house,
            agree,
        });
    }
    let houses: Vec<_> = realm.houses.keys().copied().collect();
    let house = one_of(random, &houses)?;
    let deal: Deal = one_of(random, Deal::open_to(&realm.houses[&house]))?;
    Some(HouseCommand::Deal { player, house, deal })
}

fn succession(world: &World, player: PlayerId, random: &mut Rng) -> Option<HouseCommand> {
    let realm = world.houses.realms.get(&player)?;
    if !realm.seceded.is_empty() {
        let reunion = one_of(random, Reunion::ALL)?;
        return Some(HouseCommand::Reunite { player, reunion });
    }
    if realm.heir.is_some() {
        return None;
    }
    let candidate = one_of(random, Candidate::ALL)?;
    Some(HouseCommand::NameHeir { player, candidate })
}

fn influence_step(
    world: &World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    random: &mut Rng,
) -> Option<InfluenceCommand> {
    if let Some(corridor) = world
        .influence
        .corridors
        .iter()
        .position(|corridor| corridor.owner == player && corridor.plundered && !corridor.escorted)
    {
        return Some(InfluenceCommand::Escort { player, corridor });
    }
    let reached: Vec<_> = influence::reach(world, settings, moment, player).into_keys().collect();
    let beacon_spot: Vec<_> = reached
        .iter()
        .copied()
        .filter(|system| {
            !world.influence.beacons.contains_key(system)
                && influence::standing(world, settings, moment, player, *system).level >= Level::Say
        })
        .collect();
    if random.below(1 + 1 + 1) == 0
        && let Some(system) = one_of(random, &beacon_spot)
    {
        let kind = one_of(random, BeaconKind::ALL)?;
        return Some(InfluenceCommand::BuildBeacon { player, system, kind });
    }
    let from = one_of(random, &reached)?;
    let known: Vec<_> = world
        .universe
        .knowledge
        .get(&player)?
        .iter()
        .copied()
        .filter(|system| system.galaxy == from.galaxy && !reached.contains(system))
        .collect();
    let until = one_of(random, &known)?;
    Some(InfluenceCommand::OpenCorridor { player, from, until })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bot_names_an_heir_and_opens_corridors() {
        let settings = Settings::defaults();
        let mut world = World::default();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Bot".to_owned() })
            .unwrap();
        let mut random = Rng::new(7);
        let named = decide(
            System::Succession,
            &world,
            &settings,
            GameMs(0),
            PlayerId(1),
            &mut random,
        );
        assert!(named.is_none(), "no realm before the first command settles it");
        let world = world.as_of(&settings, GameMs(0));
        let named = decide(
            System::Succession,
            &world,
            &settings,
            GameMs(0),
            PlayerId(1),
            &mut random,
        );
        assert!(matches!(named, Some(Command::Houses(HouseCommand::NameHeir { .. }))));
        let opened = decide(
            System::Influence,
            &world,
            &settings,
            GameMs(0),
            PlayerId(1),
            &mut random,
        );
        assert!(matches!(opened, Some(Command::Influence(_))), "{opened:?}");
        assert!(decide(System::Trade, &world, &settings, GameMs(0), PlayerId(1), &mut random).is_none());
    }
}
