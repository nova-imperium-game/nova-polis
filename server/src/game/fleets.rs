//! The German sentences of the events of the fleets for the Protokoll and
//! the feed (okf/features/fleets-battle.md).

use polis_core::fleets::captains::{CaptainEvent, name_of};
use polis_core::fleets::marque::MarqueEvent;
use polis_core::fleets::mother::MotherEvent;
use polis_core::fleets::union::UnionEvent;
use polis_core::fleets::{FleetEvent, Mission};
use polis_core::{GameMs, Place};

use super::{Round, describe_world};
use crate::game::notices::largest_unit;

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
            launched(round, &actor, &fleet_name(fleet), *target, *mission, *arrive, *fuel),
        ),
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
        FleetEvent::Union(done) => ("Verband", union_sentence(round, &actor, done, &fleet_name)),
        FleetEvent::Mother(done) => ("Mutterschiff", mother_sentence(round, &actor, done)),
        FleetEvent::Marque(done) => ("Kaperbrief", marque_sentence(round, &actor, done)),
        FleetEvent::Captain(done) => ("Freier Kapitän", captain_sentence(round, &actor, done)),
    }
}

fn launched(
    round: &Round,
    actor: &str,
    fleet: &str,
    target: Place,
    mission: Mission,
    arrive: GameMs,
    fuel: i64,
) -> String {
    format!(
        "{actor} schickt {fleet} {} {} ({target}), Ankunft {}, {fuel} Promethium",
        match mission {
            Mission::Assault => "zum Angriff auf",
            Mission::Station | Mission::Return => "nach",
        },
        describe_world(round, target),
        largest_unit(arrive.0 - round.world.settled.0)
    )
}

fn union_name(round: &Round, union: u32) -> String {
    round.world.navy.unions.get(&union).map_or_else(
        || format!("Verband {union}"),
        |found| format!("Verband „{}“", found.name),
    )
}

fn union_sentence(round: &Round, actor: &str, done: &UnionEvent, fleet_name: &dyn Fn(&u32) -> String) -> String {
    match done {
        UnionEvent::Formed { union, target, .. } => format!(
            "{actor} bildet den {} gegen {} ({target})",
            union_name(round, *union),
            describe_world(round, *target)
        ),
        UnionEvent::Joined { union, fleet, .. } => format!(
            "{actor} schickt {} in den {}",
            fleet_name(fleet),
            union_name(round, *union)
        ),
        UnionEvent::Left { union, ended, .. } => {
            if *ended {
                format!("{actor} löst den Verband {union} auf")
            } else {
                format!("{actor} verlässt den {}", union_name(round, *union))
            }
        }
        UnionEvent::Readied { union, ready, .. } => format!(
            "{actor} meldet sich im {} {}",
            union_name(round, *union),
            if *ready { "bereit" } else { "nicht mehr bereit" }
        ),
        UnionEvent::Started {
            union, arrive, fuel, ..
        } => format!(
            "{actor} startet den {}, Ankunft {}, {fuel} Promethium",
            union_name(round, *union),
            largest_unit(arrive.0 - round.world.settled.0)
        ),
    }
}

fn mother_sentence(round: &Round, actor: &str, done: &MotherEvent) -> String {
    let name = |mother: &u32| {
        round
            .world
            .navy
            .mothers
            .get(mother)
            .map_or_else(|| format!("Mutterschiff {mother}"), |found| found.name.clone())
    };
    match done {
        MotherEvent::Moving {
            mother, site, arrive, ..
        } => format!(
            "{actor} verlegt {} nach {}, Ankunft {}",
            name(mother),
            site.label(),
            largest_unit(arrive.0 - round.world.settled.0)
        ),
        MotherEvent::FreighterBuilt { mother, cost, .. } => {
            format!("{actor} baut auf {} einen Frachter für {cost} Adamant", name(mother))
        }
        MotherEvent::Boarded { mother, fleet, .. } => {
            format!("{actor} nimmt Flotte {fleet} an Bord von {}", name(mother))
        }
        MotherEvent::Unloaded { mother, fleets, .. } => format!(
            "{actor} lässt {} Flotten von {} in den Orbit",
            fleets.len(),
            name(mother)
        ),
    }
}

fn marque_sentence(round: &Round, actor: &str, done: &MarqueEvent) -> String {
    match done {
        MarqueEvent::Issued {
            area,
            target,
            until,
            cost,
            ..
        } => format!(
            "{actor} stellt einen Kaperbrief gegen {} im Gebiet {} aus, gültig {}, für {cost} Adamant",
            round.name_of(*target),
            round
                .world
                .trade
                .areas
                .get(area)
                .map_or_else(|| format!("Gebiet {area}"), |found| found.name.clone()),
            largest_unit(until.0 - round.world.settled.0)
        ),
        MarqueEvent::Revoked { marque, .. } => format!("{actor} zieht den Kaperbrief {marque} zurück"),
    }
}

fn captain_sentence(round: &Round, actor: &str, done: &CaptainEvent) -> String {
    let left = |until: &GameMs| largest_unit(until.0 - round.world.settled.0);
    match done {
        CaptainEvent::Hired {
            captain, wage, until, ..
        } => format!(
            "{actor} heuert {} für {wage} Adamant an, Vertrag {}",
            name_of(*captain),
            left(until)
        ),
        CaptainEvent::Bid { captain, wage, .. } => {
            format!(
                "{actor} bietet {} {wage} Adamant für den nächsten Vertrag",
                name_of(*captain)
            )
        }
        CaptainEvent::Renewed {
            captain, wage, until, ..
        } => format!(
            "{actor} verlängert mit {} für {wage} Adamant, Vertrag {}",
            name_of(*captain),
            left(until)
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

    /// A round with the joint attack „Hammer“ (4) and the mother ship Geduld (5) of Lea.
    fn joint_fixture() -> (Fixture, String) {
        use polis_core::fleets::mother::{Mother, Site};
        use polis_core::fleets::union::{Member, Union};
        use std::collections::BTreeMap;

        let mut fixture = fixture();
        let (player, world) = (fixture.player, fixture.world);
        let navy = &mut fixture.round.world.navy;
        navy.unions.insert(
            4,
            Union {
                name: "Hammer".to_owned(),
                leader: player,
                target: world,
                members: BTreeMap::from([(player, Member::default())]),
                arrive: None,
            },
        );
        navy.mothers.insert(
            5,
            Mother {
                owner: player,
                name: "Geduld".to_owned(),
                home: world,
                site: Site::Orbit,
                salvage: 1,
                freighters: 1,
                moving: None,
                next: None,
            },
        );
        let name = describe_world(&fixture.round, world);
        (fixture, name)
    }

    #[test]
    fn the_events_of_joint_attacks_read_as_sentences() {
        let (fixture, name) = joint_fixture();
        let (player, world) = (fixture.player, fixture.world);
        let hour = 3_600_000;
        let cases = vec![
            (
                FleetEvent::Union(UnionEvent::Formed {
                    player,
                    union: 4,
                    target: world,
                }),
                format!("Lea bildet den Verband „Hammer“ gegen {name} ({world})"),
            ),
            (
                FleetEvent::Union(UnionEvent::Joined {
                    player,
                    union: 4,
                    fleet: 9,
                }),
                "Lea schickt Flotte 9 in den Verband „Hammer“".to_owned(),
            ),
            (
                FleetEvent::Union(UnionEvent::Left {
                    player,
                    union: 4,
                    ended: false,
                }),
                "Lea verlässt den Verband „Hammer“".to_owned(),
            ),
            (
                FleetEvent::Union(UnionEvent::Left {
                    player,
                    union: 8,
                    ended: true,
                }),
                "Lea löst den Verband 8 auf".to_owned(),
            ),
            (
                FleetEvent::Union(UnionEvent::Readied {
                    player,
                    union: 8,
                    ready: true,
                }),
                "Lea meldet sich im Verband 8 bereit".to_owned(),
            ),
            (
                FleetEvent::Union(UnionEvent::Readied {
                    player,
                    union: 4,
                    ready: false,
                }),
                "Lea meldet sich im Verband „Hammer“ nicht mehr bereit".to_owned(),
            ),
            (
                FleetEvent::Union(UnionEvent::Started {
                    player,
                    union: 4,
                    arrive: GameMs(hour),
                    fuel: 30,
                }),
                "Lea startet den Verband „Hammer“, Ankunft 1 h, 30 Promethium".to_owned(),
            ),
        ];
        for (event, sentence) in cases {
            let (_, said) = describe(&fixture.round, &event);
            assert_eq!(said, sentence);
        }
    }

    #[test]
    fn the_events_of_letters_and_captains_read_as_sentences() {
        let fixture = fixture();
        let player = fixture.player;
        let hour = 3_600_000;
        let cases = vec![
            (
                FleetEvent::Marque(MarqueEvent::Issued {
                    player,
                    marque: 3,
                    area: 77,
                    target: player,
                    until: GameMs(2 * hour),
                    cost: 30,
                }),
                "Lea stellt einen Kaperbrief gegen Lea im Gebiet Gebiet 77 aus, gültig 2 h, für 30 Adamant".to_owned(),
            ),
            (
                FleetEvent::Marque(MarqueEvent::Revoked { player, marque: 3 }),
                "Lea zieht den Kaperbrief 3 zurück".to_owned(),
            ),
            (
                FleetEvent::Captain(CaptainEvent::Hired {
                    player,
                    captain: 0,
                    fleet: 9,
                    wage: 60,
                    until: GameMs(3 * hour),
                }),
                "Lea heuert Vask Orrin für 60 Adamant an, Vertrag 3 h".to_owned(),
            ),
            (
                FleetEvent::Captain(CaptainEvent::Bid {
                    player,
                    captain: 1,
                    wage: 70,
                }),
                "Lea bietet Mira Teld 70 Adamant für den nächsten Vertrag".to_owned(),
            ),
            (
                FleetEvent::Captain(CaptainEvent::Renewed {
                    player,
                    captain: 1,
                    wage: 80,
                    until: GameMs(hour),
                }),
                "Lea verlängert mit Mira Teld für 80 Adamant, Vertrag 1 h".to_owned(),
            ),
        ];
        check(&fixture, cases);
        let area = *fixture
            .round
            .world
            .trade
            .areas
            .keys()
            .next()
            .expect("a join draws pirate areas");
        let event = FleetEvent::Marque(MarqueEvent::Issued {
            player,
            marque: 3,
            area,
            target: player,
            until: GameMs(hour),
            cost: 30,
        });
        let sentence = describe(&fixture.round, &event).1;
        assert!(sentence.contains(&fixture.round.world.trade.areas[&area].name));
    }

    #[test]
    fn the_events_of_mother_ships_read_as_sentences() {
        use polis_core::fleets::mother::Site;
        use std::collections::BTreeSet;

        let (fixture, _) = joint_fixture();
        let (player, world) = (fixture.player, fixture.world);
        let hour = 3_600_000;
        let cases = vec![
            (
                FleetEvent::Mother(MotherEvent::Moving {
                    player,
                    mother: 5,
                    site: Site::Schlund,
                    arrive: GameMs(2 * hour),
                }),
                "Lea verlegt Geduld nach Der Schlund, Ankunft 2 h".to_owned(),
            ),
            (
                FleetEvent::Mother(MotherEvent::FreighterBuilt {
                    player,
                    mother: 6,
                    cost: 70,
                }),
                "Lea baut auf Mutterschiff 6 einen Frachter für 70 Adamant".to_owned(),
            ),
            (
                FleetEvent::Mother(MotherEvent::Boarded {
                    player,
                    mother: 5,
                    fleet: 2,
                }),
                "Lea nimmt Flotte 2 an Bord von Geduld".to_owned(),
            ),
            (
                FleetEvent::Mother(MotherEvent::Unloaded {
                    player,
                    mother: 5,
                    fleets: BTreeSet::from([2, 3]),
                }),
                "Lea lässt 2 Flotten von Geduld in den Orbit".to_owned(),
            ),
        ];
        for (event, sentence) in cases {
            let (_, said) = describe(&fixture.round, &event);
            assert_eq!(said, sentence);
        }
        assert_eq!(
            describe(
                &fixture.round,
                &FleetEvent::Union(UnionEvent::Formed {
                    player,
                    union: 4,
                    target: world
                })
            )
            .0,
            "Verband"
        );
        assert_eq!(
            describe(
                &fixture.round,
                &FleetEvent::Mother(MotherEvent::FreighterBuilt {
                    player,
                    mother: 5,
                    cost: 1
                })
            )
            .0,
            "Mutterschiff"
        );
    }
}
