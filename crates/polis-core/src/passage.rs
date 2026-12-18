//! The routes through the void (okf/features/v3-study-ideas.md §2): a fleet
//! may fly the Kernpassage inside its galaxy (faster, with losses), the
//! Schlundpassage between galaxies (half the time, more losses) or the
//! Stromroute along a stream of dark matter (less Promethium, slower, no
//! losses). What Astronomie shows opens each route. The ships are lost at the
//! start of the passage, drawn from the seed of the round, so a rewound round
//! loses the same ships.

use polis_config::{GameMs, Param, Settings};

use crate::fleets::{FleetCommand, FleetEvent, FleetRefusal, Mission};
use crate::research::astronomy::{cluster_level, galaxy_level, neighbour_level};
use crate::rng::Rng;
use crate::universe::{PER_MILLE, Place};
use crate::world::{Event, EventKind, PlayerId, Refusal, World};

/// A route through the void.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Route {
    /// Through the core of the galaxy, inside one galaxy.
    Core,
    /// Through the Schlund, between two galaxies.
    Gulf,
    /// Along a stream of dark matter, between two galaxies.
    Stream,
}

/// What a route does to a flight, all in ‰.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Effect {
    /// The flight time against the usual.
    pub time: i64,
    /// The Promethium against the usual.
    pub burn: i64,
    /// The share of the ships that are lost.
    pub loss: i64,
}

impl Route {
    /// Every route.
    pub const ALL: &[Route] = &[Route::Core, Route::Gulf, Route::Stream];

    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Core => "Kernpassage",
            Self::Gulf => "Schlundpassage",
            Self::Stream => "Stromroute",
        }
    }

    /// What the route does at `moment`.
    #[must_use]
    pub fn effect(self, settings: &Settings, moment: GameMs) -> Effect {
        let value = |param| settings.value(param, moment);
        match self {
            Self::Core => Effect {
                time: value(Param::PassageCoreTime),
                burn: value(Param::PassageCoreBurn),
                loss: value(Param::PassageCoreLoss),
            },
            Self::Gulf => Effect {
                time: value(Param::PassageGulfTime),
                burn: value(Param::PassageGulfBurn),
                loss: value(Param::PassageGulfLoss),
            },
            Self::Stream => Effect {
                time: value(Param::PassageStreamTime),
                burn: value(Param::PassageStreamBurn),
                loss: value(Param::PassageStreamLoss),
            },
        }
    }

    /// Whether `player` may fly the route from `from` to `target`: the
    /// galaxies fit and Astronomie shows the route; the Stromroute needs a
    /// stream that still carries between the two galaxies.
    ///
    /// # Errors
    /// The reason, in German.
    pub fn allowed(self, world: &World, player: PlayerId, from: Place, target: Place) -> Result<(), Refusal> {
        let level = crate::research::astronomy(world, player);
        let inside = from.galaxy == target.galaxy;
        match self {
            Self::Core if !inside => Err(Refusal::NotAllowed(
                "Die Kernpassage führt nur durch die eigene Galaxie",
            )),
            Self::Core if level < galaxy_level() => Err(Refusal::NotAllowed(
                "Die Kernpassage öffnet sich erst mit der Astronomie „Galaxie“",
            )),
            Self::Gulf if from.galaxy.abs_diff(target.galaxy) != 1 => Err(Refusal::NotAllowed(
                "Die Schlundpassage führt nur zwischen zwei benachbarten Galaxien",
            )),
            Self::Gulf if level < cluster_level() => Err(Refusal::NotAllowed(
                "Die Schlundpassage öffnet sich erst mit der Astronomie „Galaxienhaufen“",
            )),
            Self::Stream if inside => Err(Refusal::NotAllowed("Die Stromroute führt zwischen zwei Galaxien")),
            Self::Stream if level < neighbour_level() => Err(Refusal::NotAllowed(
                "Die Stromroute öffnet sich erst mit der Astronomie „Nachbargalaxie“",
            )),
            Self::Stream
                if !world.gates.streams.iter().any(|stream| {
                    stream.carries()
                        && [stream.first, stream.second].contains(&from.galaxy)
                        && [stream.first, stream.second].contains(&target.galaxy)
                }) =>
            {
                Err(Refusal::NotAllowed(
                    "Zwischen diesen Galaxien trägt kein Dunkle-Materie-Strom",
                ))
            }
            _ => Ok(()),
        }
    }
}

impl World {
    /// Sends a fleet on `route`: the launch of the fleets with the time and
    /// the Promethium of the route, then the losses of the passage.
    pub(crate) fn pass(
        &mut self,
        settings: &Settings,
        moment: GameMs,
        (player, fleet): (PlayerId, u32),
        (target, mission): (Place, Mission),
        route: Route,
    ) -> Result<Vec<Event>, Refusal> {
        if !self.players.contains_key(&player) {
            return Err(Refusal::UnknownPlayer);
        }
        let from = self
            .navy
            .fleets
            .get(&fleet)
            .filter(|found| found.owner == player)
            .map(|found| found.place)
            .ok_or(FleetRefusal::UnknownFleet)?;
        route.allowed(self, player, from, target)?;
        let effect = route.effect(settings, moment);
        let order = FleetCommand::Launch {
            player,
            fleet,
            target,
            mission,
        };
        let mut events = self.fleet_passing(settings, moment, &order, (effect.time, effect.burn))?;
        let seed = u64::try_from(settings.value(Param::UniverseSeed, moment)).unwrap_or(0) ^ self.seq;
        let lost = self.navy.lose_ships(fleet, effect.loss, Rng::new(seed));
        events.push(self.event(
            settings,
            moment,
            EventKind::Fleet(FleetEvent::Passed {
                player,
                fleet,
                route,
                lost,
            }),
        ));
        Ok(events)
    }
}

impl crate::fleets::Navy {
    /// Takes `loss` ‰ of the ships of every model of `fleet`, the remainder
    /// of the share drawn from `random`; a fleet without ships is gone. The
    /// number of ships lost.
    pub(crate) fn lose_ships(&mut self, fleet: u32, loss: i64, mut random: Rng) -> i64 {
        let Some(found) = self.fleets.get_mut(&fleet) else {
            return 0;
        };
        let mut taken = 0;
        for many in found.ships.values_mut() {
            let share = many.saturating_mul(loss);
            let drawn = i64::from(
                i64::try_from(random.below(u64::try_from(PER_MILLE).unwrap_or(0))).unwrap_or(0) < share % PER_MILLE,
            );
            let gone = (share / PER_MILLE).saturating_add(drawn);
            *many -= gone;
            taken += gone;
        }
        found.ships.retain(|_, many| *many > 0);
        if found.size() <= 0 {
            self.fleets.remove(&fleet);
        }
        taken
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::fleets::battle::Focus;
    use crate::fleets::design::Hull;
    use crate::fleets::{Fleet, Model, Stance, Task};
    use crate::gates::Stream;
    use crate::universe::Good;
    use crate::world::Command;

    const LEA: PlayerId = PlayerId(1);
    /// The seed the draw test gives the universe.
    const SEED: u64 = 12_345;

    /// Lea with a fleet of `ships` frigates and plenty of Promethium.
    fn lea_with(ships: i64, astronomy: i64) -> (World, Settings, u32, Place) {
        let settings = Settings::defaults();
        let mut world = World::default();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        let capital = world.players[&LEA].capital.unwrap();
        let studies = world.research.realms.entry(LEA).or_default();
        studies.done.insert(crate::research::Tech::Communication1);
        studies.astronomy = astronomy;
        world
            .universe
            .planets
            .get_mut(&capital)
            .unwrap()
            .stock
            .insert(Good::Promethium, 10_000_000);
        let id = world.navy.last_id + 1;
        world.navy.add_fleet(Fleet {
            owner: LEA,
            name: format!("Flotte {id}"),
            home: capital,
            place: capital,
            ships: BTreeMap::from([(Model::Standard(Hull::Frigate), ships)]),
            stance: Stance::Hold,
            focus: Focus::Small,
            commander: None,
            task: Task::Idle,
        });
        (world, settings, id, capital)
    }

    /// A world of the galaxy `galaxy` that is not Lea's system.
    fn elsewhere(world: &World, from: Place, galaxy: u32) -> Place {
        *world
            .universe
            .planets
            .keys()
            .find(|place| place.galaxy == galaxy && place.system_ref() != from.system_ref())
            .unwrap()
    }

    fn pass_to(
        world: &mut World,
        settings: &Settings,
        fleet: u32,
        target: Place,
        route: Route,
    ) -> Result<Vec<Event>, Refusal> {
        world.apply(
            settings,
            GameMs(100),
            &Command::Pass {
                player: LEA,
                fleet,
                target,
                mission: Mission::Assault,
                route,
            },
        )
    }

    fn launched(events: &[Event]) -> (i64, i64) {
        let Some(EventKind::Fleet(FleetEvent::Launched { arrive, fuel, .. })) = events.first().map(|event| &event.kind)
        else {
            panic!("{events:?}");
        };
        (arrive.0 - 100, *fuel)
    }

    fn direct(world: &World, settings: &Settings, fleet: u32, target: Place) -> (i64, i64) {
        let mut plain = world.clone();
        let events = plain
            .apply(
                settings,
                GameMs(100),
                &Command::Fleet(FleetCommand::Launch {
                    player: LEA,
                    fleet,
                    target,
                    mission: Mission::Assault,
                }),
            )
            .unwrap();
        launched(&events)
    }

    #[test]
    fn the_routes_have_names_and_admin_numbers() {
        let settings = Settings::defaults();
        let names: Vec<&str> = Route::ALL.iter().map(|route| route.label()).collect();
        assert_eq!(names, vec!["Kernpassage", "Schlundpassage", "Stromroute"]);
        let at = |route: Route| route.effect(&settings, GameMs(0));
        assert_eq!(
            (at(Route::Core).time, at(Route::Core).burn, at(Route::Core).loss),
            (600, 1000, 80)
        );
        assert_eq!(
            (at(Route::Gulf).time, at(Route::Gulf).burn, at(Route::Gulf).loss),
            (500, 1000, 120)
        );
        assert_eq!(
            (at(Route::Stream).time, at(Route::Stream).burn, at(Route::Stream).loss),
            (1100, 700, 0)
        );
    }

    #[test]
    fn the_core_passage_is_faster_and_costs_ships() {
        let (mut world, settings, fleet, capital) = lea_with(100, galaxy_level());
        let target = elsewhere(&world, capital, capital.galaxy);
        let (span, fuel) = direct(&world, &settings, fleet, target);
        let events = pass_to(&mut world, &settings, fleet, target, Route::Core).unwrap();
        let (quick, burnt) = launched(&events);
        assert_eq!(quick, span * 600 / 1000);
        assert_eq!(burnt, fuel);
        assert_eq!(events.len(), 2);
        assert!(matches!(
            &events[1].kind,
            EventKind::Fleet(FleetEvent::Passed {
                route: Route::Core,
                lost: 8,
                ..
            })
        ));
        assert_eq!(world.navy.fleets[&fleet].size(), 92);
    }

    #[test]
    fn the_gulf_passage_halves_the_time_between_galaxies() {
        let (mut world, settings, fleet, capital) = lea_with(100, cluster_level());
        let target = elsewhere(&world, capital, capital.galaxy + 1);
        let (span, fuel) = direct(&world, &settings, fleet, target);
        let events = pass_to(&mut world, &settings, fleet, target, Route::Gulf).unwrap();
        assert_eq!(launched(&events), (span * 500 / 1000, fuel));
        assert_eq!(world.navy.fleets[&fleet].size(), 88);
    }

    #[test]
    fn the_stream_route_saves_promethium_and_loses_no_ship() {
        let (mut world, settings, fleet, capital) = lea_with(100, neighbour_level());
        let target = elsewhere(&world, capital, capital.galaxy + 1);
        let (span, fuel) = direct(&world, &settings, fleet, target);
        world.gates.streams.clear();
        assert_eq!(
            pass_to(&mut world, &settings, fleet, target, Route::Stream),
            Err(Refusal::NotAllowed(
                "Zwischen diesen Galaxien trägt kein Dunkle-Materie-Strom"
            ))
        );
        world.gates.streams.push(Stream {
            first: capital.galaxy,
            second: target.galaxy,
            matter: 0,
        });
        assert!(
            pass_to(&mut world, &settings, fleet, target, Route::Stream).is_err(),
            "dried up"
        );
        world.gates.streams[0].matter = 1000;
        let events = pass_to(&mut world, &settings, fleet, target, Route::Stream).unwrap();
        assert_eq!(launched(&events), (span * 1100 / 1000, fuel * 700 / 1000));
        assert_eq!(world.navy.fleets[&fleet].size(), 100);
        assert!(matches!(
            &events[1].kind,
            EventKind::Fleet(FleetEvent::Passed { lost: 0, .. })
        ));
    }

    #[test]
    fn a_route_needs_its_galaxies_and_its_astronomie() {
        let (mut world, settings, fleet, capital) = lea_with(10, 0);
        let near = elsewhere(&world, capital, capital.galaxy);
        let far = elsewhere(&world, capital, capital.galaxy + 1);
        let refused = |world: &mut World, target, route| match pass_to(world, &settings, fleet, target, route) {
            Err(Refusal::NotAllowed(text)) => text,
            other => panic!("{other:?}"),
        };
        assert!(refused(&mut world, near, Route::Core).contains("„Galaxie“"));
        assert!(refused(&mut world, far, Route::Core).contains("eigene Galaxie"));
        assert!(refused(&mut world, near, Route::Gulf).contains("benachbarten Galaxien"));
        assert!(refused(&mut world, far, Route::Gulf).contains("„Galaxienhaufen“"));
        assert!(refused(&mut world, near, Route::Stream).contains("zwischen zwei Galaxien"));
        assert!(refused(&mut world, far, Route::Stream).contains("„Nachbargalaxie“"));
        world.research.realms.entry(LEA).or_default().astronomy = galaxy_level();
        assert!(refused(&mut world, far, Route::Gulf).contains("„Galaxienhaufen“"));
        assert_eq!(world.navy.fleets[&fleet].task, Task::Idle, "a refusal sends nothing");
        let nobody = Command::Pass {
            player: PlayerId(9),
            fleet,
            target: near,
            mission: Mission::Assault,
            route: Route::Core,
        };
        assert_eq!(world.apply(&settings, GameMs(0), &nobody), Err(Refusal::UnknownPlayer));
        assert_eq!(
            pass_to(&mut world, &settings, fleet + 5, near, Route::Core),
            Err(Refusal::Fleet(FleetRefusal::UnknownFleet))
        );
    }

    #[test]
    fn the_losses_take_the_share_and_draw_the_remainder() {
        let (mut world, _, fleet, _) = lea_with(3, 0);
        assert_eq!(world.navy.lose_ships(fleet, 0, Rng::new(1)), 0);
        assert_eq!(world.navy.fleets[&fleet].size(), 3);
        // 3 ships at 500 ‰: one for sure, the second with a draw below 500.
        let mut lost = Vec::new();
        for seed in 0..40 {
            let mut copy = world.clone();
            lost.push(copy.navy.lose_ships(fleet, 500, Rng::new(seed)));
        }
        assert!(lost.iter().all(|many| (1..=2).contains(many)), "{lost:?}");
        assert!(lost.contains(&1) && lost.contains(&2), "{lost:?}");
        assert_eq!(world.navy.lose_ships(9, 500, Rng::new(1)), 0, "no such fleet");
        assert_eq!(world.navy.lose_ships(fleet, 1000, Rng::new(1)), 3);
        assert!(!world.navy.fleets.contains_key(&fleet), "a fleet without ships is gone");
    }

    #[test]
    fn a_draw_on_the_edge_of_the_share_saves_the_ship() {
        let (world, _, fleet, _) = lea_with(1, 0);
        let edge = (0..100_000_u64)
            .find(|seed| Rng::new(*seed).below(1000) == 500)
            .unwrap();
        let mut spared = world.clone();
        assert_eq!(spared.navy.lose_ships(fleet, 500, Rng::new(edge)), 0);
        let below = (0..100_000_u64)
            .find(|seed| Rng::new(*seed).below(1000) == 499)
            .unwrap();
        let mut hit = world.clone();
        assert_eq!(hit.navy.lose_ships(fleet, 500, Rng::new(below)), 1);
    }

    #[test]
    fn the_draw_follows_the_state_of_the_round() {
        let (mut world, mut settings, fleet, capital) = lea_with(1, galaxy_level());
        settings.change(Param::PassageCoreLoss, 500, GameMs(0), false).unwrap();
        settings.change(Param::UniverseSeed, 12_345, GameMs(0), false).unwrap();
        let target = elsewhere(&world, capital, capital.galaxy);
        let mut outcomes = Vec::new();
        for turn in 0..40 {
            world.seq = turn;
            let mut copy = world.clone();
            let events = pass_to(&mut copy, &settings, fleet, target, Route::Core).unwrap();
            let Some(EventKind::Fleet(FleetEvent::Passed { lost, .. })) = events.last().map(|event| &event.kind) else {
                panic!("{events:?}");
            };
            let again = pass_to(&mut world.clone(), &settings, fleet, target, Route::Core).unwrap();
            assert_eq!(events, again, "the same state draws the same ships");
            let seed = SEED ^ (copy.seq - 1);
            assert_eq!(*lost, i64::from(Rng::new(seed).below(1000) < 500), "turn {turn}");
            outcomes.push(*lost);
        }
        assert!(outcomes.contains(&0) && outcomes.contains(&1), "{outcomes:?}");
    }

    #[test]
    fn a_refused_launch_loses_no_ship() {
        let (mut world, settings, fleet, capital) = lea_with(100, galaxy_level());
        let target = elsewhere(&world, capital, capital.galaxy);
        world
            .universe
            .planets
            .get_mut(&capital)
            .unwrap()
            .stock
            .insert(Good::Promethium, 0);
        assert!(matches!(
            pass_to(&mut world, &settings, fleet, target, Route::Core),
            Err(Refusal::Fleet(FleetRefusal::NoFuel(_)))
        ));
        assert_eq!(world.navy.fleets[&fleet].size(), 100);
    }

    #[test]
    fn the_gulf_leads_only_between_neighbouring_galaxies() {
        let (world, _, _, capital) = lea_with(10, cluster_level());
        let first = elsewhere(&world, capital, 1);
        let second = elsewhere(&world, capital, 2);
        let third = elsewhere(&world, capital, 3);
        assert_eq!(
            Route::Gulf.allowed(&world, LEA, first, third),
            Err(Refusal::NotAllowed(
                "Die Schlundpassage führt nur zwischen zwei benachbarten Galaxien"
            ))
        );
        assert_eq!(Route::Gulf.allowed(&world, LEA, first, second), Ok(()));
        assert_eq!(Route::Gulf.allowed(&world, LEA, third, second), Ok(()));
    }

    #[test]
    fn a_model_without_ships_left_is_dropped_from_the_fleet() {
        let (mut world, _, fleet, _) = lea_with(10, 0);
        let small = Model::Standard(Hull::Interceptor);
        world.navy.fleets.get_mut(&fleet).unwrap().ships.insert(small, 1);
        let mut dropped = 0;
        for seed in 0..50 {
            let mut copy = world.clone();
            copy.navy.lose_ships(fleet, 500, Rng::new(seed));
            let ships = &copy.navy.fleets[&fleet].ships;
            assert!(ships.values().all(|many| *many > 0), "{ships:?}");
            dropped += i32::from(!ships.contains_key(&small));
        }
        assert!(dropped > 0, "the lone interceptor is lost in some draws");
    }
}
