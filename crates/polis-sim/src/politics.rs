//! The political moves of the bots: answer demands and uprisings first, else
//! pass laws and hold feasts (mood and politics) or heed the council (court).

use polis_config::GameMs;
use polis_core::politics::{Answer, Law, Measure, Office, Order, Situation, orders, polity};
use polis_core::rng::Rng;
use polis_core::{Command, PlayerId, Settings, System, World};

const DEMAND_ANSWERS: &[Answer] = &[Answer::AllowPeople, Answer::Estates, Answer::PutDown];
const UPRISING_ANSWERS: &[Answer] = &[Answer::PutDown, Answer::AskGuild, Answer::Alone];

fn pick<T: Copy>(random: &mut Rng, items: &[T]) -> Option<T> {
    let bound = u64::try_from(items.len()).unwrap_or_default();
    if bound == 0 {
        return None;
    }
    let index = usize::try_from(random.below(bound)).unwrap_or_default();
    items.get(index).copied()
}

/// The order a bot of `player` gives in `system` (mood and politics or court).
#[must_use]
pub fn order(
    world: &World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    system: System,
    random: &mut Rng,
) -> Option<Order> {
    let places = orders::worlds_of(world, player);
    for place in &places {
        let answers = match polity(world, *place).situation {
            Some(Situation::Demand { .. }) => DEMAND_ANSWERS,
            Some(Situation::Uprising { .. }) => UPRISING_ANSWERS,
            None => continue,
        };
        return pick(random, answers).map(|answer| Order::Answer { world: *place, answer });
    }
    if system == System::Court {
        let office = pick(random, Office::ALL)?;
        if orders::proposal(world, settings, moment, player, office).is_some() {
            return Some(Order::Follow { office });
        }
        return Some(Order::Appoint { office });
    }
    // one more choice than there are laws: the last one is a feast
    let choice = usize::try_from(random.below(Law::ALL.len() as u64 + 1)).unwrap_or_default();
    let Some(statute) = Law::ALL.get(choice).copied() else {
        let place = pick(random, &places)?;
        return Some(Order::Measure {
            world: place,
            measure: Measure::Feast,
        });
    };
    let option = usize::try_from(random.below(statute.options().len() as u64)).unwrap_or_default();
    Some(Order::Enact { statute, option })
}

/// The command of the order, or `None` when the bot has nothing to order.
#[must_use]
pub fn command(
    world: &World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    system: System,
    random: &mut Rng,
) -> Option<Command> {
    order(world, settings, moment, player, system, random).map(|order| Command::Politics { player, order })
}

/// Notes in `seen` every uprising of `world`, by world and outbreak.
pub fn note_uprisings(world: &World, seen: &mut std::collections::BTreeSet<(String, GameMs)>) {
    for (place, stored) in &world.politics.worlds {
        if let Some(Situation::Uprising { since, .. }) = stored.situation {
            seen.insert((format!("{place:?}"), since));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joined() -> (World, Settings, PlayerId) {
        let settings = Settings::defaults();
        let mut world = World::default();
        let events = world
            .apply(&settings, GameMs(0), &Command::Join { name: "Bot".to_owned() })
            .expect("join");
        let player = events
            .iter()
            .find_map(|event| match event.kind {
                polis_core::EventKind::Joined { player, .. } => Some(player),
                _ => None,
            })
            .expect("joined");
        (world, settings, player)
    }

    #[test]
    fn a_quiet_realm_passes_laws_or_holds_feasts() {
        let (world, settings, player) = joined();
        let mut random = Rng::new(5);
        let (mut laws, mut feasts) = (0, 0);
        for _ in 0..400 {
            match order(&world, &settings, GameMs(0), player, System::MoodPolitics, &mut random) {
                Some(Order::Enact { .. }) => laws += 1,
                Some(Order::Measure { .. }) => feasts += 1,
                other => panic!("{other:?}"),
            }
        }
        assert!(feasts > 10 && laws > feasts * 4, "{laws} laws, {feasts} feasts");
    }

    #[test]
    fn an_uprising_is_answered_first() {
        let (mut world, settings, player) = joined();
        let place = orders::worlds_of(&world, player)[0];
        world.politics.make_mut().worlds.entry(place).or_default().situation = Some(Situation::Uprising {
            since: GameMs(0),
            deadline: GameMs(10),
            strength: 100,
        });
        let mut random = Rng::new(5);
        let order = order(&world, &settings, GameMs(0), player, System::Court, &mut random);
        assert!(matches!(order, Some(Order::Answer { answer, .. }) if UPRISING_ANSWERS.contains(&answer)));
        let mut seen = std::collections::BTreeSet::new();
        note_uprisings(&world, &mut seen);
        note_uprisings(&world, &mut seen);
        assert_eq!(seen.len(), 1);
    }

    #[test]
    fn the_court_follows_or_appoints() {
        let (world, settings, player) = joined();
        let mut random = Rng::new(7);
        let order = order(&world, &settings, GameMs(0), player, System::Court, &mut random);
        assert!(matches!(order, Some(Order::Follow { .. } | Order::Appoint { .. })));
    }
}
