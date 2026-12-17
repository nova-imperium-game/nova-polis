//! The loop bot of G14 (`sim:trade-loop-sink`, issue #443): it only runs
//! round trips of trade. It buys Promethium at the Börse with Adamant, carries
//! it on a route to the nearest foreign market, takes the proceeds home at
//! once and buys again. What it puts in and gets back is kept in a
//! `LoopLedger` at the base worth of the goods; production and every other
//! income are left out.

use polis_config::{GameMs, Param, Settings};
use polis_core::trade::{Errand, Leg, Target, Terms, TradeCommand, exchange, routes};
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
    /// A route was opened; it arrives in the market at this moment.
    Opened(Option<GameMs>),
    /// A route closes: the worth back home and when the trip it brings
    /// home arrived in the market.
    Home {
        /// The proceeds and the unsold goods, at base worth.
        back: i64,
        /// When the sale took place.
        arrived: Option<GameMs>,
    },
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
    /// The Adamant of the round trip that is still running.
    open_stake: i64,
    /// When the route of the running round trip arrives in the market.
    arrives: Option<GameMs>,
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
            Command::Trade(TradeCommand::CloseRoute { route, .. }) => match world.trade.routes.get(route) {
                Some(found) => match found.stage {
                    Leg::Inbound { proceeds, returned, .. } => Seen::Home {
                        back: proceeds + terms.worth_of(found.good, returned),
                        arrived: found.last.as_ref().map(|trip| trip.arrived),
                    },
                    Leg::Outbound { .. } => Seen::Nothing,
                },
                None => Seen::Nothing,
            },
            Command::Trade(TradeCommand::OpenRoute { from, target, .. }) => Seen::Opened(
                routes::leg_ms(world, &terms, *from, target, false).map(|travel| GameMs(moment.0 + travel)),
            ),
            _ => Seen::Nothing,
        }
    }

    /// Books what `look` saw when the rules took the command.
    pub fn note(&mut self, seen: &Seen, taken: bool) {
        if !taken {
            return;
        }
        match *seen {
            Seen::Comes { staked, comes, .. } => {
                self.ledger.staked += staked;
                self.bought = comes;
                self.open_stake = staked;
            }
            Seen::Opened(arrives) => {
                self.bought = 0;
                self.arrives = arrives;
            }
            Seen::Home { back, arrived } => {
                self.ledger.returned += back;
                // the route came home and loaded again between two steps:
                // proceeds went by unbooked and other goods were sold
                if arrived.is_none() || arrived != self.arrives {
                    self.ledger.unseen += 1;
                }
                self.open_stake = 0;
                self.arrives = None;
            }
            Seen::Nothing => {}
        }
    }

    /// The ledger at the end of the round: a round trip that is still
    /// running is left out on both sides, since its goods have no price yet.
    #[must_use]
    pub fn closed(&self) -> LoopLedger {
        LoopLedger {
            staked: self.ledger.staked - self.open_stake,
            ..self.ledger
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bots::Strategy;
    use crate::round::{RunSpec, play_seated};
    use polis_core::Place;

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
            assert_eq!(ledger.unseen, 0, "every homecoming seen: {ledger:?}");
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
        assert_eq!(bot.closed(), LoopLedger::default(), "a running round trip is left out");
        bot.note(&Seen::Opened(Some(GameMs(5))), true);
        bot.note(
            &Seen::Home {
                back: 8,
                arrived: Some(GameMs(5)),
            },
            true,
        );
        assert_eq!(
            bot.closed(),
            LoopLedger {
                staked: 10,
                returned: 8,
                unseen: 0
            }
        );
    }

    #[test]
    fn a_trip_the_bot_did_not_open_is_marked_unseen() {
        let mut bot = LoopBot::default();
        bot.note(
            &Seen::Comes {
                staked: 10,
                comes: 9,
                worth: 9,
            },
            true,
        );
        bot.note(&Seen::Opened(Some(GameMs(5))), true);
        // the route came home unseen, loaded again and sold at 9
        bot.note(
            &Seen::Home {
                back: 8,
                arrived: Some(GameMs(9)),
            },
            true,
        );
        assert_eq!(bot.closed().unseen, 1);
    }

    fn table() -> (World, Settings, Place) {
        let settings = Settings::defaults();
        let mut world = World::default();
        for name in ["Eins", "Zwei", "Drei"] {
            world
                .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        let capital = world.players[&PlayerId(1)].capital.unwrap();
        (world, settings, capital)
    }

    fn flight(owner: PlayerId, errand: Errand, from: Place) -> polis_core::trade::Flight {
        polis_core::trade::Flight {
            owner,
            errand,
            from,
            destination: from,
            good: Good::Promethium,
            amount: 1,
            freighters: 1,
            departed: GameMs(0),
            arrives: GameMs(1),
            recalled: false,
            abandoned: None,
        }
    }

    #[test]
    fn a_bot_with_nothing_to_give_has_no_command() {
        let (mut world, settings, capital) = table();
        let bot = LoopBot::default();
        let first = bot.command(&world, &settings, GameMs(0), PlayerId(1));
        assert!(matches!(
            first,
            Some(Command::Trade(TradeCommand::Exchange { amount, .. })) if amount > 0
        ));
        world
            .universe
            .planets
            .get_mut(&capital)
            .unwrap()
            .stock
            .insert(Good::Adamant, 0);
        assert_eq!(bot.command(&world, &settings, GameMs(0), PlayerId(1)), None);
    }

    #[test]
    fn only_its_own_flight_of_the_exchange_holds_the_bot_back() {
        let (mut world, settings, capital) = table();
        let bot = LoopBot::default();
        let steps = |world: &World| bot.command(world, &settings, GameMs(0), PlayerId(1));
        assert!(steps(&world).is_some());
        for (number, owner, errand) in [
            (1, PlayerId(2), Errand::Exchange),
            (2, PlayerId(1), Errand::Shipment),
            (3, PlayerId(2), Errand::Supply),
        ] {
            world.trade.flights.insert(number, flight(owner, errand, capital));
            assert!(steps(&world).is_some(), "flight {number} is not its own exchange");
        }
        world
            .trade
            .flights
            .insert(4, flight(PlayerId(1), Errand::Exchange, capital));
        assert_eq!(steps(&world), None);
    }

    #[test]
    fn a_route_opened_at_a_moment_arrives_a_trip_later() {
        let (world, settings, capital) = table();
        let market = crate::trade_bot::nearest_market(&world, PlayerId(1), capital).unwrap();
        let moment = GameMs(7_000);
        let open = Command::Trade(TradeCommand::OpenRoute {
            player: PlayerId(1),
            from: capital,
            target: Target::World(market),
            good: Good::Promethium,
            cargo: 1,
        });
        let travel = routes::leg_ms(
            &world,
            &Terms::new(&settings, moment),
            capital,
            &Target::World(market),
            false,
        )
        .unwrap();
        assert!(travel > 0);
        assert_eq!(
            LoopBot::look(&world, &settings, moment, &open),
            Seen::Opened(Some(GameMs(7_000 + travel)))
        );
    }

    #[test]
    fn a_route_that_closes_brings_back_its_proceeds_and_its_unsold_goods() {
        let (mut world, settings, capital) = table();
        let market = crate::trade_bot::nearest_market(&world, PlayerId(1), capital).unwrap();
        world.trade.routes.insert(
            1,
            polis_core::trade::Route {
                owner: PlayerId(1),
                name: "Probe".to_owned(),
                from: capital,
                target: Target::World(market),
                good: Good::Promethium,
                load: 5,
                freighters: 1,
                escorted: false,
                detour: false,
                insured: false,
                stage: Leg::Inbound {
                    returns: GameMs(9),
                    proceeds: 100,
                    returned: 4,
                },
                last: None,
            },
        );
        let close = Command::Trade(TradeCommand::CloseRoute {
            player: PlayerId(1),
            route: 1,
        });
        let unsold = Terms::new(&settings, GameMs(0)).worth_of(Good::Promethium, 4);
        assert!(unsold > 0);
        assert_eq!(
            LoopBot::look(&world, &settings, GameMs(0), &close),
            Seen::Home {
                back: 100 + unsold,
                arrived: None
            }
        );
    }
}
