//! Mother ships (okf/features/fleets-battle.md, „Mother ships“; study
//! section 8): a slow, mobile base far from home. A shipyard that finishes a
//! ship of the hull Mutterschiff puts a mother ship in the orbit of its
//! world. Moved to a site, its salvage ships mine and its freighters bring
//! the yield home, one delivery after the other. It carries fleets and
//! builds freighters, nothing more.

use std::collections::{BTreeMap, BTreeSet};

use polis_config::{GameMs, Param};

use super::design::Rules;
use super::{FleetEvent, FleetRefusal, Navy, Stage, Task};
use crate::universe::{Good, Place, Universe};
use crate::world::PlayerId;

/// Where a mother ship stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Site {
    /// The orbit of its world: it waits.
    #[default]
    Orbit,
    /// The asteroid belt of its home system.
    Belt,
    /// The stream of dark matter between the galaxies.
    Strom,
    /// The Aschenkrone.
    Aschenkrone,
    /// The Schlund.
    Schlund,
}

impl Site {
    /// Every site, in the order of the window.
    pub const ALL: &[Site] = &[Site::Orbit, Site::Belt, Site::Strom, Site::Aschenkrone, Site::Schlund];

    /// The code in `data-a`.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Site::Orbit => "orbit",
            Site::Belt => "guertel",
            Site::Strom => "strom",
            Site::Aschenkrone => "aschenkrone",
            Site::Schlund => "schlund",
        }
    }

    /// The site of a code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Site> {
        Site::ALL.iter().copied().find(|site| site.code() == code)
    }

    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Site::Orbit => "Heimatorbit",
            Site::Belt => "Asteroidengürtel",
            Site::Strom => "Dunkle-Materie-Strom",
            Site::Aschenkrone => "Aschenkrone",
            Site::Schlund => "Der Schlund",
        }
    }

    /// What its salvage ships mine; none in the orbit.
    #[must_use]
    pub fn good(self) -> Option<Good> {
        match self {
            Site::Orbit => None,
            Site::Belt | Site::Aschenkrone => Some(Good::Adamant),
            Site::Strom => Some(Good::Psikristall),
            Site::Schlund => Some(Good::Promethium),
        }
    }

    /// What one salvage ship mines per delivery.
    #[must_use]
    pub fn rate(self, rules: Rules<'_>) -> i64 {
        match self {
            Site::Orbit => 0,
            Site::Belt => rules.value(Param::FleetsMotherRateBelt),
            Site::Strom => rules.value(Param::FleetsMotherRateStrom),
            Site::Aschenkrone => rules.value(Param::FleetsMotherRateAschenkrone),
            Site::Schlund => rules.value(Param::FleetsMotherRateSchlund),
        }
    }

    /// The level of Astronomie that shows the site.
    #[must_use]
    pub fn astronomy(self, rules: Rules<'_>) -> i64 {
        match self {
            Site::Orbit | Site::Belt => 0,
            Site::Strom => rules.value(Param::FleetsMotherAstronomyStrom),
            Site::Aschenkrone | Site::Schlund => rules.value(Param::FleetsMotherAstronomyDeep),
        }
    }
}

/// A move of a mother ship.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Move {
    /// Where to.
    pub site: Site,
    /// When it arrives.
    pub arrive: GameMs,
}

/// A mother ship.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Mother {
    /// Whose it is.
    pub owner: PlayerId,
    /// The name.
    pub name: String,
    /// The world it belongs to: the yield goes there.
    pub home: Place,
    /// Where it stands.
    pub site: Site,
    /// Its salvage ships.
    pub salvage: i64,
    /// Its freighters.
    pub freighters: i64,
    /// The move it is on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moving: Option<Move>,
    /// When the next delivery comes home, while it mines.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<GameMs>,
}

impl Mother {
    /// What one delivery brings at `site`: what the salvage ships mine, as
    /// far as the freighters carry it.
    #[must_use]
    pub fn yield_at(&self, site: Site, rules: Rules<'_>) -> i64 {
        let mined = self.salvage.saturating_mul(site.rate(rules));
        let carried = self
            .freighters
            .saturating_mul(rules.value(Param::FleetsMotherFreighterLoad));
        mined.min(carried).max(0)
    }
}

/// A command of the mother ships.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum MotherCommand {
    /// Move a mother ship to a site.
    Move {
        /// Who.
        player: PlayerId,
        /// The mother ship.
        mother: u32,
        /// Where to.
        site: Site,
    },
    /// Build a freighter on board, paid from its world.
    BuildFreighter {
        /// Who.
        player: PlayerId,
        /// The mother ship.
        mother: u32,
    },
    /// Take an idle fleet of its world on board.
    Board {
        /// Who.
        player: PlayerId,
        /// The mother ship.
        mother: u32,
        /// The fleet.
        fleet: u32,
    },
    /// Let every fleet on board leave in the orbit.
    Unload {
        /// Who.
        player: PlayerId,
        /// The mother ship.
        mother: u32,
    },
}

impl MotherCommand {
    /// The player who gives the command.
    #[must_use]
    pub fn player(&self) -> PlayerId {
        match self {
            MotherCommand::Move { player, .. }
            | MotherCommand::BuildFreighter { player, .. }
            | MotherCommand::Board { player, .. }
            | MotherCommand::Unload { player, .. } => *player,
        }
    }
}

/// What a command of the mother ships did.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum MotherEvent {
    /// A mother ship left for a site.
    Moving {
        /// Who.
        player: PlayerId,
        /// The mother ship.
        mother: u32,
        /// Where to.
        site: Site,
        /// When it arrives.
        arrive: GameMs,
    },
    /// A freighter was built.
    FreighterBuilt {
        /// Who.
        player: PlayerId,
        /// The mother ship.
        mother: u32,
        /// The Adamant it cost.
        cost: i64,
    },
    /// A fleet went on board.
    Boarded {
        /// Who.
        player: PlayerId,
        /// The mother ship.
        mother: u32,
        /// The fleet.
        fleet: u32,
    },
    /// The fleets on board left it.
    Unloaded {
        /// Who.
        player: PlayerId,
        /// The mother ship.
        mother: u32,
        /// The fleets.
        fleets: BTreeSet<u32>,
    },
}

impl MotherEvent {
    /// The player of the event.
    #[must_use]
    pub fn player(&self) -> PlayerId {
        match self {
            MotherEvent::Moving { player, .. }
            | MotherEvent::FreighterBuilt { player, .. }
            | MotherEvent::Boarded { player, .. }
            | MotherEvent::Unloaded { player, .. } => *player,
        }
    }
}

impl Navy {
    pub(super) fn apply_mother(
        &mut self,
        stage: &mut Stage<'_>,
        rules: Rules<'_>,
        command: &MotherCommand,
    ) -> Result<FleetEvent, FleetRefusal> {
        let player = command.player();
        let done = match command {
            MotherCommand::Move { mother, site, .. } => {
                let found = self.own_mother(player, *mother)?;
                if found.site == *site || found.moving.is_some() {
                    return Err(FleetRefusal::Busy);
                }
                if site.astronomy(rules) > stage.astronomy {
                    return Err(FleetRefusal::Unknown);
                }
                let arrive = GameMs(rules.moment.0.saturating_add(rules.value(Param::FleetsMotherTravelMs)));
                found.moving = Some(Move { site: *site, arrive });
                found.next = None;
                MotherEvent::Moving {
                    player,
                    mother: *mother,
                    site: *site,
                    arrive,
                }
            }
            MotherCommand::BuildFreighter { mother, .. } => {
                let home = self.own_mother(player, *mother)?.home;
                let cost = rules.value(Param::FleetsMotherFreighterPrice);
                let planet = stage
                    .universe
                    .planets
                    .get_mut(&home)
                    .filter(|planet| planet.owner == Some(player))
                    .ok_or(FleetRefusal::BadTarget)?;
                if planet.stock_of(Good::Adamant) < cost {
                    return Err(FleetRefusal::CannotPay(crate::universe::Price {
                        adamant: cost,
                        psikristall: 0,
                    }));
                }
                planet
                    .stock
                    .insert(Good::Adamant, planet.stock_of(Good::Adamant) - cost);
                let found = self.own_mother(player, *mother)?;
                found.freighters = found.freighters.saturating_add(1);
                MotherEvent::FreighterBuilt {
                    player,
                    mother: *mother,
                    cost,
                }
            }
            MotherCommand::Board { mother, fleet, .. } => {
                let found = self.own_mother(player, *mother)?;
                let (home, docked) = (found.home, found.site == Site::Orbit && found.moving.is_none());
                if !docked {
                    return Err(FleetRefusal::Busy);
                }
                let boarding = self.own_fleet(player, *fleet)?;
                if boarding.task != Task::Idle || boarding.place != home || self.in_union(*fleet) {
                    return Err(FleetRefusal::Busy);
                }
                if let Some(boarding) = self.fleets.get_mut(fleet) {
                    boarding.task = Task::Carried(*mother);
                }
                MotherEvent::Boarded {
                    player,
                    mother: *mother,
                    fleet: *fleet,
                }
            }
            MotherCommand::Unload { mother, .. } => {
                let found = self.own_mother(player, *mother)?;
                if found.site != Site::Orbit || found.moving.is_some() {
                    return Err(FleetRefusal::Busy);
                }
                let fleets: BTreeSet<u32> = self.carried(*mother).collect();
                if fleets.is_empty() {
                    return Err(FleetRefusal::UnknownFleet);
                }
                for fleet in &fleets {
                    if let Some(leaving) = self.fleets.get_mut(fleet) {
                        leaving.task = Task::Idle;
                    }
                }
                MotherEvent::Unloaded {
                    player,
                    mother: *mother,
                    fleets,
                }
            }
        };
        Ok(FleetEvent::Mother(done))
    }

    fn own_mother(&mut self, player: PlayerId, mother: u32) -> Result<&mut Mother, FleetRefusal> {
        self.mothers
            .get_mut(&mother)
            .filter(|found| found.owner == player)
            .ok_or(FleetRefusal::UnknownFleet)
    }

    /// The fleets on board of `mother`.
    pub fn carried(&self, mother: u32) -> impl Iterator<Item = u32> + '_ {
        self.fleets
            .iter()
            .filter(move |(_, fleet)| fleet.task == Task::Carried(mother))
            .map(|(id, _)| *id)
    }

    /// Puts a mother ship of `owner` into the orbit of `world`.
    pub(super) fn commission(&mut self, owner: PlayerId, world: Place, rules: Rules<'_>) -> u32 {
        let id = self.take_id();
        self.mothers.insert(
            id,
            Mother {
                owner,
                name: format!("Mutterschiff {id}"),
                home: world,
                site: Site::Orbit,
                salvage: rules.value(Param::FleetsMotherSalvage),
                freighters: rules.value(Param::FleetsMotherFreighters),
                moving: None,
                next: None,
            },
        );
        id
    }

    /// The next arrival or delivery of a mother ship.
    pub(super) fn mothers_due(&self) -> Option<GameMs> {
        self.mothers
            .values()
            .filter_map(|mother| mother.moving.map(|step| step.arrive).or(mother.next))
            .min()
    }

    /// Carries out the first arrival or delivery of a mother ship due by
    /// `moment`; whether there was one.
    pub(super) fn mothers_happen(&mut self, rules: Rules<'_>, universe: &mut Universe) -> bool {
        let waiting = self.mothers.iter_mut().find(|(_, mother)| {
            mother
                .moving
                .map(|step| step.arrive)
                .or(mother.next)
                .is_some_and(|moment| moment <= rules.moment)
        });
        let Some((_, mother)) = waiting else {
            return false;
        };
        let span = rules.value(Param::FleetsMotherDeliveryMs);
        if let Some(step) = mother.moving.take() {
            mother.site = step.site;
            mother.next = (step.site != Site::Orbit).then(|| GameMs(step.arrive.0.saturating_add(span)));
            return true;
        }
        let Some(delivered) = mother.next else {
            return false;
        };
        let amount = mother.yield_at(mother.site, rules);
        if let (Some(good), Some(planet)) = (
            mother.site.good(),
            universe
                .planets
                .get_mut(&mother.home)
                .filter(|planet| planet.owner == Some(mother.owner)),
        ) {
            planet.stock.insert(good, planet.stock_of(good).saturating_add(amount));
        }
        mother.next = Some(GameMs(delivered.0.saturating_add(span)));
        true
    }

    /// Whether `fleet` is part of a joint attack.
    pub(super) fn in_union(&self, fleet: u32) -> bool {
        self.unions
            .values()
            .any(|union| union.fleets().any(|in_union| in_union == fleet))
    }
}

/// The yield of every site for `mother`, for the window.
#[must_use]
pub fn yields(mother: &Mother, rules: Rules<'_>) -> BTreeMap<Site, i64> {
    Site::ALL
        .iter()
        .copied()
        .map(|site| (site, mother.yield_at(site, rules)))
        .collect()
}

#[cfg(test)]
mod tests {
    use polis_config::Settings;

    use super::super::design::Hull;
    use super::super::tests::{LEA, TOM, realms, station, stock};
    use super::super::{FleetCommand, Model, Order};
    use super::*;
    use crate::world::{Command, EventKind, Refusal, World};

    fn mother(
        world: &mut World,
        settings: &Settings,
        moment: i64,
        order: MotherCommand,
    ) -> Result<MotherEvent, Refusal> {
        let events = world.apply(settings, GameMs(moment), &Command::Fleet(FleetCommand::Mother(order)))?;
        match events.last().map(|event| &event.kind) {
            Some(EventKind::Fleet(FleetEvent::Mother(done))) => Ok(done.clone()),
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

    #[test]
    fn a_yard_puts_a_finished_mother_ship_into_the_orbit() {
        let (mut world, settings, lea, _) = realms();
        world.navy.orders.push(Order {
            owner: LEA,
            world: lea,
            model: Model::Standard(Hull::Mothership),
            count: 2,
            delivered: 0,
            start: GameMs(0),
            each_ms: 1000,
        });
        world.navy.catch_up(&settings, &world.universe, GameMs(2000));
        let built: Vec<&Mother> = world.navy.mothers.values().collect();
        assert_eq!(built.len(), 2);
        assert_eq!((built[0].owner, built[0].home, built[0].site), (LEA, lea, Site::Orbit));
        assert_eq!(built[0].salvage, value(&settings, Param::FleetsMotherSalvage));
        assert_eq!(built[0].freighters, value(&settings, Param::FleetsMotherFreighters));
        assert!(built[0].name.starts_with("Mutterschiff "));
        assert!(world.navy.fleets.is_empty(), "no fleet of mother ships");
    }

    #[test]
    fn sites_know_their_good_rate_and_astronomy() {
        let settings = Settings::defaults();
        let rules = rules(&settings);
        for site in Site::ALL.iter().copied() {
            assert_eq!(Site::from_code(site.code()), Some(site));
            assert!(site.label().chars().next().is_some_and(char::is_uppercase));
        }
        assert_eq!(Site::from_code("mond"), None);
        assert_eq!(Site::Orbit.good(), None);
        assert_eq!(Site::Orbit.rate(rules), 0);
        assert_eq!(Site::Belt.good(), Some(Good::Adamant));
        assert_eq!(Site::Strom.good(), Some(Good::Psikristall));
        assert_eq!(Site::Schlund.good(), Some(Good::Promethium));
        assert_eq!(Site::Aschenkrone.good(), Some(Good::Adamant));
        assert_eq!(Site::Belt.rate(rules), value(&settings, Param::FleetsMotherRateBelt));
        assert_eq!(Site::Strom.rate(rules), value(&settings, Param::FleetsMotherRateStrom));
        assert_eq!(
            Site::Aschenkrone.rate(rules),
            value(&settings, Param::FleetsMotherRateAschenkrone)
        );
        assert_eq!(
            Site::Schlund.rate(rules),
            value(&settings, Param::FleetsMotherRateSchlund)
        );
        assert_eq!(Site::Belt.astronomy(rules), 0);
        assert_eq!(
            Site::Strom.astronomy(rules),
            value(&settings, Param::FleetsMotherAstronomyStrom)
        );
        assert_eq!(
            Site::Schlund.astronomy(rules),
            value(&settings, Param::FleetsMotherAstronomyDeep)
        );
        assert_eq!(
            Site::Aschenkrone.astronomy(rules),
            value(&settings, Param::FleetsMotherAstronomyDeep)
        );
    }

    #[test]
    fn the_yield_is_what_is_mined_as_far_as_the_freighters_carry() {
        let settings = Settings::defaults();
        let rules = rules(&settings);
        let mut ship = Mother {
            owner: LEA,
            name: "Geduld".to_owned(),
            home: "1:1:1".parse().unwrap(),
            site: Site::Orbit,
            salvage: 2,
            freighters: 10,
            moving: None,
            next: None,
        };
        let rate = Site::Belt.rate(rules);
        assert_eq!(ship.yield_at(Site::Belt, rules), 2 * rate);
        assert_eq!(ship.yield_at(Site::Orbit, rules), 0);
        ship.freighters = 0;
        assert_eq!(ship.yield_at(Site::Belt, rules), 0);
        ship.freighters = 1;
        ship.salvage = 1000;
        assert_eq!(
            ship.yield_at(Site::Belt, rules),
            value(&settings, Param::FleetsMotherFreighterLoad)
        );
        assert_eq!(yields(&ship, rules)[&Site::Belt], ship.yield_at(Site::Belt, rules));
    }

    #[test]
    fn a_mother_ship_moves_mines_and_sends_the_yield_home() {
        let (mut world, settings, lea, _) = realms();
        let id = world.navy.commission(LEA, lea, rules(&settings));
        let travel = value(&settings, Param::FleetsMotherTravelMs);
        let span = value(&settings, Param::FleetsMotherDeliveryMs);
        let go = |site| MotherCommand::Move {
            player: LEA,
            mother: id,
            site,
        };
        assert_eq!(
            mother(&mut world, &settings, 0, go(Site::Orbit)),
            Err(Refusal::Fleet(FleetRefusal::Busy))
        );
        assert_eq!(
            mother(&mut world, &settings, 0, go(Site::Aschenkrone)),
            Err(Refusal::Fleet(FleetRefusal::Unknown))
        );
        assert_eq!(
            mother(
                &mut world,
                &settings,
                0,
                MotherCommand::Move {
                    player: TOM,
                    mother: id,
                    site: Site::Belt
                }
            ),
            Err(Refusal::Fleet(FleetRefusal::UnknownFleet))
        );
        assert_eq!(
            mother(&mut world, &settings, 0, go(Site::Belt)),
            Ok(MotherEvent::Moving {
                player: LEA,
                mother: id,
                site: Site::Belt,
                arrive: GameMs(travel)
            })
        );
        assert_eq!(
            mother(&mut world, &settings, 1, go(Site::Strom)),
            Err(Refusal::Fleet(FleetRefusal::Busy))
        );
        assert_eq!(world.navy.next_due(), Some(GameMs(travel)));
        let before = stock(&world, lea, Good::Adamant);
        world.advance(&settings, GameMs(travel));
        assert_eq!(world.navy.mothers[&id].site, Site::Belt);
        assert_eq!(world.navy.mothers[&id].next, Some(GameMs(travel + span)));
        assert_eq!(stock(&world, lea, Good::Adamant), before);
        let each = world.navy.mothers[&id].yield_at(Site::Belt, rules(&settings));
        assert!(each > 0);
        world.advance(&settings, GameMs(travel + 2 * span));
        assert_eq!(stock(&world, lea, Good::Adamant), before + 2 * each);
        world.universe.grant(lea, Some(TOM));
        world.advance(&settings, GameMs(travel + 3 * span));
        assert_eq!(world.navy.mothers[&id].next, Some(GameMs(travel + 4 * span)));
        world.universe.grant(lea, Some(LEA));
        let research = world.research.realms.entry(LEA).or_default();
        research.astronomy = value(&settings, Param::FleetsMotherAstronomyDeep);
        mother(&mut world, &settings, travel + 3 * span, go(Site::Orbit)).unwrap();
        assert_eq!(world.navy.mothers[&id].next, None);
        world.advance(&settings, GameMs(travel + 3 * span + travel));
        assert_eq!(world.navy.mothers[&id].site, Site::Orbit);
        assert_eq!(world.navy.mothers[&id].next, None);
        assert!(mother(&mut world, &settings, travel + 4 * span, go(Site::Aschenkrone)).is_ok());
    }

    #[test]
    fn a_mother_ship_builds_freighters_from_its_world() {
        let (mut world, settings, lea, _) = realms();
        let id = world.navy.commission(LEA, lea, rules(&settings));
        let price = value(&settings, Param::FleetsMotherFreighterPrice);
        let build = MotherCommand::BuildFreighter {
            player: LEA,
            mother: id,
        };
        let before = stock(&world, lea, Good::Adamant);
        assert_eq!(
            mother(&mut world, &settings, 0, build.clone()),
            Ok(MotherEvent::FreighterBuilt {
                player: LEA,
                mother: id,
                cost: price
            })
        );
        assert_eq!(stock(&world, lea, Good::Adamant), before - price);
        assert_eq!(
            world.navy.mothers[&id].freighters,
            value(&settings, Param::FleetsMotherFreighters) + 1
        );
        world
            .universe
            .planets
            .get_mut(&lea)
            .unwrap()
            .stock
            .insert(Good::Adamant, price - 1);
        assert!(matches!(
            mother(&mut world, &settings, 0, build.clone()),
            Err(Refusal::Fleet(FleetRefusal::CannotPay(_)))
        ));
        world.universe.grant(lea, Some(TOM));
        assert_eq!(
            mother(&mut world, &settings, 0, build),
            Err(Refusal::Fleet(FleetRefusal::BadTarget))
        );
    }

    #[test]
    fn fleets_go_on_board_in_the_orbit_and_leave_there() {
        let (mut world, settings, lea, tom) = realms();
        let id = world.navy.commission(LEA, lea, rules(&settings));
        let guard = station(&mut world, LEA, lea, Hull::Frigate, 40);
        let far = station(&mut world, LEA, tom, Hull::Frigate, 4);
        let board = |fleet| MotherCommand::Board {
            player: LEA,
            mother: id,
            fleet,
        };
        let unload = MotherCommand::Unload {
            player: LEA,
            mother: id,
        };
        assert_eq!(
            mother(&mut world, &settings, 0, unload.clone()),
            Err(Refusal::Fleet(FleetRefusal::UnknownFleet))
        );
        assert_eq!(
            mother(&mut world, &settings, 0, board(far)),
            Err(Refusal::Fleet(FleetRefusal::Busy))
        );
        assert!(mother(&mut world, &settings, 0, board(guard)).is_ok());
        assert_eq!(world.navy.fleets[&guard].task, Task::Carried(id));
        assert_eq!(world.navy.carried(id).collect::<Vec<_>>(), [guard]);
        assert_eq!(
            mother(&mut world, &settings, 0, board(guard)),
            Err(Refusal::Fleet(FleetRefusal::Busy))
        );
        mother(
            &mut world,
            &settings,
            0,
            MotherCommand::Move {
                player: LEA,
                mother: id,
                site: Site::Belt,
            },
        )
        .unwrap();
        assert_eq!(
            mother(&mut world, &settings, 0, unload.clone()),
            Err(Refusal::Fleet(FleetRefusal::Busy))
        );
        let other = station(&mut world, LEA, lea, Hull::Frigate, 4);
        assert_eq!(
            mother(&mut world, &settings, 0, board(other)),
            Err(Refusal::Fleet(FleetRefusal::Busy))
        );
        world.navy.mothers.get_mut(&id).unwrap().moving = None;
        world.navy.mothers.get_mut(&id).unwrap().site = Site::Orbit;
        assert_eq!(
            mother(&mut world, &settings, 0, unload),
            Ok(MotherEvent::Unloaded {
                player: LEA,
                mother: id,
                fleets: BTreeSet::from([guard])
            })
        );
        assert_eq!(world.navy.fleets[&guard].task, Task::Idle);
    }
}
