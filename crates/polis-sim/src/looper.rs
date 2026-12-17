//! The loop bot of G14 (`sim:trade-loop-sink`, issue #443): it only runs
//! round trips of trade. It buys Promethium at the Börse with Adamant, carries
//! it on a route to the nearest foreign market, takes the proceeds home at
//! once and buys again. What it puts in and gets back is kept in a
//! `LoopLedger` at the base worth of the goods; production and every other
//! income are left out.

use polis_config::{GameMs, Param, Settings};
use polis_core::trade::{Errand, Leg, Target, Terms, TradeCommand, exchange};
use polis_core::{Command, Good, PlayerId, World};

use crate::round::LoopLedger;

/// What a command of a loop bot is about, before the rules took it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    /// A purchase at the Börse: Adamant given, Promethium that comes, and
    /// its base worth.
    Comes {
        /// Adamant given, at base worth.
        staked: i64,
        /// Promethium that comes.
        comes: i64,
        /// What it is worth at base.
        worth: i64,
    },
    /// A route was opened.
    Opened,
    /// A route closes with this much worth back home.
    Home(i64),
    /// Nothing to book.
    Nothing,
}

/// The state of one loop bot.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LoopBot {
    /// What it put in and what came back so far.
    pub ledger: LoopLedger,
    /// Promethium bought at the Börse and not yet on a route.
    bought: i64,
    /// The base worth of the goods of the running round trip.
    held: i64,
}

impl LoopBot {
    /// The command of this step, if the round trip has one.
    #[must_use]
    pub fn command(&self, world: &World, settings: &Settings, moment: GameMs, player: PlayerId) -> Option<Command> {
        let capital = world.players.get(&player)?.capital?;
        let route = world.trade.routes.iter().find(|(_, route)| route.owner == player);
        if let Some((id, route)) = route {
            // the sale is done: the proceeds come home at once
            return matches!(route.stage, Leg::Inbound { .. })
                .then_some(Command::Trade(TradeCommand::CloseRoute { player, route: *id }));
        }
        let underway = world
            .trade
            .flights
            .values()
            .any(|flight| flight.owner == player && flight.errand == Errand::Exchange);
        if underway {
            return None;
        }
        if self.bought > 0 {
            return Some(Command::Trade(TradeCommand::OpenRoute {
                player,
                from: capital,
                target: Target::World(crate::trade_bot::nearest_market(world, player, capital)?),
                good: Good::Promethium,
                cargo: self.bought,
            }));
        }
        let stock = world.universe.planets.get(&capital)?.stock_of(Good::Adamant);
        let amount = settings.value(Param::TradeFreighterCapacity, moment).min(stock);
        (amount > 0).then_some(Command::Trade(TradeCommand::Exchange {
            player,
            world: capital,
            give: Good::Adamant,
            take: Good::Promethium,
            amount,
        }))
    }

    /// What the world holds that a command is about, looked at before the
    /// rules move it.
    #[must_use]
    pub fn look(world: &World, settings: &Settings, moment: GameMs, command: &Command) -> Seen {
        let terms = Terms::new(settings, moment);
        match command {
            Command::Trade(TradeCommand::Exchange { give, take, amount, .. }) => {
                let comes = exchange::quote(world, &terms, *give, *take, *amount);
                Seen::Comes {
                    staked: terms.worth_of(*give, *amount),
                    comes,
                    worth: terms.worth_of(*take, comes),
                }
            }
            Command::Trade(TradeCommand::CloseRoute { route, .. }) => {
                match world.trade.routes.get(route).map(|found| &found.stage) {
                    Some(Leg::Inbound { proceeds, returned, .. }) => {
                        Seen::Home(proceeds + terms.worth_of(Good::Promethium, *returned))
                    }
                    _ => Seen::Nothing,
                }
            }
            Command::Trade(TradeCommand::OpenRoute { .. }) => Seen::Opened,
            _ => Seen::Nothing,
        }
    }

    /// Books what `look` saw when the rules took the command.
    pub fn note(&mut self, seen: &Seen, taken: bool) {
        if !taken {
            return;
        }
        match *seen {
            Seen::Comes { staked, comes, worth } => {
                self.ledger.staked += staked;
                self.bought = comes;
                self.held = worth;
            }
            Seen::Opened => self.bought = 0,
            Seen::Home(back) => {
                self.ledger.returned += back;
                self.held = 0;
            }
            Seen::Nothing => {}
        }
    }

    /// The ledger at the end of the round: what is still unsold or on the way
    /// counts as returned, at its base worth.
    #[must_use]
    pub fn closed(&self) -> LoopLedger {
        LoopLedger {
            staked: self.ledger.staked,
            returned: self.ledger.returned + self.held,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bots::Strategy;
    use crate::round::{RunSpec, play_seated};

    #[test]
    fn a_loop_bot_stakes_adamant_and_gets_back_less() {
        let spec = RunSpec {
            rounds: 1,
            players: 6,
            steps_per_day: 4,
            seed: 3,
        };
        let log = play_seated(&spec, 3, &[Strategy::Looper, Strategy::Trader]);
        let ledgers: Vec<_> = log.loop_ledgers.values().collect();
        assert_eq!(ledgers.len(), 3, "every other seat is a loop bot");
        for ledger in ledgers {
            assert!(ledger.staked > 0, "{ledger:?}");
            assert!(ledger.returned > 0, "{ledger:?}");
            assert!(ledger.returned < ledger.staked, "{ledger:?}");
        }
    }

    #[test]
    fn nothing_is_booked_for_a_command_the_rules_refused() {
        let mut bot = LoopBot::default();
        bot.note(
            &Seen::Comes {
                staked: 10,
                comes: 9,
                worth: 9,
            },
            false,
        );
        assert_eq!(bot, LoopBot::default());
        bot.note(
            &Seen::Comes {
                staked: 10,
                comes: 9,
                worth: 9,
            },
            true,
        );
        assert_eq!(
            bot.closed(),
            LoopLedger {
                staked: 10,
                returned: 9
            }
        );
        bot.note(&Seen::Opened, true);
        bot.note(&Seen::Home(8), true);
        assert_eq!(
            bot.closed(),
            LoopLedger {
                staked: 10,
                returned: 8
            }
        );
    }
}
