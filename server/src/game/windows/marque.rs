//! The window of the letters of marque (`kaperbriefe`,
//! okf/features/fleets-battle.md, „Letters of marque“): the own letters with
//! their loot, the letters against the realm and who issued them, and per
//! pirate area the realms whose routes fly through it, each with a button to
//! issue a letter against it.

use std::collections::BTreeSet;

use polis_core::fleets::FleetCommand;
use polis_core::fleets::marque::{MarqueCommand, fair_target};
use polis_core::trade::routes::route_risk;
use polis_core::trade::{PirateArea, Terms};
use polis_core::{Command, Param, PlayerId};
use serde_json::{Value, json};

use super::fleets::{Look, button, line, noted, percent, section};
use super::universe::{Line, Section, grouped};
use super::{Action, Viewer};
use crate::game::notices::{largest_unit, left_label};

/// The window key.
pub const KEYS: &[&str] = &["kaperbriefe"];

/// Issue a letter (`data-a` = `<area>:<seat>`).
pub const ISSUE: &str = "kaperbrief-ausstellen";
/// Take a letter back (`data-a` = letter).
pub const REVOKE: &str = "kaperbrief-zurueck";

fn area_name(look: &Look<'_>, area: u32) -> String {
    look.world
        .trade
        .areas
        .get(&area)
        .map_or_else(|| format!("Gebiet {area}"), |found| found.name.clone())
}

/// The realms other than the viewer whose routes lose cargo in `area`.
fn crossing(look: &Look<'_>, area: u32) -> BTreeSet<PlayerId> {
    let rules = look.rules();
    let terms = Terms::new(rules.settings, rules.moment);
    look.world
        .trade
        .routes
        .values()
        .filter(|route| route.owner != look.seat)
        .filter(|route| route_risk(&look.world, &terms, route).1 == Some(area))
        .map(|route| route.owner)
        .collect()
}

fn own_section(look: &Look<'_>) -> Section {
    let rules = look.rules();
    let navy = look.navy();
    let mut lines = vec![line(format!(
        "Kaperbriefe {} von {}",
        grouped(i64::try_from(navy.letters_of(look.seat, rules.moment).count()).unwrap_or(i64::MAX)),
        grouped(rules.value(Param::FleetsMarqueLettersMax))
    ))];
    for (id, letter) in navy.letters_of(look.seat, rules.moment) {
        lines.push(Line {
            buttons: vec![button("Zurückziehen", REVOKE, id.to_string(), true)],
            ..line(format!(
                "Gegen {} in {}: {}, erbeutet {}",
                look.round.name_of(letter.target),
                area_name(look, letter.area),
                left_label(letter.until.0 - look.moment()),
                grouped(letter.taken)
            ))
        });
    }
    section("DEINE KAPERBRIEFE", lines)
}

fn hostile_section(look: &Look<'_>) -> Option<Section> {
    let rules = look.rules();
    let lines: Vec<Line> = look
        .navy()
        .letters_against(look.seat, rules.moment)
        .map(|(_, letter)| Line {
            warn: true,
            ..noted(
                format!(
                    "{} lässt in {} deine Routen kapern: {}, erbeutet {}",
                    look.round.name_of(letter.issuer),
                    area_name(look, letter.area),
                    left_label(letter.until.0 - look.moment()),
                    grouped(letter.taken)
                ),
                "Das ist eine Tat dieses Reichs, nicht der Piraten. Ein Geleitschutz oder ein Umweg hilft.",
            )
        })
        .collect();
    (!lines.is_empty()).then(|| section("GEGEN DICH", lines))
}

fn area_line(look: &Look<'_>, id: u32, area: &PirateArea, room: bool) -> Line {
    let rules = look.rules();
    if let Some(patron) = area.patron.filter(|patron| *patron != look.seat) {
        return line(format!(
            "{}: {} hält die Hand darüber, kein Brief möglich",
            area.name,
            look.round.name_of(patron)
        ));
    }
    let realms = crossing(look, id);
    if realms.is_empty() {
        return line(format!("{}: keine fremde Route fliegt hindurch", area.name));
    }
    let names: Vec<String> = realms.iter().map(|seat| look.round.name_of(*seat)).collect();
    let price = grouped(rules.value(Param::FleetsMarquePrice));
    let buttons = realms
        .iter()
        .map(|seat| {
            let open = room
                && look.navy().letter_against(id, *seat, rules.moment).is_none()
                && fair_target(&look.world.universe, rules, look.seat, *seat);
            button(
                format!(
                    "Kaperbrief gegen {}: {} für {price} Adamant",
                    look.round.name_of(*seat),
                    area.name
                ),
                ISSUE,
                format!("{id}:{}", seat.0),
                open,
            )
        })
        .collect();
    Line {
        buttons,
        ..line(format!("{}: Routen von {}", area.name, names.join(", ")))
    }
}

fn marque_view(look: &Look<'_>) -> Value {
    let rules = look.rules();
    let room = i64::try_from(look.navy().letters_of(look.seat, rules.moment).count()).unwrap_or(i64::MAX)
        < rules.value(Param::FleetsMarqueLettersMax);
    let mut sections = vec![section(
        "KAPERBRIEFE",
        vec![noted(
            format!(
                "Ein Kaperbrief lässt die Piraten eines Gebiets die Routen eines Gegners härter plündern: \
                 sie nehmen zusätzlich {} dessen, was ankäme, und die Beute geht an dich.",
                percent(rules.value(Param::FleetsMarqueRaidPermille))
            ),
            format!(
                "Der Gegner sieht, wer den Brief ausgestellt hat. Er gilt {}. Gegen ein Reich mit weniger als {} \
                 deiner Welten gibt es keinen Brief.",
                largest_unit(rules.value(Param::FleetsMarqueTermMs)),
                percent(rules.value(Param::FleetsMarqueMinSizePermille))
            ),
        )],
    )];
    sections.push(own_section(look));
    sections.extend(hostile_section(look));
    let areas: Vec<Line> = look
        .world
        .trade
        .areas
        .iter()
        .map(|(id, area)| area_line(look, *id, area, room))
        .collect();
    sections.push(section(
        "AUSSTELLEN",
        if areas.is_empty() {
            vec![line("Kein Piratengebiet bekannt.")]
        } else {
            areas
        },
    ));
    json!({ "title": "Kaperbriefe", "sections": sections })
}

/// The window of the letters of marque.
#[must_use]
pub fn view(viewer: Viewer<'_>, window_key: &str, _argument: Option<&str>) -> Option<Value> {
    KEYS.contains(&window_key).then(|| marque_view(&Look::new(viewer)))
}

/// The actions of the letters of marque.
#[must_use]
pub fn action(viewer: Viewer<'_>, action: Action<'_>) -> Option<Result<Command, String>> {
    let player = viewer.seat;
    let unknown = || format!("Unbekannte Angabe: {}", action.argument);
    let command = match action.name {
        ISSUE => action
            .argument
            .split_once(':')
            .and_then(|(area, seat)| Some((area.parse().ok()?, PlayerId(seat.parse().ok()?))))
            .map(|(area, target)| MarqueCommand::Issue { player, area, target })
            .ok_or_else(unknown),
        REVOKE => action
            .argument
            .parse()
            .map(|marque| MarqueCommand::Revoke { player, marque })
            .map_err(|_| unknown()),
        _ => return None,
    };
    Some(command.map(|order| Command::Fleet(FleetCommand::Marque(order))))
}

#[cfg(test)]
mod tests {
    use polis_core::{GameMs, Settings};

    use super::*;
    use crate::game::Round;
    use crate::game::seeds::fleets::{data, marque, stage};

    const LEA: PlayerId = PlayerId(1);
    const KALTMARK: PlayerId = PlayerId(2);

    fn round() -> Round {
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
        marque(&mut round.world, LEA, KALTMARK, &data);
        round
    }

    fn shown(round: &Round, seat: PlayerId) -> String {
        view(Viewer { round, seat }, "kaperbriefe", None).unwrap().to_string()
    }

    fn act(round: &Round, name: &str, argument: &str) -> Option<Result<Command, String>> {
        action(
            Viewer { round, seat: LEA },
            Action {
                window: "kaperbriefe",
                name,
                argument,
            },
        )
    }

    fn free_area(round: &Round) -> u32 {
        *round.world.trade.areas.keys().next().unwrap()
    }

    #[test]
    fn the_window_shows_own_letters_hostile_ones_and_where_to_issue() {
        let round = round();
        let area = free_area(&round);
        let text = shown(&round, LEA);
        for fact in [
            "Ein Kaperbrief lässt die Piraten eines Gebiets die Routen eines Gegners härter plündern: \
             sie nehmen zusätzlich 15 % dessen, was ankäme, und die Beute geht an dich.",
            "Er gilt 14 T. Gegen ein Reich mit weniger als 50 % deiner Welten gibt es keinen Brief.",
            "Kaperbriefe 0 von 2",
            "GEGEN DICH",
            "Haus Kaltmark lässt in Rostgürtel deine Routen kapern: noch 14 T, erbeutet 840",
            "Aschennest: Routen von Haus Kaltmark",
            "Kaperbrief gegen Haus Kaltmark: Aschennest für 3.000 Adamant",
            "Rostgürtel: keine fremde Route fliegt hindurch",
        ] {
            assert!(text.contains(fact), "{fact} in {text}");
        }
        assert!(
            text.contains(&format!("\"argument\":\"{area}:2\",\"enabled\":true")),
            "{text}"
        );
        let other = shown(&round, KALTMARK);
        assert!(!other.contains("GEGEN DICH"), "{other}");
        assert!(other.contains("Kaperbriefe 1 von 2"), "{other}");
        assert!(
            other.contains("Gegen Lea in Rostgürtel: noch 14 T, erbeutet 840"),
            "{other}"
        );
        assert!(other.contains("Zurückziehen"), "{other}");
        assert_eq!(
            view(
                Viewer {
                    round: &round,
                    seat: LEA
                },
                "kaper",
                None
            ),
            None
        );
    }

    #[test]
    fn held_areas_full_letters_and_small_realms_close_the_buttons() {
        let mut round = round();
        let area = free_area(&round);
        let letter = |target| polis_core::fleets::marque::Marque {
            issuer: LEA,
            area,
            target,
            until: GameMs(1_000),
            taken: 0,
        };
        round.world.navy.marques.insert(90, letter(KALTMARK));
        let closed = format!("\"argument\":\"{area}:2\",\"enabled\":false");
        assert!(shown(&round, LEA).contains(&closed), "one letter there already");
        round.world.navy.marques.insert(90, letter(PlayerId(7)));
        assert!(!shown(&round, LEA).contains(&closed));
        round.world.navy.marques.insert(91, letter(PlayerId(8)));
        assert!(shown(&round, LEA).contains(&closed), "no room for a third");
        round.world.navy.marques.clear();
        let free: Vec<polis_core::Place> = round
            .world
            .universe
            .planets
            .iter()
            .filter(|(_, planet)| planet.owner.is_none())
            .map(|(place, _)| *place)
            .take(4)
            .collect();
        for place in free {
            round.world.universe.planets.get_mut(&place).unwrap().owner = Some(LEA);
        }
        let text = shown(&round, LEA);
        assert!(
            text.contains(&format!("\"argument\":\"{area}:2\",\"enabled\":false")),
            "Kaltmark is too small now: {text}"
        );
        round.world.trade.areas.get_mut(&area).unwrap().patron = Some(KALTMARK);
        let text = shown(&round, LEA);
        assert!(
            text.contains("Aschennest: Haus Kaltmark hält die Hand darüber, kein Brief möglich"),
            "{text}"
        );
        round.world.trade.areas.clear();
        assert!(shown(&round, LEA).contains("Kein Piratengebiet bekannt."));
    }

    #[test]
    fn actions_become_commands_of_the_letters() {
        let round = round();
        let order = |order| Some(Ok(Command::Fleet(FleetCommand::Marque(order))));
        assert_eq!(
            act(&round, ISSUE, "4:2"),
            order(MarqueCommand::Issue {
                player: LEA,
                area: 4,
                target: KALTMARK
            })
        );
        assert!(matches!(act(&round, ISSUE, "4"), Some(Err(_))));
        assert!(matches!(act(&round, ISSUE, "x:2"), Some(Err(_))));
        assert!(matches!(act(&round, ISSUE, "4:x"), Some(Err(_))));
        assert_eq!(
            act(&round, REVOKE, "9"),
            order(MarqueCommand::Revoke { player: LEA, marque: 9 })
        );
        assert!(matches!(act(&round, REVOKE, "x"), Some(Err(_))));
        assert_eq!(act(&round, "senden", "9"), None);
    }
}
