//! The world of a round, the commands of the players and the events they cause.
//!
//! Every change of the world is an event. The server appends the events to the
//! store in the same transaction as the command; the round archive, the admin
//! log of player actions and the Runden-Rewind are read from them.

use std::collections::BTreeMap;

use polis_config::{GameMs, Param, Settings};

use crate::economy::{Building, HomeWorld, ticks_between};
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
    /// The home world.
    pub home: HomeWorld,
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
    /// Put a building on the home world.
    Build {
        /// Who builds.
        player: PlayerId,
        /// What.
        building: Building,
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
    /// A player put up a building.
    Built {
        /// Who built.
        player: PlayerId,
        /// What.
        building: Building,
        /// Its level after building.
        level: i64,
        /// The ore it cost.
        cost: i64,
    },
    /// The standing of a player when the admin closed the round, so that the
    /// archive and the Runden-Rewind read facts, not a later state.
    Standing {
        /// The seat.
        player: PlayerId,
        /// The ore in store at the cutoff.
        stock: i64,
        /// The mines at the cutoff.
        mines: i64,
    },
    /// The admin closed the round; the game goes on until the next round.
    Closed {
        /// The players with a seat at the cutoff.
        participants: u32,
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
    /// The seat does not exist.
    #[error("Diesen Spieler gibt es nicht")]
    UnknownPlayer,
    /// Every slot for the building is taken.
    #[error("Kein Bauplatz mehr frei")]
    NoSlot,
    /// The ore does not reach.
    #[error("Zu wenig Erz: {cost} nötig, {stock} da")]
    TooExpensive {
        /// What it costs.
        cost: i64,
        /// What is in store.
        stock: i64,
    },
}

/// The world of one round.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct World {
    /// The players by seat.
    pub players: BTreeMap<PlayerId, Player>,
    /// The number of the last event.
    pub seq: u64,
    /// The end of the last tick that yielded.
    pub settled: GameMs,
}

impl World {
    /// Applies `command` at the game time `moment` and returns its events.
    ///
    /// # Errors
    ///
    /// Refuses a command the rules do not allow, and every command of a system
    /// that is not built yet.
    pub fn apply(&mut self, settings: &Settings, moment: GameMs, command: &Command) -> Result<Vec<Event>, Refusal> {
        self.advance(settings, moment);
        match command {
            Command::Join { name } => self.join(settings, moment, name),
            Command::Build { player, building } => self.build(settings, moment, *player, *building),
            Command::Act(act) => Err(Refusal::NotBuilt(act.system)),
        }
    }

    /// Lets every tick that ends by `until` yield. A tick takes the numbers
    /// valid at its start; production is no event, it follows from the time.
    pub fn advance(&mut self, settings: &Settings, until: GameMs) {
        loop {
            let tick = settings.value(Param::ClockTickMs, self.settled);
            let ticks = ticks_between(self.settled, until, settings.next_change_after(self.settled), tick);
            if ticks == 0 {
                return;
            }
            for player in self.players.values_mut() {
                let gained = player.home.output(settings, self.settled).saturating_mul(ticks);
                player.home.ore = player.home.ore.saturating_add(gained);
            }
            self.settled = GameMs(self.settled.0 + ticks * tick);
        }
    }

    /// The world as it stands at `moment`, without changing this one.
    #[must_use]
    pub fn as_of(&self, settings: &Settings, moment: GameMs) -> Self {
        let mut later = self.clone();
        later.advance(settings, moment);
        later
    }

    /// Closes the round at `moment`: one `Standing` per player, then
    /// `Closed`. The world itself goes on; the events are the cutoff.
    pub fn close(&mut self, settings: &Settings, moment: GameMs) -> Vec<Event> {
        self.advance(settings, moment);
        let standings: Vec<EventKind> = self
            .players
            .iter()
            .map(|(seat, player)| EventKind::Standing {
                player: *seat,
                stock: player.home.ore,
                mines: player.home.mines,
            })
            .collect();
        let participants = u32::try_from(standings.len()).unwrap_or(u32::MAX);
        let mut events: Vec<Event> = standings
            .into_iter()
            .map(|kind| self.event(settings, moment, kind))
            .collect();
        events.push(self.event(settings, moment, EventKind::Closed { participants }));
        events
    }

    /// The score of a player, once the systems that make it exist.
    #[must_use]
    pub fn score(&self, _player: PlayerId) -> Option<i64> {
        None
    }

    fn join(&mut self, settings: &Settings, moment: GameMs, name: &str) -> Result<Vec<Event>, Refusal> {
        let name = name.trim();
        let longest = settings.value(Param::RoundNameMaxChars, moment);
        let length = i64::try_from(name.chars().count()).unwrap_or(i64::MAX);
        if name.is_empty() || length > longest || self.players.values().any(|player| player.name == name) {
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
                home: HomeWorld::founded(settings, moment),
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

    fn build(
        &mut self,
        settings: &Settings,
        moment: GameMs,
        player: PlayerId,
        building: Building,
    ) -> Result<Vec<Event>, Refusal> {
        let home = &mut self.players.get_mut(&player).ok_or(Refusal::UnknownPlayer)?.home;
        if !home.has_slot(building, settings, moment) {
            return Err(Refusal::NoSlot);
        }
        let cost = home.cost(building, settings, moment);
        if home.ore < cost {
            return Err(Refusal::TooExpensive { cost, stock: home.ore });
        }
        home.ore -= cost;
        home.raise(building);
        let level = home.level(building);
        Ok(vec![self.event(
            settings,
            moment,
            EventKind::Built {
                player,
                building,
                level,
                cost,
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
                joined: GameMs(5),
                home: HomeWorld { ore: 200, mines: 0 }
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
        let mut short = Settings::defaults();
        short.change(Param::RoundNameMaxChars, 3, GameMs(0), true).unwrap();
        assert!(join(&mut world, &short, "Töm").is_ok(), "letters, not bytes");
        assert_eq!(join(&mut world, &short, "Tomm"), Err(Refusal::BadName));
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

    fn build(world: &mut World, settings: &Settings, moment: i64) -> Result<Vec<Event>, Refusal> {
        world.apply(
            settings,
            GameMs(moment),
            &Command::Build {
                player: PlayerId(1),
                building: Building::Mine,
            },
        )
    }

    #[test]
    fn every_tick_yields_ore() {
        let mut world = World::default();
        let settings = Settings::defaults();
        join(&mut world, &settings, "Lea").unwrap();
        assert_eq!(world.settled, GameMs(0), "the ticks keep the grid of the round");
        world.advance(&settings, GameMs(999));
        assert_eq!(world.players[&PlayerId(1)].home.ore, 200);
        world.advance(&settings, GameMs(1000));
        assert_eq!(world.players[&PlayerId(1)].home.ore, 202);
        assert_eq!(world.settled, GameMs(1000));
        let later = world.as_of(&settings, GameMs(10_500));
        assert_eq!(later.players[&PlayerId(1)].home.ore, 220);
        assert_eq!(world.players[&PlayerId(1)].home.ore, 202, "at() changes nothing");
    }

    #[test]
    fn a_change_of_the_numbers_applies_from_its_tick_on() {
        let mut world = World::default();
        let mut settings = Settings::defaults();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        settings
            .change(Param::EconomyBaseOutput, 10, GameMs(2500), true)
            .unwrap();
        settings.change(Param::ClockTickMs, 500, GameMs(2500), true).unwrap();
        world.advance(&settings, GameMs(4000));
        // ticks 0-1000-2000-3000 at 2 ore, then 3000-3500-4000 at 10 ore
        assert_eq!(world.players[&PlayerId(1)].home.ore, 200 + 3 * 2 + 2 * 10);
        assert_eq!(world.settled, GameMs(4000));
    }

    #[test]
    fn a_mine_costs_ore_and_yields_more() {
        let mut world = World::default();
        let mut settings = Settings::defaults();
        join(&mut world, &settings, "Lea").unwrap();
        let events = build(&mut world, &settings, 5).unwrap();
        assert_eq!(
            events[0].kind,
            EventKind::Built {
                player: PlayerId(1),
                building: Building::Mine,
                level: 1,
                cost: 100
            }
        );
        assert_eq!(events[0].seq, 2);
        assert_eq!(world.players[&PlayerId(1)].home, HomeWorld { ore: 100, mines: 1 });
        assert_eq!(
            build(&mut world, &settings, 5),
            Err(Refusal::TooExpensive { cost: 150, stock: 100 })
        );
        world.advance(&settings, GameMs(10_000));
        assert_eq!(world.players[&PlayerId(1)].home.ore, 150);
        assert!(build(&mut world, &settings, 10_005).is_ok());
        assert_eq!(world.players[&PlayerId(1)].home, HomeWorld { ore: 0, mines: 2 });
        settings
            .change(Param::EconomyMineSlots, 2, GameMs(10_005), true)
            .unwrap();
        assert_eq!(build(&mut world, &settings, 10_005), Err(Refusal::NoSlot));
        let stranger = Command::Build {
            player: PlayerId(9),
            building: Building::Mine,
        };
        assert_eq!(
            world.apply(&settings, GameMs(10_005), &stranger),
            Err(Refusal::UnknownPlayer)
        );
    }

    #[test]
    fn the_close_records_every_standing_and_the_world_goes_on() {
        let mut world = World::default();
        let settings = Settings::defaults();
        join(&mut world, &settings, "Lea").unwrap();
        join(&mut world, &settings, "Tom").unwrap();
        build(&mut world, &settings, 5).unwrap();
        let events = world.close(&settings, GameMs(2000));
        let kinds: Vec<EventKind> = events.iter().map(|event| event.kind.clone()).collect();
        assert_eq!(
            kinds,
            vec![
                EventKind::Standing {
                    player: PlayerId(1),
                    stock: 100 + 2 * 5,
                    mines: 1
                },
                EventKind::Standing {
                    player: PlayerId(2),
                    stock: 200 + 2 * 2,
                    mines: 0
                },
                EventKind::Closed { participants: 2 },
            ]
        );
        assert_eq!(events.iter().map(|event| event.seq).collect::<Vec<_>>(), vec![4, 5, 6]);
        assert!(events.iter().all(|event| event.happened == GameMs(2000)));
        let tom = Command::Build {
            player: PlayerId(2),
            building: Building::Mine,
        };
        assert!(world.apply(&settings, GameMs(2000), &tom).is_ok(), "the game goes on");
        assert_eq!(
            World::default().close(&settings, GameMs(0))[0].kind,
            EventKind::Closed { participants: 0 }
        );
    }

    #[test]
    fn the_refusals_speak_german() {
        assert_eq!(
            Refusal::TooExpensive { cost: 150, stock: 100 }.to_string(),
            "Zu wenig Erz: 150 nötig, 100 da"
        );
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
