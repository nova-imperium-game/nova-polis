//! The Runden-Rewind: the personal story cards of a finished round, derived
//! on read from its events, nothing stored (okf/architecture/round-and-clock.md,
//! as in nova-imperium okf/features/round-archive.md). Only facts that the
//! events prove; a card without facts is left out.

use polis_config::GameMs;

use crate::world::{Event, EventKind, PlayerId};

/// One card of the Rewind.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Card {
    /// The round and the player's part in it.
    Round {
        /// The game time from the start to the cutoff.
        length: GameMs,
        /// The game time the player joined.
        joined: GameMs,
        /// The players with a seat at the cutoff.
        participants: u32,
    },
    /// What the player built before the cutoff (only when they built).
    Buildings {
        /// The mines built.
        mines: i64,
        /// The ore they cost.
        ore_spent: i64,
    },
    /// The player's standing at the cutoff.
    Standing {
        /// The ore in store.
        ore: i64,
        /// The mines.
        mines: i64,
    },
}

/// The cards of `seat` for a round with these events. Empty for a round that
/// is not closed and for a seat that held no place at the cutoff. Events after
/// the cutoff (the game goes on until the next round) do not count.
#[must_use]
pub fn cards(events: &[Event], seat: PlayerId) -> Vec<Card> {
    let Some((cutoff, length, participants)) = events.iter().find_map(|event| match event.kind {
        EventKind::Closed { participants } => Some((event.seq, event.happened, participants)),
        _ => None,
    }) else {
        return Vec::new();
    };
    let before: Vec<&Event> = events.iter().filter(|event| event.seq <= cutoff).collect();
    let Some(standing) = before.iter().find_map(|event| match event.kind {
        EventKind::Standing { player, stock, mines } if player == seat => Some(Card::Standing { ore: stock, mines }),
        _ => None,
    }) else {
        return Vec::new();
    };
    let joined = before
        .iter()
        .find_map(|event| match event.kind {
            EventKind::Joined { player, .. } if player == seat => Some(event.happened),
            _ => None,
        })
        .unwrap_or_default();
    let (mines, ore_spent) = before
        .iter()
        .filter_map(|event| match event.kind {
            EventKind::Built { player, cost, .. } if player == seat => Some(cost),
            _ => None,
        })
        .fold((0, 0), |(count, spent), cost| (count + 1, spent + cost));
    let mut deck = vec![Card::Round {
        length,
        joined,
        participants,
    }];
    if mines > 0 {
        deck.push(Card::Buildings { mines, ore_spent });
    }
    deck.push(standing);
    deck
}

#[cfg(test)]
mod tests {
    use polis_config::Settings;

    use super::*;
    use crate::economy::Building;
    use crate::world::{Command, World};

    fn round() -> (World, Settings, Vec<Event>) {
        let mut world = World::default();
        let settings = Settings::defaults();
        let mut events = Vec::new();
        for (moment, name) in [(0, "Lea"), (3000, "Tom")] {
            let join = Command::Join { name: name.to_owned() };
            events.extend(world.apply(&settings, GameMs(moment), &join).unwrap());
        }
        let build = Command::Build {
            player: PlayerId(1),
            building: Building::Mine,
        };
        events.extend(world.apply(&settings, GameMs(4000), &build).unwrap());
        (world, settings, events)
    }

    #[test]
    fn a_running_round_has_no_cards() {
        let (_, _, events) = round();
        assert_eq!(cards(&events, PlayerId(1)), Vec::<Card>::new());
    }

    #[test]
    fn a_builder_gets_three_cards_from_the_facts() {
        let (mut world, settings, mut events) = round();
        events.extend(world.close(&settings, GameMs(10_000)));
        assert_eq!(
            cards(&events, PlayerId(1)),
            vec![
                Card::Round {
                    length: GameMs(10_000),
                    joined: GameMs(0),
                    participants: 2
                },
                Card::Buildings {
                    mines: 1,
                    ore_spent: 100
                },
                Card::Standing {
                    ore: 200 + 4 * 2 - 100 + 6 * 5,
                    mines: 1
                },
            ]
        );
    }

    #[test]
    fn who_built_nothing_gets_no_building_card_and_strangers_none() {
        let (mut world, settings, mut events) = round();
        events.extend(world.close(&settings, GameMs(10_000)));
        let tom = cards(&events, PlayerId(2));
        assert_eq!(tom.len(), 2);
        assert_eq!(
            tom[0],
            Card::Round {
                length: GameMs(10_000),
                joined: GameMs(3000),
                participants: 2
            }
        );
        assert_eq!(cards(&events, PlayerId(7)), Vec::<Card>::new());
    }

    #[test]
    fn what_happens_after_the_cutoff_does_not_count() {
        let (mut world, settings, mut events) = round();
        events.extend(world.close(&settings, GameMs(10_000)));
        let late = Command::Build {
            player: PlayerId(2),
            building: Building::Mine,
        };
        events.extend(world.apply(&settings, GameMs(11_000), &late).unwrap());
        assert_eq!(cards(&events, PlayerId(2)).len(), 2);
    }

    #[test]
    fn the_cards_serialize_with_their_kind() {
        let card = Card::Buildings {
            mines: 2,
            ore_spent: 250,
        };
        assert_eq!(
            serde_json::to_value(card).unwrap(),
            serde_json::json!({ "kind": "buildings", "mines": 2, "ore_spent": 250 })
        );
    }
}
