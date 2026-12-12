//! The world of a round, the commands of the players and the events they cause.
//!
//! Every change of the world is an event. The server appends the events to the
//! store in the same transaction as the command; the round archive, the admin
//! log of player actions and the Runden-Rewind are read from them.

use std::collections::BTreeMap;

use polis_config::{GameMs, Settings};

use crate::system::System;

/// The seat of a player in the round (1, 2, …).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct PlayerId(pub u32);

/// A player of the round.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Player {
    /// The name shown to the others.
    pub name: String,
    /// When the player joined.
    pub joined: GameMs,
}

/// A command of a system that is not modelled yet: the system and a verb.
/// Each system replaces it with typed commands when it is built.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Act {
    /// The system the command belongs to.
    pub system: System,
    /// What the player wants, such as `open-route`.
    pub verb: String,
}

/// What a player asks the world to do.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Command {
    /// Take a seat in the round.
    Join {
        /// The name shown to the others.
        name: String,
    },
    /// A command of a system.
    Act(Act),
}

/// What happened.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum EventKind {
    /// A player took a seat.
    Joined {
        /// The new seat.
        player: PlayerId,
        /// The name.
        name: String,
    },
}

/// An event with its place in the history.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Event {
    /// The number of the event in the round (1, 2, …).
    pub seq: u64,
    /// The game time it took effect.
    pub happened: GameMs,
    /// The version of the settings it was computed with.
    pub settings_version: u64,
    /// What happened.
    pub kind: EventKind,
}

/// Why the world refused a command.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    /// The system is not built yet.
    #[error("Noch nicht gebaut: {0:?}")]
    NotBuilt(System),
    /// The round is full.
    #[error("Die Runde ist voll")]
    RoundFull,
    /// A name is empty or taken.
    #[error("Dieser Name ist leer oder vergeben")]
    BadName,
}

/// The world of one round.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct World {
    /// The players by seat.
    pub players: BTreeMap<PlayerId, Player>,
    /// The number of the last event.
    pub seq: u64,
}

impl World {
    /// Applies `command` at the game time `moment` and returns its events.
    ///
    /// # Errors
    ///
    /// Refuses a command the rules do not allow, and every command of a system
    /// that is not built yet.
    pub fn apply(&mut self, settings: &Settings, moment: GameMs, command: &Command) -> Result<Vec<Event>, Refusal> {
        match command {
            Command::Join { name } => self.join(settings, moment, name),
            Command::Act(act) => Err(Refusal::NotBuilt(act.system)),
        }
    }

    /// The score of a player, once the systems that make it exist.
    #[must_use]
    pub fn score(&self, _player: PlayerId) -> Option<i64> {
        None
    }

    fn join(&mut self, settings: &Settings, moment: GameMs, name: &str) -> Result<Vec<Event>, Refusal> {
        let name = name.trim();
        if name.is_empty() || self.players.values().any(|player| player.name == name) {
            return Err(Refusal::BadName);
        }
        let limit = settings.value(polis_config::Param::RoundMaxPlayers, moment);
        if i64::try_from(self.players.len()).unwrap_or(i64::MAX) >= limit {
            return Err(Refusal::RoundFull);
        }
        let seat = self.players.keys().next_back().map_or(1, |last| last.0 + 1);
        let player = PlayerId(seat);
        self.players.insert(
            player,
            Player {
                name: name.to_owned(),
                joined: moment,
            },
        );
        Ok(vec![self.event(
            settings,
            moment,
            EventKind::Joined {
                player,
                name: name.to_owned(),
            },
        )])
    }

    fn event(&mut self, settings: &Settings, moment: GameMs, kind: EventKind) -> Event {
        self.seq += 1;
        Event {
            seq: self.seq,
            happened: moment,
            settings_version: settings.version(),
            kind,
        }
    }
}

#[cfg(test)]
mod tests {
    use polis_config::Param;

    use super::*;

    fn join(world: &mut World, settings: &Settings, name: &str) -> Result<Vec<Event>, Refusal> {
        world.apply(settings, GameMs(5), &Command::Join { name: name.to_owned() })
    }

    #[test]
    fn players_take_seats_in_order() {
        let mut world = World::default();
        let settings = Settings::defaults();
        let first = join(&mut world, &settings, " Lea ").unwrap();
        assert_eq!(
            first,
            vec![Event {
                seq: 1,
                happened: GameMs(5),
                settings_version: 0,
                kind: EventKind::Joined {
                    player: PlayerId(1),
                    name: "Lea".to_owned()
                }
            }]
        );
        let second = join(&mut world, &settings, "Tom").unwrap();
        assert_eq!(second[0].seq, 2);
        assert_eq!(
            second[0].kind,
            EventKind::Joined {
                player: PlayerId(2),
                name: "Tom".to_owned()
            }
        );
        assert_eq!(
            world.players[&PlayerId(1)],
            Player {
                name: "Lea".to_owned(),
                joined: GameMs(5)
            }
        );
    }

    #[test]
    fn a_name_is_needed_once() {
        let mut world = World::default();
        let settings = Settings::defaults();
        assert_eq!(join(&mut world, &settings, "  "), Err(Refusal::BadName));
        join(&mut world, &settings, "Lea").unwrap();
        assert_eq!(join(&mut world, &settings, "Lea"), Err(Refusal::BadName));
        assert_eq!(world.seq, 1);
    }

    #[test]
    fn the_round_has_a_limit_that_may_change_live() {
        let mut world = World::default();
        let mut settings = Settings::defaults();
        settings.change(Param::RoundMaxPlayers, 1, GameMs(0), true).unwrap();
        join(&mut world, &settings, "Lea").unwrap();
        assert_eq!(join(&mut world, &settings, "Tom"), Err(Refusal::RoundFull));
        settings.change(Param::RoundMaxPlayers, 2, GameMs(5), true).unwrap();
        let events = join(&mut world, &settings, "Tom").unwrap();
        assert_eq!(events[0].settings_version, 2);
    }

    #[test]
    fn a_system_that_is_not_built_refuses() {
        let mut world = World::default();
        let act = Act {
            system: System::Trade,
            verb: "open-route".to_owned(),
        };
        assert_eq!(
            world.apply(&Settings::defaults(), GameMs(0), &Command::Act(act)),
            Err(Refusal::NotBuilt(System::Trade))
        );
        assert_eq!(world.score(PlayerId(1)), None);
    }
}
