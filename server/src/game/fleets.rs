//! The German sentences of the events of the fleets for the Protokoll and
//! the feed (okf/features/fleets-battle.md).

use polis_core::fleets::{FleetEvent, Mission};
use polis_core::{GameMs, Place};

use super::{Round, describe_world};
use crate::game::notices::largest_unit;

/// The chronicle line of a launch.
fn launch_line(
    round: &Round,
    actor: &str,
    (fleet, target, mission): (&str, Place, Mission),
    (arrive, fuel): (GameMs, i64),
) -> String {
    let direction = match mission {
        Mission::Assault => "zum Angriff auf",
        Mission::Station | Mission::Return => "nach",
    };
    format!(
        "{actor} schickt {fleet} {direction} {} ({target}), Ankunft {}, {fuel} Promethium",
        describe_world(round, target),
        largest_unit(arrive.0 - round.world.settled.0)
    )
}

/// The chronicle line of a passage.
fn passage_line(actor: &str, fleet: &str, route: polis_core::passage::Route, lost: i64) -> String {
    let outcome = if lost == 0 {
        "keine Verluste".to_owned()
    } else {
        format!("{lost} Schiffe verloren")
    };
    format!("{actor} fliegt mit {fleet} die {}: {outcome}", route.label())
}

/// The action and the sentence of an event of the fleets.
#[must_use]
pub fn describe(round: &Round, event: &FleetEvent) -> (&'static str, String) {
    let actor = round.name_of(event.player());
    let navy = &round.world.navy;
    let fleet_name = |id: &u32| {
        navy.fleets
            .get(id)
            .map_or_else(|| format!("Flotte {id}"), |fleet| fleet.name.clone())
    };
    match event {
        FleetEvent::Drafted { name, hull, .. } => (
            "Entwurf",
            format!("{actor} beginnt den Entwurf {name} ({})", hull.label()),
        ),
        FleetEvent::Refitted {
            design, part, count, ..
        } => (
            "Entwurf",
            format!(
                "{actor} setzt im Entwurf {} {} auf {count}",
                navy.model_name(polis_core::fleets::Model::Custom(*design)),
                part.label()
            ),
        ),
        FleetEvent::Developing { design, price, .. } => (
            "Entwurf",
            format!(
                "{actor} lässt den Entwurf {} entwickeln für {} Adamant und {} Psikristall",
                navy.model_name(polis_core::fleets::Model::Custom(*design)),
                price.adamant,
                price.psikristall
            ),
        ),
        FleetEvent::ShipsOrdered {
            world,
            model,
            count,
            price,
            ..
        } => (
            "Werft",
            format!(
                "{actor} gibt auf {} {count} {} in Bau für {} Adamant und {} Psikristall",
                describe_world(round, *world),
                navy.model_name(*model),
                price.adamant,
                price.psikristall
            ),
        ),
        FleetEvent::StanceSet { fleet, stance, .. } => (
            "Flotte",
            format!("{actor} stellt {} auf {}", fleet_name(fleet), stance.label()),
        ),
        FleetEvent::FocusSet { fleet, focus, .. } => (
            "Flotte",
            format!("{actor} gibt {} den Zielvorrang {}", fleet_name(fleet), focus.label()),
        ),
        FleetEvent::Launched {
            fleet,
            target,
            mission,
            arrive,
            fuel,
            ..
        } => (
            "Flug",
            launch_line(round, &actor, (&fleet_name(fleet), *target, *mission), (*arrive, *fuel)),
        ),
        FleetEvent::Passed { fleet, route, lost, .. } => {
            ("Flug", passage_line(&actor, &fleet_name(fleet), *route, *lost))
        }
        FleetEvent::Recalled { fleet, .. } => ("Flug", format!("{actor} ruft {} zurück", fleet_name(fleet))),
        FleetEvent::RingRaising {
            world, level, price, ..
        } => (
            "Abwehr",
            format!(
                "{actor} baut den Verteidigungsring von {} auf Stufe {level} für {} Adamant und {} Psikristall",
                describe_world(round, *world),
                price.adamant,
                price.psikristall
            ),
        ),
        FleetEvent::BattleOrdered { battle, sheet, .. } => (
            "Schlacht",
            format!(
                "{actor} befiehlt in Schlacht {battle} ab Runde {}: {}, {}, {}{}",
                sheet.from,
                sheet.position.label(),
                sheet.focus.label(),
                sheet.energy.label(),
                if sheet.hold { ", auf Gedeih und Verderb" } else { "" }
            ),
        ),
    }
}

#[cfg(test)]
mod tests {
    use polis_core::fleets::battle::Focus;
    use polis_core::fleets::design::{Hull, Part};
    use polis_core::fleets::{Model, Stance};
    use polis_core::universe::Price;
    use polis_core::{Command, GameMs, PlayerId, Settings};

    use super::*;

    struct Fixture {
        round: Round,
        player: PlayerId,
        world: polis_core::Place,
        price: Price,
        name: String,
    }

    fn fixture() -> Fixture {
        let mut round = Round::for_tests();
        round
            .world
            .apply(
                &Settings::defaults(),
                GameMs(0),
                &Command::Join { name: "Lea".to_owned() },
            )
            .unwrap();
        let player = PlayerId(1);
        let world = round.world.players[&player].capital.unwrap();
        let price = Price {
            adamant: 5,
            psikristall: 2,
        };
        let name = describe_world(&round, world);
        Fixture {
            round,
            player,
            world,
            price,
            name,
        }
    }

    fn check(fixture: &Fixture, cases: Vec<(FleetEvent, String)>) {
        for (event, sentence) in cases {
            assert_eq!(describe(&fixture.round, &event).1, sentence);
        }
    }

    #[test]
    fn the_events_of_yards_and_designs_read_as_sentences() {
        let fixture = fixture();
        let Fixture {
            player,
            world,
            price,
            ref name,
            ..
        } = fixture;
        let cases = vec![
            (
                FleetEvent::Drafted {
                    player,
                    design: 1,
                    hull: Hull::Frigate,
                    name: "Igel".to_owned(),
                },
                "Lea beginnt den Entwurf Igel (Fregatte)".to_owned(),
            ),
            (
                FleetEvent::Refitted {
                    player,
                    design: 1,
                    part: Part::Wing,
                    count: 3,
                },
                "Lea setzt im Entwurf d1 Flügel auf 3".to_owned(),
            ),
            (
                FleetEvent::Developing {
                    player,
                    design: 1,
                    price,
                    ready: GameMs(9),
                },
                "Lea lässt den Entwurf d1 entwickeln für 5 Adamant und 2 Psikristall".to_owned(),
            ),
            (
                FleetEvent::ShipsOrdered {
                    player,
                    world,
                    model: Model::Standard(Hull::Interceptor),
                    count: 4,
                    price,
                    done: GameMs(9),
                },
                format!("Lea gibt auf {name} 4 Abfangjäger in Bau für 5 Adamant und 2 Psikristall"),
            ),
            (
                FleetEvent::StanceSet {
                    player,
                    fleet: 7,
                    stance: Stance::Raid,
                },
                "Lea stellt Flotte 7 auf Raubzug".to_owned(),
            ),
            (
                FleetEvent::FocusSet {
                    player,
                    fleet: 7,
                    focus: Focus::Large,
                },
                "Lea gibt Flotte 7 den Zielvorrang Großkampfschiffe zuerst".to_owned(),
            ),
        ];
        check(&fixture, cases);
    }

    #[test]
    fn the_events_of_flights_and_rings_read_as_sentences() {
        let fixture = fixture();
        let Fixture {
            player,
            world,
            price,
            ref name,
            ..
        } = fixture;
        let cases = vec![
            (
                FleetEvent::Launched {
                    player,
                    fleet: 7,
                    target: world,
                    mission: Mission::Station,
                    arrive: GameMs(3_600_000),
                    fuel: 12,
                },
                format!("Lea schickt Flotte 7 nach {name} ({world}), Ankunft 1 h, 12 Promethium"),
            ),
            (
                FleetEvent::Launched {
                    player,
                    fleet: 7,
                    target: world,
                    mission: Mission::Assault,
                    arrive: GameMs(60_000),
                    fuel: 1,
                },
                format!("Lea schickt Flotte 7 zum Angriff auf {name} ({world}), Ankunft 1 Min, 1 Promethium"),
            ),
            (
                FleetEvent::Passed {
                    player,
                    fleet: 7,
                    route: polis_core::passage::Route::Core,
                    lost: 3,
                },
                "Lea fliegt mit Flotte 7 die Kernpassage: 3 Schiffe verloren".to_owned(),
            ),
            (
                FleetEvent::Passed {
                    player,
                    fleet: 7,
                    route: polis_core::passage::Route::Stream,
                    lost: 0,
                },
                "Lea fliegt mit Flotte 7 die Stromroute: keine Verluste".to_owned(),
            ),
            (
                FleetEvent::Recalled {
                    player,
                    fleet: 7,
                    arrive: GameMs(9),
                },
                "Lea ruft Flotte 7 zurück".to_owned(),
            ),
            (
                FleetEvent::RingRaising {
                    player,
                    world,
                    level: 2,
                    price,
                    ready: GameMs(9),
                },
                format!("Lea baut den Verteidigungsring von {name} auf Stufe 2 für 5 Adamant und 2 Psikristall"),
            ),
            (
                FleetEvent::BattleOrdered {
                    player,
                    battle: 4,
                    sheet: polis_core::fleets::orders::Sheet {
                        from: 3,
                        hold: true,
                        ..polis_core::fleets::orders::Sheet::default()
                    },
                },
                "Lea befiehlt in Schlacht 4 ab Runde 3: In der Linie, Jäger zuerst, Ausgeglichen, auf Gedeih und Verderb"
                    .to_owned(),
            ),
        ];
        check(&fixture, cases);
    }

    #[test]
    fn a_named_fleet_reads_by_its_name() {
        let Fixture {
            mut round,
            player,
            world,
            ..
        } = fixture();
        let id = round.world.navy.add_fleet(polis_core::fleets::Fleet {
            owner: player,
            name: "Heimatflotte".to_owned(),
            home: world,
            place: world,
            ships: std::collections::BTreeMap::new(),
            stance: Stance::Hold,
            focus: Focus::Small,
            commander: None,
            task: polis_core::fleets::Task::Idle,
        });
        let recalled = FleetEvent::Recalled {
            player,
            fleet: id,
            arrive: GameMs(0),
        };
        assert_eq!(
            describe(&round, &recalled),
            ("Flug", "Lea ruft Heimatflotte zurück".to_owned())
        );
        let event = polis_core::Event {
            seq: 9,
            happened: GameMs(0),
            settings_version: 0,
            kind: polis_core::EventKind::Fleet(recalled),
        };
        assert_eq!(crate::game::describe(&round, &event).0, "Flug");
    }
}
