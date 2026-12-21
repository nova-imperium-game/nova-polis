//! Letters of marque (okf/features/fleets-battle.md, „Letters of marque“;
//! study section 90): a realm pays for a letter that lets the pirates of one
//! area raid the routes of one named opponent harder. The loot of a raid with
//! a letter goes to the issuer, and the opponent sees who issued it: the
//! raid counts as an act of the issuer, not of the captains. A letter needs
//! an area that no other realm holds its hand over, and an opponent that is
//! not much smaller than the issuer.

use polis_config::{GameMs, Param};

use super::design::Rules;
use super::{FleetEvent, FleetRefusal, Navy, Stage};
use crate::universe::{Good, Place, Price, Universe};
use crate::world::PlayerId;

/// A letter of marque.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Marque {
    /// The realm that issued it.
    pub issuer: PlayerId,
    /// The pirate area it holds for.
    pub area: u32,
    /// The opponent whose routes it hits.
    pub target: PlayerId,
    /// When it ends.
    pub until: GameMs,
    /// What its captains took so far.
    #[serde(default)]
    pub taken: i64,
}

/// A command of the letters of marque.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum MarqueCommand {
    /// Issue a letter against `target` in `area`.
    Issue {
        /// Who.
        player: PlayerId,
        /// The pirate area.
        area: u32,
        /// The opponent.
        target: PlayerId,
    },
    /// Take a letter back before its end.
    Revoke {
        /// Who.
        player: PlayerId,
        /// The letter.
        marque: u32,
    },
}

impl MarqueCommand {
    /// The player who gives the command.
    #[must_use]
    pub fn player(&self) -> PlayerId {
        match self {
            MarqueCommand::Issue { player, .. } | MarqueCommand::Revoke { player, .. } => *player,
        }
    }
}

/// What a command of the letters of marque did.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum MarqueEvent {
    /// A letter was issued.
    Issued {
        /// Who.
        player: PlayerId,
        /// The letter.
        marque: u32,
        /// The pirate area.
        area: u32,
        /// The opponent.
        target: PlayerId,
        /// When it ends.
        until: GameMs,
        /// The Adamant it cost.
        cost: i64,
    },
    /// A letter was taken back.
    Revoked {
        /// Who.
        player: PlayerId,
        /// The letter.
        marque: u32,
    },
}

impl MarqueEvent {
    /// The player of the event.
    #[must_use]
    pub fn player(&self) -> PlayerId {
        match self {
            MarqueEvent::Issued { player, .. } | MarqueEvent::Revoked { player, .. } => *player,
        }
    }
}

/// The number of worlds `player` holds.
#[must_use]
pub fn worlds_of(universe: &Universe, player: PlayerId) -> i64 {
    let count = universe
        .planets
        .values()
        .filter(|planet| planet.owner == Some(player))
        .count();
    i64::try_from(count).unwrap_or(i64::MAX)
}

/// Whether `target` is large enough to be hit by a letter of `issuer`: it
/// holds at least `fleets.marque_min_size_permille` of the issuer's worlds.
#[must_use]
pub fn fair_target(universe: &Universe, rules: Rules<'_>, issuer: PlayerId, target: PlayerId) -> bool {
    let theirs = worlds_of(universe, target).saturating_mul(crate::universe::PER_MILLE);
    let ours = worlds_of(universe, issuer).saturating_mul(rules.value(Param::FleetsMarqueMinSizePermille));
    theirs >= ours
}

/// Takes `cost` Adamant from the world `place` of `player`.
pub(super) fn pay_adamant(
    universe: &mut Universe,
    player: PlayerId,
    place: Place,
    cost: i64,
) -> Result<(), FleetRefusal> {
    let planet = universe
        .planets
        .get_mut(&place)
        .filter(|planet| planet.owner == Some(player))
        .ok_or(FleetRefusal::BadTarget)?;
    let held = planet.stock_of(Good::Adamant);
    if held < cost {
        return Err(FleetRefusal::CannotPay(Price {
            adamant: cost,
            psikristall: 0,
        }));
    }
    planet.stock.insert(Good::Adamant, held - cost);
    Ok(())
}

impl Navy {
    pub(super) fn apply_marque(
        &mut self,
        stage: &mut Stage<'_>,
        rules: Rules<'_>,
        command: &MarqueCommand,
    ) -> Result<FleetEvent, FleetRefusal> {
        let player = command.player();
        let done = match command {
            MarqueCommand::Issue { area, target, .. } => {
                let held = stage.areas.get(area).ok_or(FleetRefusal::BadTarget)?;
                if held.patron.is_some_and(|patron| patron != player) {
                    return Err(FleetRefusal::Taken);
                }
                if *target == player || !stage.capitals.contains_key(target) {
                    return Err(FleetRefusal::BadTarget);
                }
                if !fair_target(stage.universe, rules, player, *target) {
                    return Err(FleetRefusal::TooWeak);
                }
                let letters = self.letters_of(player, rules.moment).count();
                if i64::try_from(letters).unwrap_or(i64::MAX) >= rules.value(Param::FleetsMarqueLettersMax) {
                    return Err(FleetRefusal::TooMany);
                }
                if self.letter_against(*area, *target, rules.moment).is_some() {
                    return Err(FleetRefusal::Taken);
                }
                let capital = *stage.capitals.get(&player).ok_or(FleetRefusal::BadTarget)?;
                let cost = rules.value(Param::FleetsMarquePrice);
                pay_adamant(stage.universe, player, capital, cost)?;
                let until = GameMs(rules.moment.0.saturating_add(rules.value(Param::FleetsMarqueTermMs)));
                self.marques.retain(|_, letter| letter.until > rules.moment);
                let marque = self.take_id();
                self.marques.insert(
                    marque,
                    Marque {
                        issuer: player,
                        area: *area,
                        target: *target,
                        until,
                        taken: 0,
                    },
                );
                MarqueEvent::Issued {
                    player,
                    marque,
                    area: *area,
                    target: *target,
                    until,
                    cost,
                }
            }
            MarqueCommand::Revoke { marque, .. } => {
                self.marques
                    .get(marque)
                    .filter(|letter| letter.issuer == player && letter.until > rules.moment)
                    .ok_or(FleetRefusal::BadTarget)?;
                self.marques.remove(marque);
                MarqueEvent::Revoked {
                    player,
                    marque: *marque,
                }
            }
        };
        Ok(FleetEvent::Marque(done))
    }

    /// The letters `player` holds at `moment`.
    pub fn letters_of(&self, player: PlayerId, moment: GameMs) -> impl Iterator<Item = (u32, &Marque)> + '_ {
        self.marques
            .iter()
            .filter(move |(_, letter)| letter.issuer == player && letter.until > moment)
            .map(|(id, letter)| (*id, letter))
    }

    /// The letters against `player` at `moment`.
    pub fn letters_against(&self, player: PlayerId, moment: GameMs) -> impl Iterator<Item = (u32, &Marque)> + '_ {
        self.marques
            .iter()
            .filter(move |(_, letter)| letter.target == player && letter.until > moment)
            .map(|(id, letter)| (*id, letter))
    }

    /// The letter in `area` against `target` at `moment`.
    #[must_use]
    pub fn letter_against(&self, area: u32, target: PlayerId, moment: GameMs) -> Option<u32> {
        self.letters_against(target, moment)
            .find(|(_, letter)| letter.area == area)
            .map(|(id, _)| id)
    }

    /// Books what the captains of the letter `marque` took.
    pub fn book_raid(&mut self, marque: u32, seized: i64) {
        if let Some(letter) = self.marques.get_mut(&marque) {
            letter.taken = letter.taken.saturating_add(seized);
        }
    }
}

#[cfg(test)]
mod tests {
    use polis_config::Settings;

    use super::super::FleetCommand;
    use super::super::tests::{LEA, TOM, realms, stock};
    use super::*;
    use crate::trade::{PirateArea, Target, TradeCommand};
    use crate::world::{Command, EventKind, Refusal, World};

    fn letter(
        world: &mut World,
        settings: &Settings,
        moment: i64,
        order: MarqueCommand,
    ) -> Result<MarqueEvent, Refusal> {
        let events = world.apply(settings, GameMs(moment), &Command::Fleet(FleetCommand::Marque(order)))?;
        match events.last().map(|event| &event.kind) {
            Some(EventKind::Fleet(FleetEvent::Marque(done))) => Ok(done.clone()),
            other => panic!("{other:?}"),
        }
    }

    fn issue(player: PlayerId, area: u32, target: PlayerId) -> MarqueCommand {
        MarqueCommand::Issue { player, area, target }
    }

    /// Three pirate areas instead of the drawn ones: 1 and 2 free, 3 held
    /// by Lea; all on Tom's system.
    fn areas(world: &mut World, tom: Place) {
        world.trade.areas.clear();
        for (id, patron) in [(1, None), (2, None), (3, Some(LEA))] {
            world.trade.areas.insert(
                id,
                PirateArea {
                    name: format!("Nest {id}"),
                    centre: tom.system_ref(),
                    radius: 50,
                    pressure: 100,
                    patron,
                },
            );
        }
    }

    fn value(settings: &Settings, param: Param) -> i64 {
        settings.value(param, GameMs(0))
    }

    #[test]
    fn a_letter_costs_adamant_and_a_realm_holds_only_a_few() {
        let (mut world, settings, lea, tom) = realms();
        areas(&mut world, tom);
        let price = value(&settings, Param::FleetsMarquePrice);
        let adamant = |world: &mut World, amount| {
            world
                .universe
                .planets
                .get_mut(&lea)
                .unwrap()
                .stock
                .insert(Good::Adamant, amount);
        };
        adamant(&mut world, price - 1);
        assert!(matches!(
            letter(&mut world, &settings, 0, issue(LEA, 1, TOM)),
            Err(Refusal::Fleet(FleetRefusal::CannotPay(_)))
        ));
        adamant(&mut world, price * 3);
        let before = stock(&world, lea, Good::Adamant);
        let Ok(MarqueEvent::Issued {
            marque, until, cost, ..
        }) = letter(&mut world, &settings, 0, issue(LEA, 1, TOM))
        else {
            panic!("issued");
        };
        assert_eq!(cost, value(&settings, Param::FleetsMarquePrice));
        assert_eq!(stock(&world, lea, Good::Adamant), before - cost);
        assert_eq!(until, GameMs(value(&settings, Param::FleetsMarqueTermMs)));
        assert_eq!(world.navy.letter_against(1, TOM, GameMs(0)), Some(marque));
        assert_eq!(world.navy.letters_of(LEA, GameMs(0)).count(), 1);
        assert_eq!(
            letter(&mut world, &settings, 0, issue(LEA, 1, TOM)),
            Err(Refusal::Fleet(FleetRefusal::Taken)),
            "one letter per area and opponent"
        );
        adamant(&mut world, price);
        assert!(
            letter(&mut world, &settings, 0, issue(LEA, 3, TOM)).is_ok(),
            "its own area, with the last Adamant"
        );
        assert_eq!(stock(&world, lea, Good::Adamant), 0);
        adamant(&mut world, price);
        assert_eq!(
            letter(&mut world, &settings, 0, issue(LEA, 2, TOM)),
            Err(Refusal::Fleet(FleetRefusal::TooMany))
        );
        assert_eq!(
            letter(&mut world, &settings, 0, issue(TOM, 3, LEA)),
            Err(Refusal::Fleet(FleetRefusal::Taken)),
            "Lea holds her hand over the third area"
        );
        assert_eq!(
            letter(&mut world, &settings, 0, issue(TOM, 1, TOM)),
            Err(Refusal::Fleet(FleetRefusal::BadTarget))
        );
        assert_eq!(
            letter(&mut world, &settings, 0, issue(TOM, 9, LEA)),
            Err(Refusal::Fleet(FleetRefusal::BadTarget))
        );
        assert_eq!(world.navy.letters_against(TOM, GameMs(0)).count(), 2);
        assert_eq!(
            world.navy.letters_against(LEA, GameMs(0)).count(),
            0,
            "only against the target"
        );
        assert_eq!(world.navy.letters_against(TOM, until).count(), 0, "not at its end");
        assert_eq!(
            letter(
                &mut world,
                &settings,
                until.0,
                MarqueCommand::Revoke { player: LEA, marque }
            ),
            Err(Refusal::Fleet(FleetRefusal::BadTarget)),
            "an ended letter cannot be taken back"
        );
        // at its end a letter is gone and makes room
        assert_eq!(world.navy.letters_of(LEA, until).count(), 0);
        assert!(letter(&mut world, &settings, until.0, issue(LEA, 2, TOM)).is_ok());
        assert_eq!(world.navy.marques.len(), 1, "the ended letters are cleared");
    }

    #[test]
    fn a_much_smaller_realm_is_protected_and_letters_can_be_taken_back() {
        let (mut world, settings, _, tom) = realms();
        areas(&mut world, tom);
        let free: Vec<Place> = world
            .universe
            .planets
            .iter()
            .filter(|(_, planet)| planet.owner.is_none())
            .map(|(place, _)| *place)
            .take(3)
            .collect();
        for place in free {
            world.universe.planets.get_mut(&place).unwrap().owner = Some(LEA);
        }
        assert_eq!(worlds_of(&world.universe, LEA), 4);
        assert_eq!(
            letter(&mut world, &settings, 0, issue(LEA, 1, TOM)),
            Err(Refusal::Fleet(FleetRefusal::TooWeak))
        );
        let Ok(MarqueEvent::Issued { marque, .. }) = letter(&mut world, &settings, 0, issue(TOM, 1, LEA)) else {
            panic!("the small one may");
        };
        let back = MarqueCommand::Revoke { player: LEA, marque };
        assert_eq!(
            letter(&mut world, &settings, 0, back),
            Err(Refusal::Fleet(FleetRefusal::BadTarget)),
            "only the issuer"
        );
        let back = MarqueCommand::Revoke { player: TOM, marque };
        assert_eq!(
            letter(&mut world, &settings, 0, back.clone()),
            Ok(MarqueEvent::Revoked { player: TOM, marque })
        );
        assert!(world.navy.marques.is_empty());
        assert_eq!(
            letter(&mut world, &settings, 0, back),
            Err(Refusal::Fleet(FleetRefusal::BadTarget))
        );
    }

    #[test]
    fn the_captains_of_a_letter_raid_the_routes_of_the_opponent_for_the_issuer() {
        let (mut world, settings, lea, tom) = realms();
        areas(&mut world, tom);
        let Ok(MarqueEvent::Issued { marque, .. }) = letter(&mut world, &settings, 0, issue(TOM, 1, LEA)) else {
            panic!("issued");
        };
        let open = TradeCommand::OpenRoute {
            player: LEA,
            from: lea,
            target: Target::World(tom),
            good: Good::Promethium,
            cargo: 4000,
        };
        world.apply(&settings, GameMs(0), &Command::Trade(open)).unwrap();
        let route = *world.trade.routes.keys().next().unwrap();
        let mut moment = 0;
        while world.trade.routes[&route].last.is_none() {
            moment += 60_000;
            world.advance(&settings, GameMs(moment));
        }
        let trip = world.trade.routes[&route].last.clone().unwrap();
        let raid = value(&settings, Param::FleetsMarqueRaidPermille);
        assert_eq!(trip.lost, 400, "the pirates first");
        assert_eq!(trip.seized, 3600 * raid / 1000);
        assert_eq!(trip.delivered, 4000 - 400 - trip.seized);
        assert_eq!((trip.privateer, trip.area), (Some(TOM), Some(1)));
        assert_eq!(world.navy.marques[&marque].taken, trip.seized);
        // an escort cuts the raid like the pirates' share
        let escort = TradeCommand::Escort {
            player: LEA,
            route,
            active: true,
        };
        world.apply(&settings, GameMs(moment), &Command::Trade(escort)).unwrap();
        let first = trip.arrived;
        while world.trade.routes[&route].last.as_ref().map(|last| last.arrived) == Some(first) {
            moment += 60_000;
            world.advance(&settings, GameMs(moment));
        }
        let escorted = world.trade.routes[&route].last.clone().unwrap();
        let left = escorted.cargo - escorted.lost;
        let raided = left * raid / 1000;
        let cut = raided * value(&settings, Param::TradeEscortCutPermille) / 1000;
        assert_eq!(escorted.seized, raided - cut);
        assert_eq!(world.navy.marques[&marque].taken, trip.seized + escorted.seized);
    }

    #[test]
    fn a_letter_raids_even_where_the_pirates_take_nothing() {
        let (mut world, settings, lea, tom) = realms();
        areas(&mut world, tom);
        world.trade.areas.retain(|id, _| *id == 1);
        world.trade.areas.get_mut(&1).unwrap().pressure = 0;
        letter(&mut world, &settings, 0, issue(TOM, 1, LEA)).unwrap();
        let open = TradeCommand::OpenRoute {
            player: LEA,
            from: lea,
            target: Target::World(tom),
            good: Good::Promethium,
            cargo: 4000,
        };
        world.apply(&settings, GameMs(0), &Command::Trade(open)).unwrap();
        let route = *world.trade.routes.keys().next().unwrap();
        let mut moment = 0;
        while world.trade.routes[&route].last.is_none() {
            moment += 60_000;
            world.advance(&settings, GameMs(moment));
        }
        let trip = world.trade.routes[&route].last.clone().unwrap();
        assert_eq!(trip.lost, 0);
        assert!(trip.seized > 0);
        assert_eq!(trip.area, Some(1), "the raid names the area");
    }
}
