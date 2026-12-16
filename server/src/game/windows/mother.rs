//! The window of the mother ships (`mutter`, okf/features/fleets-battle.md,
//! „Mother ships“): each mother ship with its salvage ships, freighters and
//! the fleets it carries, where it stands and what that brings per day, and
//! one button per site with the flight time and what it would bring there.

use laravel::time::{SignedDuration, Span, SpanRelativeTo};
use polis_core::fleets::mother::{Mother, MotherCommand, Site};
use polis_core::fleets::{FleetCommand, Task};
use polis_core::{Command, Param};
use serde_json::{Value, json};

use super::fleets::{Look, button, line, section};
use super::universe::{Line, grouped};
use super::{Action, Viewer};
use crate::game::notices::{largest_unit, left_label};

/// The window key.
pub const KEYS: &[&str] = &["mutter"];

/// Move a mother ship (`data-a` = `<mother>:<site>`).
pub const MOVE: &str = "mutter-verlegen";
/// Build a freighter (`data-a` = mother).
pub const FREIGHTER: &str = "mutter-frachter";
/// Take a fleet on board (`data-a` = `<mother>:<fleet>`).
pub const BOARD: &str = "mutter-an-bord";
/// Let the fleets on board leave (`data-a` = mother).
pub const UNLOAD: &str = "mutter-ausladen";

/// The milliseconds of a day of game time.
fn day_ms() -> i64 {
    Span::new()
        .days(1)
        .to_duration(SpanRelativeTo::days_are_24_hours())
        .ok()
        .and_then(|length: SignedDuration| i64::try_from(length.as_millis()).ok())
        .unwrap_or(i64::MAX)
}

/// What a delivery of `amount` every `span` ms is per day.
fn per_day(amount: i64, span: i64) -> i64 {
    amount.saturating_mul(day_ms()) / span.max(1)
}

fn good_label(site: Site) -> &'static str {
    site.good().map_or("", |good| good.label())
}

fn carried_text(look: &Look<'_>, id: u32) -> String {
    let navy = look.navy();
    let fleets: Vec<String> = navy
        .carried(id)
        .filter_map(|fleet| navy.fleets.get(&fleet))
        .map(|fleet| format!("{} mit {} Schiffen", fleet.name, grouped(fleet.size())))
        .collect();
    if fleets.is_empty() {
        "leer".to_owned()
    } else {
        fleets.join(", ")
    }
}

fn place_line(look: &Look<'_>, mother: &Mother) -> Line {
    let rules = look.rules();
    let span = rules.value(Param::FleetsMotherDeliveryMs);
    let text = match mother.moving {
        Some(step) => format!(
            "Ort: unterwegs nach {}, Ankunft {}",
            step.site.label(),
            left_label(step.arrive.0 - look.moment())
        ),
        None if mother.site == Site::Orbit => format!(
            "Ort: {} ({}) · wartet im Orbit, bringt 0 je Tag",
            mother.site.label(),
            look.world_name(mother.home)
        ),
        None => format!(
            "Ort: {} · +{} {} je Tag, Frachter fliegen heim nach {}",
            mother.site.label(),
            grouped(per_day(mother.yield_at(mother.site, rules), span)),
            good_label(mother.site),
            look.world_name(mother.home)
        ),
    };
    line(text)
}

fn site_buttons(look: &Look<'_>, id: u32, mother: &Mother) -> Line {
    let rules = look.rules();
    let astronomy = polis_core::research::astronomy(&look.world, look.seat);
    let travel = rules.value(Param::FleetsMotherTravelMs);
    let span = rules.value(Param::FleetsMotherDeliveryMs);
    let free = mother.moving.is_none();
    let buttons = Site::ALL
        .iter()
        .copied()
        .filter(|site| *site != mother.site)
        .map(|site| {
            let known = site.astronomy(rules) <= astronomy;
            button(site.label(), MOVE, format!("{id}:{}", site.code()), free && known)
        })
        .collect();
    let brings: Vec<String> = Site::ALL
        .iter()
        .copied()
        .filter(|site| *site != mother.site && *site != Site::Orbit)
        .map(|site| {
            if site.astronomy(rules) <= astronomy {
                format!(
                    "{} bringt dort +{} {} je Tag",
                    site.label(),
                    grouped(per_day(mother.yield_at(site, rules), span)),
                    good_label(site)
                )
            } else {
                format!("{} kennt deine Astronomie noch nicht", site.label())
            }
        })
        .collect();
    Line {
        text: format!("Verlegen: Flug {} zu jedem Ort", largest_unit(travel)),
        note: Some(brings.join(" · ")),
        warn: false,
        buttons,
    }
}

fn mother_lines(look: &Look<'_>, id: u32, mother: &Mother) -> Vec<Line> {
    let rules = look.rules();
    let docked = mother.site == Site::Orbit && mother.moving.is_none();
    let navy = look.navy();
    let boarding: Vec<_> = navy
        .fleets_of(look.seat)
        .filter(|(_, fleet)| docked && fleet.task == Task::Idle && fleet.place == mother.home && fleet.size() > 0)
        .map(|(fleet, found)| button(format!("{} an Bord", found.name), BOARD, format!("{id}:{fleet}"), true))
        .collect();
    let mut hold = Line {
        text: format!(
            "{} Bergungsschiffe · {} Frachter · trägt: {}",
            grouped(mother.salvage),
            grouped(mother.freighters),
            carried_text(look, id)
        ),
        note: Some(format!(
            "Ein Frachter kostet {} Adamant von {} und bringt {} je Lieferung",
            grouped(rules.value(Param::FleetsMotherFreighterPrice)),
            look.world_name(mother.home),
            grouped(rules.value(Param::FleetsMotherFreighterLoad))
        )),
        warn: false,
        buttons: vec![button("Frachter bauen", FREIGHTER, id.to_string(), true)],
    };
    hold.buttons.extend(boarding);
    if docked && navy.carried(id).next().is_some() {
        hold.buttons
            .push(button("Flotten ausladen", UNLOAD, id.to_string(), true));
    }
    vec![place_line(look, mother), hold, site_buttons(look, id, mother)]
}

fn mothers_view(look: &Look<'_>) -> Value {
    let mut sections = vec![section(
        "MUTTERSCHIFFE",
        vec![line(
            "Ein Mutterschiff ist deine Basis fern der Heimat. Es bleibt am Fundort, seine Bergungsschiffe bauen ab, \
             und es schickt die Frachter von selbst nach Hause. Es ist langsam, trägt aber ganze Flotten. \
             Bauen kann es nur Frachter.",
        )],
    )];
    let own: Vec<(u32, &Mother)> = look
        .navy()
        .mothers
        .iter()
        .filter(|(_, mother)| mother.owner == look.seat)
        .map(|(id, mother)| (*id, mother))
        .collect();
    if own.is_empty() {
        sections.push(section(
            "KEIN MUTTERSCHIFF",
            vec![line("Eine Werft baut ein Mutterschiff aus dem Rumpf Mutterschiff.")],
        ));
    }
    for (id, mother) in own {
        sections.push(section(&mother.name.to_uppercase(), mother_lines(look, id, mother)));
    }
    json!({ "title": "Mutterschiffe", "sections": sections })
}

/// The window of the mother ships.
#[must_use]
pub fn view(viewer: Viewer<'_>, window_key: &str, _argument: Option<&str>) -> Option<Value> {
    KEYS.contains(&window_key).then(|| mothers_view(&Look::new(viewer)))
}

fn pair(argument: &str) -> Option<(u32, &str)> {
    let (mother, rest) = argument.split_once(':')?;
    Some((mother.parse().ok()?, rest))
}

/// The actions of the mother ships.
#[must_use]
pub fn action(viewer: Viewer<'_>, action: Action<'_>) -> Option<Result<Command, String>> {
    let player = viewer.seat;
    let unknown = || format!("Unbekannte Angabe: {}", action.argument);
    let number = || action.argument.parse::<u32>().map_err(|_| unknown());
    let command = match action.name {
        MOVE => pair(action.argument)
            .and_then(|(mother, code)| Some((mother, Site::from_code(code)?)))
            .map(|(mother, site)| MotherCommand::Move { player, mother, site })
            .ok_or_else(unknown),
        FREIGHTER => number().map(|mother| MotherCommand::BuildFreighter { player, mother }),
        BOARD => pair(action.argument)
            .and_then(|(mother, fleet)| Some((mother, fleet.parse().ok()?)))
            .map(|(mother, fleet)| MotherCommand::Board { player, mother, fleet })
            .ok_or_else(unknown),
        UNLOAD => number().map(|mother| MotherCommand::Unload { player, mother }),
        _ => return None,
    };
    Some(command.map(|order| Command::Fleet(FleetCommand::Mother(order))))
}

#[cfg(test)]
mod tests {
    use polis_core::fleets::mother::Move;
    use polis_core::{GameMs, PlayerId, Settings};

    use super::*;
    use crate::game::Round;
    use crate::game::seeds::fleets::{data, mothers, stage};

    const LEA: PlayerId = PlayerId(1);
    const KALTMARK: PlayerId = PlayerId(2);

    fn round(carriers: bool) -> Round {
        let mut round = Round::for_tests();
        round.clock.frozen = Some(GameMs(0));
        for name in ["Lea", "Haus Kaltmark"] {
            round
                .world
                .apply(
                    &Settings::defaults(),
                    GameMs(0),
                    &Command::Join { name: name.to_owned() },
                )
                .unwrap();
        }
        let data = data().unwrap();
        stage(&mut round.world, LEA, KALTMARK, &data, false);
        if carriers {
            mothers(&mut round.world, LEA, &data);
        }
        round
    }

    fn shown(round: &Round, seat: PlayerId) -> String {
        view(Viewer { round, seat }, "mutter", None).unwrap().to_string()
    }

    fn act(round: &Round, name: &str, argument: &str) -> Option<Result<Command, String>> {
        action(
            Viewer { round, seat: LEA },
            Action {
                window: "mutter",
                name,
                argument,
            },
        )
    }

    fn ids(round: &Round) -> (u32, u32) {
        let mut ids = round.world.navy.mothers.keys().copied();
        (ids.next().unwrap(), ids.next().unwrap())
    }

    #[test]
    fn each_mother_ship_shows_place_yield_hold_and_the_sites() {
        let round = round(true);
        let (anvil, patience) = ids(&round);
        let text = shown(&round, LEA);
        for fact in [
            "Ein Mutterschiff ist deine Basis fern der Heimat.",
            "MUTTERSCHIFF „AMBOSS“",
            "Ort: Heimatorbit (Aurelia) · wartet im Orbit, bringt 0 je Tag",
            "4 Bergungsschiffe · 2 Frachter · trägt: leer",
            "Ein Frachter kostet 6.000 Adamant von Aurelia und bringt 12.000 je Lieferung",
            "Verlegen: Flug 2 T zu jedem Ort",
            "Aschenkrone bringt dort +24.000 Adamant je Tag",
            "Asteroidengürtel bringt dort +15.000 Adamant je Tag",
            "Dunkle-Materie-Strom bringt dort +12.000 Psikristall je Tag",
            "Der Schlund bringt dort +9.000 Promethium je Tag",
            "MUTTERSCHIFF „GEDULD“",
            "Ort: Aschenkrone · +36.000 Adamant je Tag, Frachter fliegen heim nach Aurelia",
            "6 Bergungsschiffe · 3 Frachter · trägt: Wachgeschwader mit 40 Schiffen",
            "Heimatflotte Aurelia an Bord",
        ] {
            assert!(text.contains(fact), "{fact} in {text}");
        }
        assert!(
            text.contains(&format!("\"argument\":\"{anvil}:aschenkrone\",\"enabled\":true")),
            "{text}"
        );
        assert!(!text.contains(&format!("{patience}:aschenkrone")), "{text}");
        assert!(
            text.contains(&format!("\"argument\":\"{patience}:orbit\",\"enabled\":true")),
            "{text}"
        );
        assert!(!text.contains("Flotten ausladen"), "{text}");
        let fleets = crate::game::windows::view(
            Viewer {
                round: &round,
                seat: LEA,
            },
            "flotten",
            None,
        )
        .unwrap()
        .to_string();
        assert!(fleets.contains("an Bord von Mutterschiff „Geduld“"), "{fleets}");
    }

    #[test]
    fn a_moving_ship_and_unknown_sites_have_no_open_way() {
        let mut round = round(true);
        let (anvil, patience) = ids(&round);
        round.world.research.realms.entry(LEA).or_default().astronomy = 0;
        let ship = round.world.navy.mothers.get_mut(&patience).unwrap();
        ship.site = Site::Orbit;
        ship.moving = Some(Move {
            site: Site::Schlund,
            arrive: GameMs(3_600_000),
        });
        let text = shown(&round, LEA);
        assert!(
            text.contains("Ort: unterwegs nach Der Schlund, Ankunft noch 1 h"),
            "{text}"
        );
        assert!(text.contains("Aschenkrone kennt deine Astronomie noch nicht"), "{text}");
        assert!(
            text.contains(&format!("\"argument\":\"{anvil}:aschenkrone\",\"enabled\":false")),
            "{text}"
        );
        assert!(
            text.contains(&format!("\"argument\":\"{anvil}:guertel\",\"enabled\":true")),
            "{text}"
        );
        assert!(
            text.contains(&format!("\"argument\":\"{patience}:guertel\",\"enabled\":false")),
            "{text}"
        );
        round.world.navy.mothers.get_mut(&patience).unwrap().moving = None;
        let text = shown(&round, LEA);
        assert!(text.contains("Flotten ausladen"), "{text}");
        let other = shown(&round, KALTMARK);
        assert!(other.contains("KEIN MUTTERSCHIFF"), "{other}");
        assert!(!other.contains("AMBOSS"), "{other}");
        assert_eq!(
            view(
                Viewer {
                    round: &round,
                    seat: LEA
                },
                "mutterschiff",
                None
            ),
            None
        );
    }

    #[test]
    fn a_realm_without_mother_ships_learns_where_they_come_from() {
        let round = round(false);
        let text = shown(&round, LEA);
        assert!(
            text.contains("Eine Werft baut ein Mutterschiff aus dem Rumpf Mutterschiff."),
            "{text}"
        );
    }

    #[test]
    fn actions_become_commands_of_the_mother_ships() {
        let round = round(true);
        let order = |order| Some(Ok(Command::Fleet(FleetCommand::Mother(order))));
        assert_eq!(
            act(&round, MOVE, "7:schlund"),
            order(MotherCommand::Move {
                player: LEA,
                mother: 7,
                site: Site::Schlund
            })
        );
        assert!(matches!(act(&round, MOVE, "7:mond"), Some(Err(_))));
        assert!(matches!(act(&round, MOVE, "x:schlund"), Some(Err(_))));
        assert!(matches!(act(&round, MOVE, "7"), Some(Err(_))));
        assert_eq!(
            act(&round, FREIGHTER, "7"),
            order(MotherCommand::BuildFreighter { player: LEA, mother: 7 })
        );
        assert!(matches!(act(&round, FREIGHTER, "x"), Some(Err(_))));
        assert_eq!(
            act(&round, BOARD, "7:3"),
            order(MotherCommand::Board {
                player: LEA,
                mother: 7,
                fleet: 3
            })
        );
        assert!(matches!(act(&round, BOARD, "7:x"), Some(Err(_))));
        assert_eq!(
            act(&round, UNLOAD, "7"),
            order(MotherCommand::Unload { player: LEA, mother: 7 })
        );
        assert_eq!(act(&round, "anderes", "7"), None);
    }

    #[test]
    fn a_day_is_the_unit_of_the_yield() {
        assert_eq!(per_day(1000, day_ms()), 1000);
        assert_eq!(per_day(1000, day_ms() / 2), 2000);
        assert_eq!(per_day(1000, 0), 1000 * day_ms());
        assert_eq!(good_label(Site::Orbit), "");
    }
}
