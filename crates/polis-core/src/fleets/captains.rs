//! Free captains (okf/features/fleets-battle.md, „Free captains“; study
//! sections 90 and 91): fleets for hire. A realm hires a captain for one
//! term; the captain's fleet then obeys it like its own. Its loyalty is the
//! contract: another realm may bid more, and at the end of the term the
//! captain goes to the higher bid, never in a battle or on the way. Each
//! realm holds only a few contracts and bids at once, so money alone does not
//! decide a war.

use std::collections::BTreeMap;

use polis_config::{GameMs, Param};

use super::design::{Hull, Rules};
use super::marque::pay_adamant;
use super::{FleetEvent, FleetRefusal, Focus, Model, Navy, Stage, Stance, Task};
use crate::universe::{Place, Universe};
use crate::world::PlayerId;

/// The names the captains go by, in the order they offer themselves.
const NAMES: &[&str] = &[
    "Vask Orrin",
    "Mira Teld",
    "Juno Karr",
    "Ises Brand",
    "Taro Fenn",
    "Ulla Rask",
];

/// The contract of a hired captain.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Contract {
    /// The realm it serves.
    pub player: PlayerId,
    /// The fleet it leads.
    pub fleet: u32,
    /// When the term ends.
    pub until: GameMs,
    /// The pay of the term (Adamant).
    pub wage: i64,
}

/// A bid of another realm for the next term.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Bid {
    /// The realm that bids.
    pub player: PlayerId,
    /// The pay it offers for a term (Adamant).
    pub wage: i64,
    /// The world that pays and becomes the fleet's home.
    pub home: Place,
}

/// A free captain.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Captain {
    /// The name.
    pub name: String,
    /// The ships while free (a hired captain's ships are its fleet's).
    pub ships: BTreeMap<Model, i64>,
    /// The contract, if hired.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract: Option<Contract>,
    /// The best bid for the next term.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub best_bid: Option<Bid>,
}

/// A command about free captains.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CaptainCommand {
    /// Hire a free captain for one term.
    Hire {
        /// Who.
        player: PlayerId,
        /// The captain.
        captain: u32,
    },
    /// Bid for the next term of a captain hired by another realm.
    Bid {
        /// Who.
        player: PlayerId,
        /// The captain.
        captain: u32,
    },
    /// Renew the contract of an own captain for one more term.
    Renew {
        /// Who.
        player: PlayerId,
        /// The captain.
        captain: u32,
    },
}

impl CaptainCommand {
    /// The player who gives the command.
    #[must_use]
    pub fn player(&self) -> PlayerId {
        match self {
            CaptainCommand::Hire { player, .. }
            | CaptainCommand::Bid { player, .. }
            | CaptainCommand::Renew { player, .. } => *player,
        }
    }
}

/// What a command about free captains did.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CaptainEvent {
    /// A captain was hired.
    Hired {
        /// Who.
        player: PlayerId,
        /// The captain.
        captain: u32,
        /// The fleet it leads.
        fleet: u32,
        /// The pay.
        wage: i64,
        /// When the term ends.
        until: GameMs,
    },
    /// A realm bid for the next term.
    Bid {
        /// Who.
        player: PlayerId,
        /// The captain.
        captain: u32,
        /// The pay offered.
        wage: i64,
    },
    /// A contract was renewed.
    Renewed {
        /// Who.
        player: PlayerId,
        /// The captain.
        captain: u32,
        /// The pay.
        wage: i64,
        /// When the term ends now.
        until: GameMs,
    },
}

impl CaptainEvent {
    /// The player of the event.
    #[must_use]
    pub fn player(&self) -> PlayerId {
        match self {
            CaptainEvent::Hired { player, .. }
            | CaptainEvent::Bid { player, .. }
            | CaptainEvent::Renewed { player, .. } => *player,
        }
    }
}

/// The name of the captain `index` of the pool.
#[must_use]
pub fn name_of(index: u32) -> String {
    let place = usize::try_from(index).unwrap_or(usize::MAX);
    let name = NAMES[place % NAMES.len()];
    let generation = place / NAMES.len();
    if generation == 0 {
        name.to_owned()
    } else {
        format!("{name} {}", generation + 1)
    }
}

/// The captain `index` as it offers itself before anyone hired it.
fn fresh(index: u32, rules: Rules<'_>) -> Captain {
    Captain {
        name: name_of(index),
        ships: BTreeMap::from([
            (
                Model::Standard(Hull::Frigate),
                rules.value(Param::FleetsCaptainFrigates),
            ),
            (Model::Standard(Hull::Hunter), rules.value(Param::FleetsCaptainHunters)),
        ]),
        contract: None,
        best_bid: None,
    }
}

impl Navy {
    /// The captains that offer themselves, by index, as they stand.
    #[must_use]
    pub fn offers(&self, rules: Rules<'_>) -> Vec<(u32, Captain)> {
        let pool = u32::try_from(rules.value(Param::FleetsCaptainsPool)).unwrap_or(0);
        (0..pool)
            .map(|index| {
                let captain = self
                    .captains
                    .get(&index)
                    .cloned()
                    .unwrap_or_else(|| fresh(index, rules));
                (index, captain)
            })
            .collect()
    }

    /// How many contracts and bids `player` holds.
    #[must_use]
    pub fn engaged(&self, player: PlayerId) -> i64 {
        let count = self
            .captains
            .values()
            .filter(|captain| {
                captain.contract.as_ref().is_some_and(|deal| deal.player == player)
                    || captain.best_bid.as_ref().is_some_and(|offer| offer.player == player)
            })
            .count();
        i64::try_from(count).unwrap_or(i64::MAX)
    }

    /// The captain that leads `fleet`, if a hired one does.
    #[must_use]
    pub fn captain_of(&self, fleet: u32) -> Option<(u32, &Captain)> {
        self.captains
            .iter()
            .find(|(_, captain)| captain.contract.as_ref().is_some_and(|deal| deal.fleet == fleet))
            .map(|(index, captain)| (*index, captain))
    }

    pub(super) fn apply_captain(
        &mut self,
        stage: &mut Stage<'_>,
        rules: Rules<'_>,
        command: &CaptainCommand,
    ) -> Result<FleetEvent, FleetRefusal> {
        let player = command.player();
        let capital = *stage.capitals.get(&player).ok_or(FleetRefusal::BadTarget)?;
        let (index, mut captain) = self
            .offers(rules)
            .into_iter()
            .find(|(index, _)| match command {
                CaptainCommand::Hire { captain, .. }
                | CaptainCommand::Bid { captain, .. }
                | CaptainCommand::Renew { captain, .. } => index == captain,
            })
            .ok_or(FleetRefusal::UnknownFleet)?;
        let wage = rules.value(Param::FleetsCaptainWage);
        let term = rules.value(Param::FleetsCaptainTermMs);
        let done = match command {
            CaptainCommand::Hire { .. } => {
                if captain.contract.is_some() || captain.ships.values().sum::<i64>() == 0 {
                    return Err(FleetRefusal::Taken);
                }
                self.room_for(player, rules)?;
                pay_adamant(stage.universe, player, capital, wage)?;
                let fleet = self.take_id();
                self.fleets.insert(
                    fleet,
                    super::Fleet {
                        owner: player,
                        name: format!("Kompanie {}", captain.name),
                        home: capital,
                        place: capital,
                        ships: std::mem::take(&mut captain.ships),
                        stance: Stance::Hold,
                        focus: Focus::Small,
                        commander: None,
                        task: Task::Idle,
                    },
                );
                let until = GameMs(rules.moment.0.saturating_add(term));
                captain.contract = Some(Contract {
                    player,
                    fleet,
                    until,
                    wage,
                });
                CaptainEvent::Hired {
                    player,
                    captain: index,
                    fleet,
                    wage,
                    until,
                }
            }
            CaptainCommand::Bid { .. } => {
                let deal = captain.contract.as_ref().ok_or(FleetRefusal::BadTarget)?;
                if deal.player == player || captain.best_bid.as_ref().is_some_and(|offer| offer.player == player) {
                    return Err(FleetRefusal::BadTarget);
                }
                self.room_for(player, rules)?;
                let best = captain
                    .best_bid
                    .as_ref()
                    .map_or(deal.wage, |offer| offer.wage.max(deal.wage));
                let offer = best.saturating_add(rules.value(Param::FleetsCaptainBidStep));
                captain.best_bid = Some(Bid {
                    player,
                    wage: offer,
                    home: capital,
                });
                CaptainEvent::Bid {
                    player,
                    captain: index,
                    wage: offer,
                }
            }
            CaptainCommand::Renew { .. } => {
                let best = captain.best_bid.as_ref().map_or(0, |offer| offer.wage);
                let deal = captain
                    .contract
                    .as_mut()
                    .filter(|deal| deal.player == player)
                    .ok_or(FleetRefusal::BadTarget)?;
                let price = deal.wage.max(best);
                pay_adamant(stage.universe, player, capital, price)?;
                deal.wage = price;
                deal.until = GameMs(deal.until.0.saturating_add(term));
                let until = deal.until;
                captain.best_bid = None;
                CaptainEvent::Renewed {
                    player,
                    captain: index,
                    wage: price,
                    until,
                }
            }
        };
        self.captains.insert(index, captain);
        Ok(FleetEvent::Captain(done))
    }

    fn room_for(&self, player: PlayerId, rules: Rules<'_>) -> Result<(), FleetRefusal> {
        if self.engaged(player) >= rules.value(Param::FleetsCaptainsMax) {
            return Err(FleetRefusal::TooMany);
        }
        Ok(())
    }

    /// Whether the term of a captain may end now: its fleet is idle, or gone.
    fn may_end(&self, deal: &Contract) -> bool {
        self.fleets
            .get(&deal.fleet)
            .is_none_or(|fleet| fleet.task == Task::Idle && !self.in_union(deal.fleet))
    }

    /// The next end of a term that can happen.
    pub(super) fn captains_due(&self) -> Option<GameMs> {
        self.captains
            .values()
            .filter_map(|captain| captain.contract.as_ref())
            .filter(|deal| self.may_end(deal))
            .map(|deal| deal.until)
            .min()
    }

    /// Ends the first term due by `moment`: the captain goes to the higher
    /// bid if the bidder can pay, else it leaves with its ships; whether one
    /// ended.
    pub(super) fn captains_happen(&mut self, rules: Rules<'_>, universe: &mut Universe) -> bool {
        let ending = self.captains.iter().find_map(|(index, captain)| {
            captain
                .contract
                .as_ref()
                .filter(|deal| deal.until <= rules.moment && self.may_end(deal))
                .map(|_| *index)
        });
        let Some(index) = ending else {
            return false;
        };
        let Some(mut captain) = self.captains.remove(&index) else {
            return false;
        };
        let Some(deal) = captain.contract.take() else {
            return false;
        };
        let offered = captain.best_bid.take();
        let alive = self.fleets.contains_key(&deal.fleet);
        let paid = alive
            && offered
                .as_ref()
                .is_some_and(|offer| pay_adamant(universe, offer.player, offer.home, offer.wage).is_ok());
        match (offered, self.fleets.get_mut(&deal.fleet)) {
            (Some(offer), Some(fleet)) if paid => {
                fleet.owner = offer.player;
                fleet.home = offer.home;
                captain.contract = Some(Contract {
                    player: offer.player,
                    fleet: deal.fleet,
                    until: GameMs(rules.moment.0.saturating_add(rules.value(Param::FleetsCaptainTermMs))),
                    wage: offer.wage,
                });
            }
            _ => {
                captain.ships = self
                    .fleets
                    .remove(&deal.fleet)
                    .map_or_else(BTreeMap::new, |fleet| fleet.ships);
            }
        }
        self.captains.insert(index, captain);
        true
    }
}

#[cfg(test)]
mod tests {
    use polis_config::Settings;

    use super::super::FleetCommand;
    use super::super::tests::{LEA, TOM, realms, stock};
    use super::*;
    use crate::universe::Good;
    use crate::world::{Command, EventKind, Refusal, World};

    fn captain(
        world: &mut World,
        settings: &Settings,
        moment: i64,
        order: CaptainCommand,
    ) -> Result<CaptainEvent, Refusal> {
        let events = world.apply(settings, GameMs(moment), &Command::Fleet(FleetCommand::Captain(order)))?;
        match events.last().map(|event| &event.kind) {
            Some(EventKind::Fleet(FleetEvent::Captain(done))) => Ok(done.clone()),
            other => panic!("{other:?}"),
        }
    }

    fn value(settings: &Settings, param: Param) -> i64 {
        settings.value(param, GameMs(0))
    }

    fn rules(settings: &Settings) -> Rules<'_> {
        Rules {
            settings,
            moment: GameMs(0),
        }
    }

    /// Lea hires the captain `index` at 0; the fleet it leads.
    fn hire(world: &mut World, settings: &Settings, player: PlayerId, index: u32) -> u32 {
        match captain(world, settings, 0, CaptainCommand::Hire { player, captain: index }) {
            Ok(CaptainEvent::Hired { fleet, .. }) => fleet,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn the_pool_offers_named_captains_with_their_ships() {
        let settings = Settings::defaults();
        let navy = Navy::default();
        let offers = navy.offers(rules(&settings));
        let pool = value(&settings, Param::FleetsCaptainsPool);
        assert_eq!(i64::try_from(offers.len()).unwrap(), pool);
        assert_eq!(offers[0].1.name, "Vask Orrin");
        assert_eq!(offers[1].1.name, "Mira Teld");
        let frigates = offers[0].1.ships[&Model::Standard(Hull::Frigate)];
        assert_eq!(frigates, value(&settings, Param::FleetsCaptainFrigates));
        let hunters = offers[0].1.ships[&Model::Standard(Hull::Hunter)];
        assert_eq!(hunters, value(&settings, Param::FleetsCaptainHunters));
        assert_eq!(fresh(6, rules(&settings)).name, "Vask Orrin 2", "a second generation");
        assert_eq!(fresh(13, rules(&settings)).name, "Mira Teld 3");
    }

    #[test]
    fn a_realm_hires_a_captain_for_a_term_and_only_a_few() {
        let (mut world, settings, lea, _) = realms();
        let before = stock(&world, lea, Good::Adamant);
        let fleet = hire(&mut world, &settings, LEA, 0);
        let wage = value(&settings, Param::FleetsCaptainWage);
        assert_eq!(stock(&world, lea, Good::Adamant), before - wage);
        let hired = &world.navy.fleets[&fleet];
        assert_eq!((hired.owner, hired.place, hired.task.clone()), (LEA, lea, Task::Idle));
        assert_eq!(hired.name, "Kompanie Vask Orrin");
        assert_eq!(hired.size(), 16);
        let deal = world.navy.captains[&0].contract.clone().unwrap();
        assert_eq!(deal.until, GameMs(value(&settings, Param::FleetsCaptainTermMs)));
        assert!(world.navy.captains[&0].ships.is_empty(), "the ships are the fleet's");
        assert_eq!(world.navy.captain_of(fleet).map(|(index, _)| index), Some(0));
        assert_eq!(world.navy.captain_of(fleet + 1), None);
        assert_eq!(
            captain(
                &mut world,
                &settings,
                0,
                CaptainCommand::Hire {
                    player: TOM,
                    captain: 0
                }
            ),
            Err(Refusal::Fleet(FleetRefusal::Taken))
        );
        hire(&mut world, &settings, LEA, 1);
        assert_eq!(world.navy.engaged(LEA), 2);
        assert_eq!(
            captain(
                &mut world,
                &settings,
                0,
                CaptainCommand::Hire {
                    player: LEA,
                    captain: 2
                }
            ),
            Err(Refusal::Fleet(FleetRefusal::TooMany))
        );
        assert_eq!(
            captain(
                &mut world,
                &settings,
                0,
                CaptainCommand::Hire {
                    player: LEA,
                    captain: 99
                }
            ),
            Err(Refusal::Fleet(FleetRefusal::UnknownFleet))
        );
        world.universe.planets.get_mut(&lea).unwrap().stock.clear();
        world.navy.captains.remove(&1);
        assert!(matches!(
            captain(
                &mut world,
                &settings,
                0,
                CaptainCommand::Hire {
                    player: LEA,
                    captain: 2
                }
            ),
            Err(Refusal::Fleet(FleetRefusal::CannotPay(_)))
        ));
    }

    #[test]
    fn a_higher_bid_takes_the_captain_at_the_end_of_the_term() {
        let (mut world, settings, _, tom) = realms();
        let fleet = hire(&mut world, &settings, LEA, 0);
        let (wage, step) = (
            value(&settings, Param::FleetsCaptainWage),
            value(&settings, Param::FleetsCaptainBidStep),
        );
        let bidding = CaptainCommand::Bid {
            player: TOM,
            captain: 0,
        };
        assert_eq!(
            captain(&mut world, &settings, 0, bidding.clone()),
            Ok(CaptainEvent::Bid {
                player: TOM,
                captain: 0,
                wage: wage + step
            })
        );
        assert_eq!(world.navy.engaged(TOM), 1, "a bid counts");
        assert_eq!(
            captain(&mut world, &settings, 0, bidding),
            Err(Refusal::Fleet(FleetRefusal::BadTarget)),
            "one bid each"
        );
        assert_eq!(
            captain(
                &mut world,
                &settings,
                0,
                CaptainCommand::Bid {
                    player: LEA,
                    captain: 0
                }
            ),
            Err(Refusal::Fleet(FleetRefusal::BadTarget)),
            "not on the own captain"
        );
        assert_eq!(
            captain(
                &mut world,
                &settings,
                0,
                CaptainCommand::Bid {
                    player: TOM,
                    captain: 3
                }
            ),
            Err(Refusal::Fleet(FleetRefusal::BadTarget)),
            "only on a hired one"
        );
        let term = value(&settings, Param::FleetsCaptainTermMs);
        assert_eq!(world.navy.next_due(), Some(GameMs(term)));
        let before = stock(&world, tom, Good::Adamant);
        let early = Rules {
            settings: &settings,
            moment: GameMs(term - 1),
        };
        assert!(
            !world.navy.captains_happen(early, &mut world.universe),
            "an idle fleet waits for the end"
        );
        world.advance(&settings, GameMs(term - 1));
        assert_eq!(world.navy.fleets[&fleet].owner, LEA, "never before the end");
        world.advance(&settings, GameMs(term));
        let switched = &world.navy.fleets[&fleet];
        assert_eq!((switched.owner, switched.home), (TOM, tom));
        assert_eq!(stock(&world, tom, Good::Adamant), before - wage - step);
        let deal = world.navy.captains[&0].contract.clone().unwrap();
        assert_eq!(
            (deal.player, deal.wage, deal.until),
            (TOM, wage + step, GameMs(term * 2))
        );
        assert_eq!(world.navy.captains[&0].best_bid, None);
        assert_eq!(world.navy.engaged(LEA), 0);
    }

    #[test]
    fn the_employer_keeps_the_captain_by_paying_the_best_bid() {
        let (mut world, settings, lea, _) = realms();
        let fleet = hire(&mut world, &settings, LEA, 0);
        captain(
            &mut world,
            &settings,
            0,
            CaptainCommand::Bid {
                player: TOM,
                captain: 0,
            },
        )
        .unwrap();
        let before = stock(&world, lea, Good::Adamant);
        let (wage, step, term) = (
            value(&settings, Param::FleetsCaptainWage),
            value(&settings, Param::FleetsCaptainBidStep),
            value(&settings, Param::FleetsCaptainTermMs),
        );
        assert_eq!(
            captain(
                &mut world,
                &settings,
                0,
                CaptainCommand::Renew {
                    player: LEA,
                    captain: 0
                }
            ),
            Ok(CaptainEvent::Renewed {
                player: LEA,
                captain: 0,
                wage: wage + step,
                until: GameMs(term * 2)
            })
        );
        assert_eq!(stock(&world, lea, Good::Adamant), before - wage - step);
        assert_eq!(world.navy.captains[&0].best_bid, None);
        assert_eq!(
            captain(
                &mut world,
                &settings,
                0,
                CaptainCommand::Renew {
                    player: TOM,
                    captain: 0
                }
            ),
            Err(Refusal::Fleet(FleetRefusal::BadTarget))
        );
        world.advance(&settings, GameMs(term));
        assert_eq!(world.navy.fleets[&fleet].owner, LEA);
        // without a bid the renewal costs the old pay
        let renewed = captain(
            &mut world,
            &settings,
            term,
            CaptainCommand::Renew {
                player: LEA,
                captain: 0,
            },
        );
        assert!(matches!(renewed, Ok(CaptainEvent::Renewed { wage: paid, .. }) if paid == wage + step));
    }

    #[test]
    fn without_a_bid_the_captain_leaves_with_what_is_left_of_its_ships() {
        let (mut world, settings, _, _) = realms();
        let fleet = hire(&mut world, &settings, LEA, 0);
        let frigate = Model::Standard(Hull::Frigate);
        world.navy.fleets.get_mut(&fleet).unwrap().ships.insert(frigate, 5);
        world.navy.fleets.get_mut(&fleet).unwrap().task = Task::Carried(77);
        let term = value(&settings, Param::FleetsCaptainTermMs);
        assert_eq!(world.navy.next_due(), None, "not while it is busy");
        world.advance(&settings, GameMs(term));
        assert!(world.navy.fleets.contains_key(&fleet), "never on the way");
        world.navy.fleets.get_mut(&fleet).unwrap().task = Task::Idle;
        world.advance(&settings, GameMs(term + 1));
        assert!(!world.navy.fleets.contains_key(&fleet));
        let free = &world.navy.captains[&0];
        assert_eq!(free.contract, None);
        assert_eq!(free.ships[&frigate], 5);
        let again = hire(&mut world, &settings, TOM, 0);
        assert_eq!(world.navy.fleets[&again].size(), 9);
    }

    #[test]
    fn a_captain_whose_fleet_fell_has_nothing_left_to_offer() {
        let (mut world, settings, _, tom) = realms();
        let fleet = hire(&mut world, &settings, LEA, 0);
        captain(
            &mut world,
            &settings,
            0,
            CaptainCommand::Bid {
                player: TOM,
                captain: 0,
            },
        )
        .unwrap();
        world.navy.fleets.remove(&fleet);
        let before = stock(&world, tom, Good::Adamant);
        let term = value(&settings, Param::FleetsCaptainTermMs);
        world.advance(&settings, GameMs(term));
        assert_eq!(stock(&world, tom, Good::Adamant), before, "the bidder pays nothing");
        assert!(world.navy.captains[&0].ships.is_empty());
        assert_eq!(
            captain(
                &mut world,
                &settings,
                term,
                CaptainCommand::Hire {
                    player: TOM,
                    captain: 0
                }
            ),
            Err(Refusal::Fleet(FleetRefusal::Taken))
        );
    }

    #[test]
    fn a_bidder_who_cannot_pay_loses_the_captain() {
        let (mut world, settings, _, tom) = realms();
        let fleet = hire(&mut world, &settings, LEA, 0);
        captain(
            &mut world,
            &settings,
            0,
            CaptainCommand::Bid {
                player: TOM,
                captain: 0,
            },
        )
        .unwrap();
        world.universe.planets.get_mut(&tom).unwrap().stock.clear();
        world.advance(&settings, GameMs(value(&settings, Param::FleetsCaptainTermMs)));
        assert!(!world.navy.fleets.contains_key(&fleet), "it leaves");
        assert_eq!(world.navy.captains[&0].contract, None);
    }
}
