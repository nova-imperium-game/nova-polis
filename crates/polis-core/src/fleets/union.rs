//! The joint attack („Verbandsangriff“, okf/features/fleets-battle.md,
//! „Joint attack“): players gather fleets in a lobby against one foreign
//! world, report ready, and the leader starts it. All fleets fly together:
//! they arrive at the moment of the slowest and fight on one side, under the
//! leader's name, in one battle.

use std::collections::{BTreeMap, BTreeSet};

use polis_config::{GameMs, Param};

use super::design::Rules;
use super::{FleetEvent, FleetRefusal, Flight, Mission, Navy, Stage, Task};
use crate::universe::{Good, Place};
use crate::world::PlayerId;

/// What one player brings to a joint attack.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Member {
    /// The fleets it sends.
    pub fleets: BTreeSet<u32>,
    /// Whether it reported ready.
    pub ready: bool,
}

/// A joint attack, gathering or on its way.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Union {
    /// The name.
    pub name: String,
    /// Who leads: the battle is fought under this name.
    pub leader: PlayerId,
    /// The world it attacks.
    pub target: Place,
    /// The players and their fleets.
    pub members: BTreeMap<PlayerId, Member>,
    /// When the fleets arrive, once started.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arrive: Option<GameMs>,
}

impl Union {
    /// The fleets of all players.
    pub fn fleets(&self) -> impl Iterator<Item = u32> + '_ {
        self.members.values().flat_map(|member| member.fleets.iter().copied())
    }

    /// Whether every player reported ready.
    #[must_use]
    pub fn all_ready(&self) -> bool {
        self.members.values().all(|member| member.ready)
    }
}

/// A command of a joint attack.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum UnionCommand {
    /// Open a joint attack with an own fleet; the player leads it.
    Form {
        /// Who.
        player: PlayerId,
        /// The name.
        name: String,
        /// The target.
        target: Place,
        /// The first fleet.
        fleet: u32,
    },
    /// Add an own fleet to a joint attack.
    Join {
        /// Who.
        player: PlayerId,
        /// The joint attack.
        union: u32,
        /// The fleet.
        fleet: u32,
    },
    /// Take the own fleets out; when the leader leaves, it ends.
    Leave {
        /// Who.
        player: PlayerId,
        /// The joint attack.
        union: u32,
    },
    /// Report ready, or take it back.
    Ready {
        /// Who.
        player: PlayerId,
        /// The joint attack.
        union: u32,
        /// Ready or not.
        ready: bool,
    },
    /// Start it (the leader, when all are ready).
    Start {
        /// Who.
        player: PlayerId,
        /// The joint attack.
        union: u32,
    },
}

impl UnionCommand {
    /// The player who gives the command.
    #[must_use]
    pub fn player(&self) -> PlayerId {
        match self {
            UnionCommand::Form { player, .. }
            | UnionCommand::Join { player, .. }
            | UnionCommand::Leave { player, .. }
            | UnionCommand::Ready { player, .. }
            | UnionCommand::Start { player, .. } => *player,
        }
    }
}

/// What a command of a joint attack did.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum UnionEvent {
    /// A joint attack was opened.
    Formed {
        /// Who leads.
        player: PlayerId,
        /// Its id.
        union: u32,
        /// The target.
        target: Place,
    },
    /// A fleet was added.
    Joined {
        /// Whose.
        player: PlayerId,
        /// The joint attack.
        union: u32,
        /// The fleet.
        fleet: u32,
    },
    /// A player left; `ended` when it was the leader.
    Left {
        /// Who.
        player: PlayerId,
        /// The joint attack.
        union: u32,
        /// Whether the joint attack ended.
        ended: bool,
    },
    /// A player reported ready or took it back.
    Readied {
        /// Who.
        player: PlayerId,
        /// The joint attack.
        union: u32,
        /// Ready or not.
        ready: bool,
    },
    /// The fleets left together.
    Started {
        /// The leader.
        player: PlayerId,
        /// The joint attack.
        union: u32,
        /// When they arrive.
        arrive: GameMs,
        /// The Promethium all fleets burnt.
        fuel: i64,
    },
}

impl UnionEvent {
    /// The player of the event.
    #[must_use]
    pub fn player(&self) -> PlayerId {
        match self {
            UnionEvent::Formed { player, .. }
            | UnionEvent::Joined { player, .. }
            | UnionEvent::Left { player, .. }
            | UnionEvent::Readied { player, .. }
            | UnionEvent::Started { player, .. } => *player,
        }
    }
}

/// The flight of one fleet of a joint attack and where it tanks.
struct Leg {
    fleet: u32,
    tank: Place,
    span: i64,
    fuel: i64,
}

impl Navy {
    pub(super) fn apply_union(
        &mut self,
        stage: &mut Stage<'_>,
        rules: Rules<'_>,
        command: &UnionCommand,
    ) -> Result<FleetEvent, FleetRefusal> {
        let done = match command {
            UnionCommand::Form {
                player,
                name,
                target,
                fleet,
            } => self.form(stage, *player, name, *target, *fleet, rules)?,
            UnionCommand::Join { player, union, fleet } => self.join(stage, *player, *union, *fleet, rules)?,
            UnionCommand::Leave { player, union } => self.leave(*player, *union)?,
            UnionCommand::Ready { player, union, ready } => {
                let found = self.gathering(*union)?;
                let member = found.members.get_mut(player).ok_or(FleetRefusal::UnknownUnion)?;
                member.ready = *ready;
                UnionEvent::Readied {
                    player: *player,
                    union: *union,
                    ready: *ready,
                }
            }
            UnionCommand::Start { player, union } => self.start(stage, *player, *union, rules)?,
        };
        Ok(FleetEvent::Union(done))
    }

    /// The joint attack `union` while it still gathers.
    fn gathering(&mut self, union: u32) -> Result<&mut Union, FleetRefusal> {
        let found = self.unions.get_mut(&union).ok_or(FleetRefusal::UnknownUnion)?;
        if found.arrive.is_some() {
            return Err(FleetRefusal::UnionStarted);
        }
        Ok(found)
    }

    /// Whether `fleet` of `player` can go with a joint attack on `target`.
    fn fit_for(&self, stage: &Stage<'_>, player: PlayerId, fleet: u32, target: Place) -> Result<(), FleetRefusal> {
        let found = self
            .fleets
            .get(&fleet)
            .filter(|found| found.owner == player)
            .ok_or(FleetRefusal::UnknownFleet)?;
        if found.task != Task::Idle || found.size() <= 0 || self.in_union(fleet) {
            return Err(FleetRefusal::Busy);
        }
        let owner = stage
            .universe
            .planets
            .get(&target)
            .ok_or(FleetRefusal::BadTarget)?
            .owner;
        if owner == Some(player) || found.place == target {
            return Err(FleetRefusal::BadTarget);
        }
        Ok(())
    }

    fn form(
        &mut self,
        stage: &Stage<'_>,
        player: PlayerId,
        name: &str,
        target: Place,
        fleet: u32,
        rules: Rules<'_>,
    ) -> Result<UnionEvent, FleetRefusal> {
        let name = name.trim();
        let length = i64::try_from(name.chars().count()).unwrap_or(i64::MAX);
        if name.is_empty() || length > rules.value(Param::FleetsDesignNameMaxChars) {
            return Err(FleetRefusal::BadName);
        }
        self.fit_for(stage, player, fleet, target)?;
        let union = self.take_id();
        let member = Member {
            fleets: BTreeSet::from([fleet]),
            ready: false,
        };
        self.unions.insert(
            union,
            Union {
                name: name.to_owned(),
                leader: player,
                target,
                members: BTreeMap::from([(player, member)]),
                arrive: None,
            },
        );
        Ok(UnionEvent::Formed { player, union, target })
    }

    fn join(
        &mut self,
        stage: &Stage<'_>,
        player: PlayerId,
        union: u32,
        fleet: u32,
        rules: Rules<'_>,
    ) -> Result<UnionEvent, FleetRefusal> {
        let target = self.gathering(union)?.target;
        self.fit_for(stage, player, fleet, target)?;
        let found = self.gathering(union)?;
        let players = i64::try_from(found.members.len()).unwrap_or(i64::MAX);
        let fleets = i64::try_from(found.fleets().count()).unwrap_or(i64::MAX);
        let new_player = !found.members.contains_key(&player);
        if fleets >= rules.value(Param::FleetsUnionFleetsMax)
            || (new_player && players >= rules.value(Param::FleetsUnionPlayersMax))
        {
            return Err(FleetRefusal::UnionFull);
        }
        let member = found.members.entry(player).or_default();
        member.fleets.insert(fleet);
        member.ready = false;
        Ok(UnionEvent::Joined { player, union, fleet })
    }

    fn leave(&mut self, player: PlayerId, union: u32) -> Result<UnionEvent, FleetRefusal> {
        let found = self.gathering(union)?;
        if found.members.remove(&player).is_none() {
            return Err(FleetRefusal::UnknownUnion);
        }
        let ended = found.leader == player;
        if ended {
            self.unions.remove(&union);
        }
        Ok(UnionEvent::Left { player, union, ended })
    }

    /// Where `fleet` tanks for a flight to `target`, how long and how much.
    fn course(&self, stage: &Stage<'_>, fleet: u32, target: Place, rules: Rules<'_>) -> Result<Leg, FleetRefusal> {
        let found = self.fleets.get(&fleet).ok_or(FleetRefusal::UnknownFleet)?;
        if found.task != Task::Idle || found.size() <= 0 {
            return Err(FleetRefusal::Busy);
        }
        let (span, fuel) = self.flight(found, target, stage.universe, rules);
        let tank = [found.place, found.home]
            .into_iter()
            .find(|place| {
                stage
                    .universe
                    .planets
                    .get(place)
                    .is_some_and(|planet| planet.owner == Some(found.owner))
            })
            .ok_or(FleetRefusal::NoFuel(fuel))?;
        Ok(Leg {
            fleet,
            tank,
            span,
            fuel,
        })
    }

    fn start(
        &mut self,
        stage: &mut Stage<'_>,
        player: PlayerId,
        union: u32,
        rules: Rules<'_>,
    ) -> Result<UnionEvent, FleetRefusal> {
        let found = self.gathering(union)?;
        if found.leader != player {
            return Err(FleetRefusal::NotLeader);
        }
        if !found.all_ready() {
            return Err(FleetRefusal::NotReady);
        }
        let target = found.target;
        let fleets: Vec<u32> = found.fleets().collect();
        let legs = fleets
            .into_iter()
            .map(|fleet| self.course(stage, fleet, target, rules))
            .collect::<Result<Vec<Leg>, FleetRefusal>>()?;
        let mut tanks: BTreeMap<Place, i64> = BTreeMap::new();
        for course in &legs {
            *tanks.entry(course.tank).or_default() += course.fuel;
        }
        for (tank, fuel) in &tanks {
            let stock = stage
                .universe
                .planets
                .get(tank)
                .map_or(0, |planet| planet.stock_of(Good::Promethium));
            if stock < *fuel {
                return Err(FleetRefusal::NoFuel(*fuel));
            }
        }
        for (tank, fuel) in &tanks {
            if let Some(planet) = stage.universe.planets.get_mut(tank) {
                planet
                    .stock
                    .insert(Good::Promethium, planet.stock_of(Good::Promethium) - fuel);
            }
        }
        let slowest = legs.iter().map(|course| course.span).max().unwrap_or_default();
        let arrive = GameMs(rules.moment.0.saturating_add(slowest));
        for course in &legs {
            if let Some(moving) = self.fleets.get_mut(&course.fleet) {
                moving.task = Task::Flight(Flight {
                    target,
                    mission: Mission::Assault,
                    depart: rules.moment,
                    arrive,
                    loot: BTreeMap::new(),
                });
            }
        }
        if let Some(started) = self.unions.get_mut(&union) {
            started.arrive = Some(arrive);
        }
        Ok(UnionEvent::Started {
            player,
            union,
            arrive,
            fuel: tanks.values().sum(),
        })
    }

    /// The started joint attack `fleet` flies with: the battle it joins is
    /// the leader's, with every player of it on the attacking side. The
    /// fleet leaves the joint attack; the last one ends it.
    pub(super) fn union_of_arrival(&mut self, fleet: u32) -> Option<(PlayerId, BTreeSet<PlayerId>)> {
        let (id, found) = self
            .unions
            .iter_mut()
            .find(|(_, union)| union.arrive.is_some() && union.fleets().any(|in_union| in_union == fleet))?;
        let side = (found.leader, found.members.keys().copied().collect());
        for member in found.members.values_mut() {
            member.fleets.remove(&fleet);
        }
        if found.fleets().next().is_none() {
            let id = *id;
            self.unions.remove(&id);
        }
        Some(side)
    }
}

#[cfg(test)]
mod tests {
    use polis_config::Settings;

    use super::super::design::Hull;
    use super::super::tests::{LEA, TOM, fleet, realms, station, stock};
    use super::super::{FleetCommand, Outcome, Ring};
    use super::*;
    use crate::universe::StarSystem;
    use crate::world::{Command, Refusal, World};

    const KAL: PlayerId = PlayerId(3);

    /// Lea and Tom against Kal, whose world lies apart from both; Tom's
    /// world lies twice as far as Lea's.
    fn three() -> (World, Settings, Place, Place, Place) {
        let (mut world, settings, lea, tom) = realms();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Kal".to_owned() })
            .unwrap();
        let kal = world.players[&KAL].capital.unwrap();
        for (place, east) in [(kal, 0), (lea, 3000), (tom, 6000)] {
            world
                .universe
                .systems
                .insert(place.system_ref(), StarSystem { east, south: 0 });
        }
        let planet = world.universe.planets.get_mut(&kal).unwrap();
        planet.facilities.clear();
        planet.workshops.clear();
        planet.wants.clear();
        planet.stock = BTreeMap::from([(Good::Adamant, 100_000)]);
        (world, settings, lea, tom, kal)
    }

    fn union(world: &mut World, settings: &Settings, moment: i64, order: UnionCommand) -> Result<UnionEvent, Refusal> {
        match fleet(world, settings, moment, FleetCommand::Union(order))? {
            FleetEvent::Union(done) => Ok(done),
            other => panic!("{other:?}"),
        }
    }

    fn refused(reason: FleetRefusal) -> Result<UnionEvent, Refusal> {
        Err(Refusal::Fleet(reason))
    }

    /// Lea leads a joint attack on Kal with `first`; Tom joins with `second`.
    fn gathered(world: &mut World, settings: &Settings, kal: Place, first: u32, second: u32) -> u32 {
        let Ok(UnionEvent::Formed { union: id, .. }) = union(
            world,
            settings,
            0,
            UnionCommand::Form {
                player: LEA,
                name: "Hammer".to_owned(),
                target: kal,
                fleet: first,
            },
        ) else {
            panic!("not formed");
        };
        union(
            world,
            settings,
            0,
            UnionCommand::Join {
                player: TOM,
                union: id,
                fleet: second,
            },
        )
        .unwrap();
        id
    }

    #[test]
    fn a_joint_attack_gathers_fleets_of_several_players() {
        let (mut world, settings, lea, tom, kal) = three();
        let first = station(&mut world, LEA, lea, Hull::Frigate, 10);
        let second = station(&mut world, TOM, tom, Hull::Frigate, 5);
        let form = |name: &str, target, fleet| UnionCommand::Form {
            player: LEA,
            name: name.to_owned(),
            target,
            fleet,
        };
        assert_eq!(
            union(&mut world, &settings, 0, form(" ", kal, first)),
            refused(FleetRefusal::BadName)
        );
        assert_eq!(
            union(&mut world, &settings, 0, form("Hammer", lea, first)),
            refused(FleetRefusal::BadTarget)
        );
        assert_eq!(
            union(&mut world, &settings, 0, form("Hammer", kal, second)),
            refused(FleetRefusal::UnknownFleet)
        );
        let Ok(UnionEvent::Formed { union: id, .. }) = union(&mut world, &settings, 0, form(" Hammer ", kal, first))
        else {
            panic!("not formed");
        };
        assert_eq!(world.navy.unions[&id].name, "Hammer");
        assert_eq!(
            union(&mut world, &settings, 0, form("Amboss", kal, first)),
            refused(FleetRefusal::Busy)
        );
        let launch = FleetCommand::Launch {
            player: LEA,
            fleet: first,
            target: kal,
            mission: Mission::Assault,
        };
        assert_eq!(
            fleet(&mut world, &settings, 0, launch),
            Err(Refusal::Fleet(FleetRefusal::Busy))
        );
        let join = UnionCommand::Join {
            player: TOM,
            union: id,
            fleet: second,
        };
        assert_eq!(
            union(&mut world, &settings, 0, join.clone()),
            Ok(UnionEvent::Joined {
                player: TOM,
                union: id,
                fleet: second
            })
        );
        assert_eq!(world.navy.unions[&id].fleets().collect::<Vec<_>>(), [first, second]);
        assert_eq!(
            union(
                &mut world,
                &settings,
                0,
                UnionCommand::Join {
                    player: TOM,
                    union: id + 1,
                    fleet: second
                }
            ),
            refused(FleetRefusal::UnknownUnion)
        );
    }

    #[test]
    fn the_leader_starts_when_all_are_ready_and_the_slowest_sets_the_arrival() {
        let (mut world, settings, lea, tom, kal) = three();
        let first = station(&mut world, LEA, lea, Hull::Frigate, 10);
        let second = station(&mut world, TOM, tom, Hull::Frigate, 5);
        let id = gathered(&mut world, &settings, kal, first, second);
        let join = UnionCommand::Join {
            player: TOM,
            union: id,
            fleet: second,
        };
        let start = |player| UnionCommand::Start { player, union: id };
        assert_eq!(
            union(&mut world, &settings, 0, start(TOM)),
            refused(FleetRefusal::NotLeader)
        );
        assert_eq!(
            union(&mut world, &settings, 0, start(LEA)),
            refused(FleetRefusal::NotReady)
        );
        for player in [LEA, TOM] {
            union(
                &mut world,
                &settings,
                0,
                UnionCommand::Ready {
                    player,
                    union: id,
                    ready: true,
                },
            )
            .unwrap();
        }
        assert!(world.navy.unions[&id].all_ready());
        assert_eq!(
            union(
                &mut world,
                &settings,
                0,
                UnionCommand::Ready {
                    player: KAL,
                    union: id,
                    ready: true
                }
            ),
            refused(FleetRefusal::UnknownUnion)
        );
        let fuel_before = stock(&world, lea, Good::Promethium) + stock(&world, tom, Good::Promethium);
        let Ok(UnionEvent::Started { arrive, fuel, .. }) = union(&mut world, &settings, 0, start(LEA)) else {
            panic!("not started");
        };
        let fuel_after = stock(&world, lea, Good::Promethium) + stock(&world, tom, Good::Promethium);
        assert_eq!(fuel_before - fuel_after, fuel);
        let rules = Rules {
            settings: &settings,
            moment: GameMs(0),
        };
        let slow = world
            .navy
            .flight(&world.navy.fleets[&second], kal, &world.universe, rules)
            .0;
        assert_eq!(arrive, GameMs(slow));
        for id in [first, second] {
            assert!(matches!(&world.navy.fleets[&id].task, Task::Flight(flight) if flight.arrive == arrive));
        }
        assert_eq!(
            union(&mut world, &settings, 0, join),
            refused(FleetRefusal::UnionStarted)
        );
    }

    #[test]
    fn the_fleets_arrive_together_and_fight_on_one_side() {
        let (mut world, settings, lea, tom, kal) = three();
        world.navy.rings.insert(
            kal,
            Ring {
                level: 1,
                lost: 0,
                raising: None,
            },
        );
        let first = station(&mut world, LEA, lea, Hull::Frigate, 30);
        let second = station(&mut world, TOM, tom, Hull::Frigate, 10);
        let Ok(UnionEvent::Formed { union: id, .. }) = union(
            &mut world,
            &settings,
            0,
            UnionCommand::Form {
                player: LEA,
                name: "Hammer".to_owned(),
                target: kal,
                fleet: first,
            },
        ) else {
            panic!("not formed");
        };
        union(
            &mut world,
            &settings,
            0,
            UnionCommand::Join {
                player: TOM,
                union: id,
                fleet: second,
            },
        )
        .unwrap();
        for player in [LEA, TOM] {
            union(
                &mut world,
                &settings,
                0,
                UnionCommand::Ready {
                    player,
                    union: id,
                    ready: true,
                },
            )
            .unwrap();
        }
        let Ok(UnionEvent::Started { arrive, .. }) =
            union(&mut world, &settings, 0, UnionCommand::Start { player: LEA, union: id })
        else {
            panic!("not started");
        };
        world.advance(&settings, arrive);
        let (_, fight) = world.navy.battles.iter().next().expect("one battle");
        assert_eq!(world.navy.battles.len(), 1);
        assert_eq!((fight.attacker, fight.defender), (LEA, Some(KAL)));
        assert!(fight.attacks(TOM) && !fight.attacks(KAL));
        assert!(world.navy.unions.is_empty());
        let step = settings.value(Param::FleetsBattleRoundMs, GameMs(0));
        let mut moment = arrive.0;
        while !world.navy.reports.contains_key(&TOM) {
            moment += step;
            world.advance(&settings, GameMs(moment));
        }
        let report = world.navy.reports[&TOM].last().unwrap();
        assert_eq!((report.attacker, report.outcome), (LEA, Outcome::AttackerWon));
        let carried: Vec<i64> = [first, second]
            .iter()
            .map(|id| match &world.navy.fleets[id].task {
                Task::Flight(trip) => trip.loot.get(&Good::Adamant).copied().unwrap_or_default(),
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(carried.iter().sum::<i64>(), report.loot[&Good::Adamant]);
        assert!(carried[0] > carried[1] && carried[1] > 0, "{carried:?}");
    }

    #[test]
    fn players_leave_and_the_leader_ends_it() {
        let (mut world, settings, lea, tom, kal) = three();
        let first = station(&mut world, LEA, lea, Hull::Frigate, 10);
        let second = station(&mut world, TOM, tom, Hull::Frigate, 5);
        let third = station(&mut world, TOM, tom, Hull::Frigate, 5);
        let mut full = settings.clone();
        full.change(Param::FleetsUnionFleetsMax, 2, GameMs(0), false).unwrap();
        let Ok(UnionEvent::Formed { union: id, .. }) = union(
            &mut world,
            &full,
            0,
            UnionCommand::Form {
                player: LEA,
                name: "Hammer".to_owned(),
                target: kal,
                fleet: first,
            },
        ) else {
            panic!("not formed");
        };
        let join = |fleet| UnionCommand::Join {
            player: TOM,
            union: id,
            fleet,
        };
        union(&mut world, &full, 0, join(second)).unwrap();
        assert_eq!(
            union(&mut world, &full, 0, join(third)),
            refused(FleetRefusal::UnionFull)
        );
        let mut lonely = settings.clone();
        lonely
            .change(Param::FleetsUnionPlayersMax, 2, GameMs(0), false)
            .unwrap();
        let leave = |player| UnionCommand::Leave { player, union: id };
        assert_eq!(
            union(&mut world, &full, 0, leave(TOM)),
            Ok(UnionEvent::Left {
                player: TOM,
                union: id,
                ended: false
            })
        );
        assert_eq!(
            union(&mut world, &full, 0, leave(TOM)),
            refused(FleetRefusal::UnknownUnion)
        );
        union(&mut world, &lonely, 0, join(third)).unwrap();
        assert_eq!(
            union(&mut world, &full, 0, leave(LEA)),
            Ok(UnionEvent::Left {
                player: LEA,
                union: id,
                ended: true
            })
        );
        assert!(world.navy.unions.is_empty());
    }

    #[test]
    fn the_fuel_of_every_fleet_must_reach_before_any_leaves() {
        let (mut world, settings, lea, tom, kal) = three();
        let first = station(&mut world, LEA, lea, Hull::Frigate, 10);
        let second = station(&mut world, TOM, tom, Hull::Frigate, 5);
        let Ok(UnionEvent::Formed { union: id, .. }) = union(
            &mut world,
            &settings,
            0,
            UnionCommand::Form {
                player: LEA,
                name: "Hammer".to_owned(),
                target: kal,
                fleet: first,
            },
        ) else {
            panic!("not formed");
        };
        union(
            &mut world,
            &settings,
            0,
            UnionCommand::Join {
                player: TOM,
                union: id,
                fleet: second,
            },
        )
        .unwrap();
        for player in [LEA, TOM] {
            union(
                &mut world,
                &settings,
                0,
                UnionCommand::Ready {
                    player,
                    union: id,
                    ready: true,
                },
            )
            .unwrap();
        }
        world
            .universe
            .planets
            .get_mut(&tom)
            .unwrap()
            .stock
            .insert(Good::Promethium, 0);
        let before = stock(&world, lea, Good::Promethium);
        assert!(matches!(
            union(&mut world, &settings, 0, UnionCommand::Start { player: LEA, union: id }),
            Err(Refusal::Fleet(FleetRefusal::NoFuel(_)))
        ));
        assert_eq!(stock(&world, lea, Good::Promethium), before);
        assert_eq!(world.navy.fleets[&first].task, Task::Idle);
    }

    #[test]
    fn the_edges_of_forming_joining_and_starting() {
        let (mut world, settings, lea, tom, kal) = three();
        let first = station(&mut world, LEA, lea, Hull::Frigate, 10);
        let empty = station(&mut world, LEA, lea, Hull::Frigate, 0);
        let there = station(&mut world, LEA, kal, Hull::Frigate, 3);
        let form = |name: &str, fleet| UnionCommand::Form {
            player: LEA,
            name: name.to_owned(),
            target: kal,
            fleet,
        };
        assert_eq!(
            union(&mut world, &settings, 0, form("Hammer", empty)),
            refused(FleetRefusal::Busy),
            "a fleet without ships"
        );
        assert_eq!(
            union(&mut world, &settings, 0, form("Hammer", there)),
            refused(FleetRefusal::BadTarget),
            "a fleet already at the target"
        );
        let most = usize::try_from(settings.value(Param::FleetsDesignNameMaxChars, GameMs(0))).unwrap();
        assert_eq!(
            union(&mut world, &settings, 0, form(&"H".repeat(most + 1), first)),
            refused(FleetRefusal::BadName)
        );
        let Ok(UnionEvent::Formed { union: id, .. }) = union(&mut world, &settings, 0, form(&"H".repeat(most), first))
        else {
            panic!("a name of the longest length");
        };
        // an existing member adds a fleet even when no new player fits
        let mut pair = settings.clone();
        pair.change(Param::FleetsUnionPlayersMax, 2, GameMs(0), false).unwrap();
        let second = station(&mut world, TOM, tom, Hull::Frigate, 5);
        let third = station(&mut world, TOM, tom, Hull::Frigate, 5);
        let join = |fleet| UnionCommand::Join {
            player: TOM,
            union: id,
            fleet,
        };
        union(&mut world, &pair, 0, join(second)).unwrap();
        assert!(union(&mut world, &pair, 0, join(third)).is_ok());
        for player in [LEA, TOM] {
            union(
                &mut world,
                &settings,
                0,
                UnionCommand::Ready {
                    player,
                    union: id,
                    ready: true,
                },
            )
            .unwrap();
        }
        assert_eq!(world.navy.union_of_arrival(first), None, "still gathering");
        // a fleet that lost its ships holds the start
        let ships = world.navy.fleets[&third].ships.clone();
        world.navy.fleets.get_mut(&third).unwrap().ships.clear();
        let start = UnionCommand::Start { player: LEA, union: id };
        assert_eq!(
            union(&mut world, &settings, 0, start.clone()),
            refused(FleetRefusal::Busy)
        );
        world.navy.fleets.get_mut(&third).unwrap().ships = ships;
        // exactly the fuel each tank needs is enough
        let mut trial = world.clone();
        let tanks = [lea, tom];
        let before: Vec<i64> = tanks
            .iter()
            .map(|tank| stock(&trial, *tank, Good::Promethium))
            .collect();
        union(&mut trial, &settings, 0, start.clone()).unwrap();
        for (tank, held) in tanks.iter().zip(before) {
            let needed = held - stock(&trial, *tank, Good::Promethium);
            world
                .universe
                .planets
                .get_mut(tank)
                .unwrap()
                .stock
                .insert(Good::Promethium, needed);
        }
        assert!(union(&mut world, &settings, 0, start).is_ok());
        assert_eq!(stock(&world, tom, Good::Promethium), 0);
        assert_eq!(world.navy.union_of_arrival(there), None, "not part of it");
        assert!(world.navy.union_of_arrival(first).is_some());
    }
}
