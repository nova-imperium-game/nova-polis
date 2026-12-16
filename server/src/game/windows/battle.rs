//! The battle on the map and in its window (okf/features/fleets-battle.md,
//! „Battle window and orders“): the parts of the window `auswahl` for the
//! marks of the fleets (the ring of an fighters world, a battle), the window
//! `schlacht:<id>` with its tabs „Lage“ and „Befehl“, and the order sheet.

use polis_core::chart::{ChartObject, Kind};
use polis_core::fleets::battle::Focus;
use polis_core::fleets::marks::{BATTLE, RING as RING_MARK};
use polis_core::fleets::orders::{Energy, Position, Sheet};
use polis_core::fleets::{Battle, Fleet, FleetCommand, Task};
use polis_core::{Command, Param, Place, PlayerId};
use serde_json::{Value, json};

use super::fleets::{Look, RING, button, hours, line, noted, percent, price_label, section};
use super::universe::{Line, grouped};
use super::{Action, Viewer};
use crate::game::map::SELECTION;
use crate::game::notices::largest_unit;

/// The window keys of the battle: the battle and the actions of the parts
/// of the map's window `auswahl`.
pub const KEYS: &[&str] = &["schlacht:", SELECTION];

/// The key of the window of a battle.
const WINDOW: &str = "schlacht:";
/// The tab of the orders.
const ORDERS_TAB: &str = "befehl";
/// Give orders (`data-a` = `<battle>:<rueck|gedeih>:<position>:<focus>:<energy>`).
pub const ORDER: &str = "befehl";
/// Open a window by key (a handler of the shell).
const OPEN: &str = "open";
/// The code of the doctrine's retreat in the sheet.
const RETREAT: &str = "rueck";
/// The code of „auf Gedeih und Verderb“.
const HOLD: &str = "gedeih";

fn battle_at<'look>(look: &'look Look<'_>, place: Place) -> Option<(u32, &'look Battle)> {
    look.navy()
        .battles
        .iter()
        .find(|(_, fight)| fight.place == place)
        .map(|(id, fight)| (*id, fight))
}

fn fighting<'look>(look: &'look Look<'_>, id: u32) -> impl Iterator<Item = &'look Fleet> {
    look.navy()
        .fleets
        .values()
        .filter(move |fleet| fleet.task == Task::Battle(id))
}

/// Names as a German list: „A“, „A und B“, „A, B und C“.
fn listed(names: &[String]) -> String {
    match names.split_last() {
        None => String::new(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} und {last}", rest.join(", ")),
    }
}

/// „Kaltmark greift an. Gorrim und du verteidigen.“
fn sides_text(look: &Look<'_>, id: u32, fight: &Battle) -> String {
    let mut defenders: Vec<PlayerId> = fight.defender.into_iter().collect();
    for fleet in fighting(look, id) {
        if fleet.owner != fight.attacker && !defenders.contains(&fleet.owner) {
            defenders.push(fleet.owner);
        }
    }
    let attacker = if fight.attacker == look.seat {
        "Du greifst an.".to_owned()
    } else {
        format!("{} greift an.", look.round.name_of(fight.attacker))
    };
    let mut names: Vec<String> = defenders
        .iter()
        .filter(|owner| **owner != look.seat)
        .map(|owner| look.round.name_of(*owner))
        .collect();
    let joined = defenders.contains(&look.seat);
    if joined {
        names.push("du".to_owned());
    }
    let verb = match (joined, names.len()) {
        (_, 0) => return format!("{attacker} Niemand verteidigt."),
        (true, 1) => return format!("{attacker} Du verteidigst."),
        (false, 1) => "verteidigt",
        _ => "verteidigen",
    };
    format!("{attacker} {} {verb}.", listed(&names))
}

/// The ships of a side now and at the start: those left and those lost.
fn strength(look: &Look<'_>, id: u32, fight: &Battle, attacking: bool) -> (i64, i64) {
    let left: i64 = fighting(look, id)
        .filter(|fleet| (fleet.owner == fight.attacker) == attacking)
        .map(Fleet::size)
        .sum();
    let lost = if attacking {
        fight.lost.attacker
    } else {
        fight.lost.defender
    };
    (left, left.saturating_add(lost))
}

fn state_line(look: &Look<'_>, id: u32, fight: &Battle) -> Line {
    let (attack_now, attack_start) = strength(look, id, fight, true);
    let (defence_now, defence_start) = strength(look, id, fight, false);
    noted(
        format!(
            "Stand: Angreifer {} von {} Schiffen, Verteidiger {} von {}",
            grouped(attack_now),
            grouped(attack_start),
            grouped(defence_now),
            grouped(defence_start)
        ),
        format!(
            "Verluste bisher: Angreifer {}, Verteidiger {}",
            grouped(fight.lost.attacker),
            grouped(fight.lost.defender)
        ),
    )
}

fn head_lines(look: &Look<'_>, id: u32, fight: &Battle) -> Vec<Line> {
    vec![
        line(format!(
            "Ort: {} [{}] · Runde {}",
            look.world_name(fight.place),
            fight.place,
            fight.coming()
        )),
        line(sides_text(look, id, fight)),
        state_line(look, id, fight),
        line(format!(
            "Nächste Runde in {}",
            largest_unit(fight.next.0 - look.moment())
        )),
    ]
}

/// The part of the window `auswahl` for a battle or the ring of an fighters world.
#[must_use]
pub fn selection(viewer: Viewer<'_>, object: &ChartObject) -> Option<Value> {
    let Kind::Mark(art) = &object.kind else {
        return None;
    };
    let place: Place = object.path.parse().ok()?;
    let look = Look::new(viewer);
    match art.as_str() {
        BATTLE => {
            let (id, fight) = battle_at(&look, place)?;
            Some(json!({
                "title": format!("Schlacht um {}", look.world_name(place)),
                "lines": head_lines(&look, id, fight).into_iter().map(|line| line.text).collect::<Vec<_>>(),
                "actions": [{ "n": OPEN, "a": format!("{WINDOW}{id}"), "label": "Schlacht ansehen" }],
            }))
        }
        RING_MARK => ring_part(&look, place),
        _ => None,
    }
}

fn ring_part(look: &Look<'_>, place: Place) -> Option<Value> {
    let planet = look.world.universe.planets.get(&place)?;
    if planet.owner != Some(look.seat) {
        return None;
    }
    let rules = look.rules();
    let ring = look.navy().rings.get(&place).cloned().unwrap_or_default();
    let levels = rules.value(Param::FleetsRingLevels);
    let mut lines = vec![
        format!("Stufe {} von {levels}", ring.level),
        format!(
            "Verteidigungswert heute: {} je Runde (Ring und Flotten)",
            grouped(look.navy().defence(place, Some(look.seat), rules))
        ),
        format!(
            "Lichtlanzen: {}, je {} Schaden und {} Struktur",
            ring.lances(rules),
            grouped(rules.value(Param::FleetsRingLanceDamage)),
            grouped(rules.value(Param::FleetsRingLanceStructure))
        ),
    ];
    let mut actions = Vec::new();
    if let Some(ready) = ring.raising {
        lines.push(format!(
            "Die nächste Stufe ist fertig in {}",
            largest_unit(ready.0 - look.moment())
        ));
    } else if ring.level >= levels {
        lines.push("Voll ausgebaut".to_owned());
    } else {
        lines.push(format!(
            "Die nächste Stufe ab {}, Bauzeit {} h, bringt {} Lichtlanzen",
            price_label(look.navy().ring_price(place, rules)),
            hours(rules.value(Param::FleetsRingBuildMs)),
            rules.value(Param::FleetsRingLances)
        ));
        actions.push(json!({ "n": RING, "a": place.to_string(), "label": "Verteidigung ausbauen" }));
    }
    Some(json!({
        "title": format!("Verteidigungsring {}", planet.name),
        "lines": lines,
        "actions": actions,
    }))
}

fn tabs(id: u32, orders: bool) -> Value {
    json!([
        { "key": format!("{WINDOW}{id}"), "label": "Lage", "active": !orders },
        { "key": format!("{WINDOW}{id}:{ORDERS_TAB}"), "label": "Befehl", "active": orders },
    ])
}

fn sides_section(look: &Look<'_>, id: u32, fight: &Battle) -> Vec<Line> {
    fighting(look, id)
        .map(|fleet| {
            let ships = fleet
                .ships
                .iter()
                .map(|(model, many)| format!("{} {}", grouped(*many), look.navy().model_name(*model)))
                .collect::<Vec<_>>()
                .join(", ");
            let side = if fleet.owner == fight.attacker {
                "Angreifer"
            } else {
                "Verteidiger"
            };
            noted(
                format!("{} ({}, {side})", fleet.name, look.round.name_of(fleet.owner)),
                ships,
            )
        })
        .collect()
}

/// What the other side does now: its ships and its priority.
fn enemy_line(look: &Look<'_>, id: u32, fight: &Battle) -> Line {
    let viewer_attacks = fight.attacker == look.seat;
    let enemies: Vec<&Fleet> = fighting(look, id)
        .filter(|fleet| (fleet.owner == fight.attacker) != viewer_attacks)
        .collect();
    let names: Vec<String> =
        enemies
            .iter()
            .map(|fleet| look.round.name_of(fleet.owner))
            .fold(Vec::new(), |mut names, name| {
                if !names.contains(&name) {
                    names.push(name);
                }
                names
            });
    let focus = enemies.first().map_or_else(Focus::default, |fleet| {
        fight.sheet(fleet.owner).map_or(fleet.focus, |sheet| sheet.focus)
    });
    let ships: i64 = enemies.iter().map(|fleet| fleet.size()).sum();
    let ring = if viewer_attacks {
        format!(
            ", dazu {} Lichtlanzen",
            look.navy()
                .rings
                .get(&fight.place)
                .map_or(0, |ring| ring.lances(look.rules()))
        )
    } else {
        String::new()
    };
    noted(
        format!(
            "Was der Gegner tut: die Schiffe von {} kommen zurzeit mit Vorrang „{}“",
            if names.is_empty() {
                "niemandem".to_owned()
            } else {
                listed(&names)
            },
            focus.label()
        ),
        format!("{} Schiffe{ring}", grouped(ships)),
    )
}

fn effect_note(damage: i64, exposure: i64, shield: Option<i64>) -> String {
    let signed = |per_mille: i64| {
        if per_mille >= 0 {
            format!("+{}", percent(per_mille))
        } else {
            percent(per_mille)
        }
    };
    let mut parts = Vec::new();
    if damage != 0 {
        parts.push(format!("{} Schaden", signed(damage)));
    }
    if exposure != 0 {
        parts.push(format!("{} Treffer auf dich", signed(exposure)));
    }
    if let Some(shield) = shield {
        parts.push(format!("Schilde {}", percent(shield)));
    }
    if parts.is_empty() {
        "Kein Vorteil, kein Nachteil".to_owned()
    } else {
        parts.join(", ")
    }
}

fn option(code: &str, label: &str, note: &str, enabled: bool) -> Value {
    json!({ "code": code, "label": label, "note": note, "enabled": enabled })
}

fn sheet_rows(look: &Look<'_>, sheet: Sheet, doctrine: &str) -> Value {
    let rules = look.rules();
    let positions: Vec<Value> = Position::ALL
        .iter()
        .map(|position| {
            option(
                position.code(),
                position.label(),
                &effect_note(position.damage(rules), position.exposure(rules), None),
                true,
            )
        })
        .collect();
    let focuses: Vec<Value> = Focus::ALL
        .iter()
        .map(|focus| option(focus.code(), focus.label(), focus.meaning(), true))
        .collect();
    let energies: Vec<Value> = Energy::ALL
        .iter()
        .map(|energy| {
            let shield = energy.shield(rules);
            let changed = (shield != polis_core::universe::PER_MILLE).then_some(shield);
            option(
                energy.code(),
                energy.label(),
                &effect_note(energy.damage(rules), 0, changed),
                true,
            )
        })
        .collect();
    json!([
        {
            "key": "haltung",
            "heading": "Haltung",
            "chosen": if sheet.hold { HOLD } else { RETREAT },
            "options": [
                option(RETREAT, "Rückzug nach Doktrin", doctrine, true),
                option(HOLD, "Auf Gedeih und Verderb", "Niemand zieht ab", true),
            ],
        },
        { "key": "position", "heading": "Position", "chosen": sheet.position.code(), "options": positions },
        { "key": "ziel", "heading": "Ziel", "chosen": sheet.focus.code(), "options": focuses },
        { "key": "energie", "heading": "Energie", "chosen": sheet.energy.code(), "options": energies },
        {
            "key": "schneidlanze",
            "heading": "Schneidlanze · seltenes Item",
            "chosen": "aus",
            "options": [
                option("aus", "Nicht einsetzen", "Kein Exemplar im Inventar", true),
                option("an", "Laden und schneiden", "Braucht eine Schneidlanze an Bord", false),
            ],
        },
    ])
}

fn orders_sections(look: &Look<'_>, id: u32, fight: &Battle) -> (Vec<super::universe::Section>, Value) {
    let fighters: Vec<&Fleet> = fighting(look, id).filter(|fleet| fleet.owner == look.seat).collect();
    let rules = look.rules();
    let current = fight.orders.get(&look.seat).copied().unwrap_or_else(|| Sheet {
        focus: fighters.first().map_or_else(Focus::default, |fleet| fleet.focus),
        ..Sheet::default()
    });
    let doctrine = fighters
        .first()
        .and_then(|fleet| fleet.doctrine().retreat(rules))
        .map_or_else(
            || "Deine Doktrin kennt keinen Rückzug".to_owned(),
            |limit| format!("Abzug bei Verlusten über {}", percent(limit)),
        );
    let mut lines = vec![
        line(format!(
            "Der Befehl gilt ab Runde {} und bleibt stehen, bis ein neuer Bogen kommt",
            fight.coming()
        )),
        enemy_line(look, id, fight),
    ];
    let consequence = if fight.attacker == look.seat {
        format!(
            "Folge: hält die Verteidigung, kehren die Reste heim; bricht sie, fällt {} der Rohstoffe an dich",
            percent(rules.value(Param::FleetsPlunder))
        )
    } else {
        format!(
            "Folge: bricht die Verteidigung, fällt {} der Rohstoffe von {} an {}",
            percent(rules.value(Param::FleetsPlunder)),
            look.world_name(fight.place),
            look.round.name_of(fight.attacker)
        )
    };
    lines.push(noted(
        consequence,
        format!(
            "Verluste bisher: Angreifer {}, Verteidiger {}",
            grouped(fight.lost.attacker),
            grouped(fight.lost.defender)
        ),
    ));
    let sheet = json!({
        "rows": sheet_rows(look, current, &doctrine),
        "button": button("Befehl geben", ORDER, id.to_string(), !fighters.is_empty()),
    });
    (vec![section("BEFEHL FÜR DIE NÄCHSTE RUNDE", lines)], sheet)
}

fn battle_view(look: &Look<'_>, id: u32, orders: bool) -> Option<Value> {
    let fight = look.navy().battles.get(&id)?;
    let title = format!("Schlacht um {}", look.world_name(fight.place));
    if orders {
        let (sections, sheet) = orders_sections(look, id, fight);
        return Some(json!({ "title": title, "tabs": tabs(id, true), "sections": sections, "sheet": sheet }));
    }
    let sections = vec![
        section("LAGE", head_lines(look, id, fight)),
        section("FLOTTEN", sides_section(look, id, fight)),
    ];
    Some(json!({ "title": title, "tabs": tabs(id, false), "sections": sections }))
}

/// The windows of the battle; the window `auswahl` belongs to the map.
#[must_use]
pub fn view(viewer: Viewer<'_>, window_key: &str, _argument: Option<&str>) -> Option<Value> {
    let rest = window_key.strip_prefix(WINDOW)?;
    let (id, orders) = match rest.split_once(':') {
        Some((id, ORDERS_TAB)) => (id, true),
        Some(_) => return None,
        None => (rest, false),
    };
    battle_view(&Look::new(viewer), id.parse().ok()?, orders)
}

fn parse_sheet(argument: &str) -> Option<(u32, Sheet)> {
    let mut parts = argument.split(':');
    let id = parts.next()?.parse().ok()?;
    let hold = match parts.next()? {
        HOLD => true,
        RETREAT => false,
        _ => return None,
    };
    let position = Position::from_code(parts.next()?)?;
    let focus = Focus::from_code(parts.next()?)?;
    let energy = Energy::from_code(parts.next()?)?;
    parts.next().is_none().then_some((
        id,
        Sheet {
            from: 0,
            position,
            focus,
            energy,
            hold,
        },
    ))
}

/// The commands of the battle window and of the parts in `auswahl`.
#[must_use]
pub fn action(viewer: Viewer<'_>, action: Action<'_>) -> Option<Result<Command, String>> {
    let player = viewer.seat;
    let unknown = || format!("Unbekannte Angabe: {}", action.argument);
    let command = match (action.name, action.window) {
        (RING, SELECTION) => action
            .argument
            .parse::<Place>()
            .map(|world| FleetCommand::RaiseRing { player, world })
            .map_err(|_| unknown()),
        (ORDER, window) if window.starts_with(WINDOW) => parse_sheet(action.argument)
            .map(|(battle, sheet)| FleetCommand::OrderBattle { player, battle, sheet })
            .ok_or_else(unknown),
        _ => return None,
    };
    Some(command.map(Command::Fleet))
}

#[cfg(test)]
mod tests {
    use polis_core::chart::{self, Kind};
    use polis_core::{GameMs, Settings};

    use super::*;
    use crate::game::Round;
    use crate::game::seeds::fleets::{battle, data, stage};

    const LEA: PlayerId = PlayerId(1);
    const KALTMARK: PlayerId = PlayerId(2);
    const GORRIM: PlayerId = PlayerId(3);

    fn round() -> Round {
        let mut round = Round::for_tests();
        round.clock.frozen = Some(GameMs(0));
        for name in ["Lea", "Haus Kaltmark", "Gorrim"] {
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
        battle(&mut round.world, LEA, KALTMARK, GORRIM, &data);
        round
    }

    fn mark(round: &Round, seat: PlayerId, art: &str) -> ChartObject {
        chart::chart(&round.world, &round.settings, GameMs(0), Some(seat))
            .objects
            .into_iter()
            .find(|object| object.kind == Kind::Mark(art.to_owned()))
            .unwrap()
    }

    fn picked(round: &Round, seat: PlayerId, object: &ChartObject) -> String {
        selection(Viewer { round, seat }, object).unwrap().to_string()
    }

    fn shown(round: &Round, seat: PlayerId, key: &str) -> String {
        view(Viewer { round, seat }, key, None).unwrap().to_string()
    }

    fn act(round: &Round, window: &str, name: &str, argument: &str) -> Option<Result<Command, String>> {
        action(Viewer { round, seat: LEA }, Action { window, name, argument })
    }

    #[test]
    fn the_battle_on_the_map_names_place_round_sides_and_state() {
        let round = round();
        let text = picked(&round, LEA, &mark(&round, LEA, BATTLE));
        for fact in [
            "Schlacht um Brennstein",
            "Ort: Brennstein [1:31:5] · Runde 20",
            "Haus Kaltmark greift an. Gorrim und du verteidigen.",
            "Stand: Angreifer 58 von 72 Schiffen, Verteidiger 61 von 70",
            "Schlacht ansehen",
            "schlacht:",
        ] {
            assert!(text.contains(fact), "{fact}: {text}");
        }
        let gorrim = picked(&round, GORRIM, &mark(&round, LEA, BATTLE));
        assert!(gorrim.contains("Lea und du verteidigen"), "{gorrim}");
        let attacker = picked(&round, KALTMARK, &mark(&round, LEA, BATTLE));
        assert!(
            attacker.contains("Du greifst an. Gorrim und Lea verteidigen."),
            "{attacker}"
        );
    }

    #[test]
    fn the_sides_read_as_german_sentences() {
        assert_eq!(listed(&[]), "");
        assert_eq!(listed(&["A".to_owned()]), "A");
        assert_eq!(listed(&["A".to_owned(), "B".to_owned(), "C".to_owned()]), "A, B und C");
        let mut round = round();
        let id = *round.world.navy.battles.keys().next().unwrap();
        round.world.navy.fleets.retain(|_, fleet| fleet.owner != LEA);
        let look = Look::new(Viewer {
            round: &round,
            seat: LEA,
        });
        let fight = &look.navy().battles[&id];
        assert_eq!(
            sides_text(&look, id, fight),
            "Haus Kaltmark greift an. Gorrim verteidigt."
        );
        let mut alone = round.world.navy.battles[&id].clone();
        alone.defender = Some(LEA);
        let mut lonely = round;
        lonely.world.navy.fleets.retain(|_, fleet| fleet.owner == KALTMARK);
        let look = Look::new(Viewer {
            round: &lonely,
            seat: LEA,
        });
        assert_eq!(
            sides_text(&look, id, &alone),
            "Haus Kaltmark greift an. Du verteidigst."
        );
        alone.defender = None;
        assert_eq!(
            sides_text(&look, id, &alone),
            "Haus Kaltmark greift an. Niemand verteidigt."
        );
    }

    #[test]
    fn the_ring_of_an_own_world_shows_its_level_and_what_the_next_costs() {
        let round = round();
        let ring = mark(&round, LEA, RING_MARK);
        let text = picked(&round, LEA, &ring);
        for fact in [
            "Verteidigungsring Nox",
            "Stufe 2 von 10",
            "Verteidigungswert heute: 3.200 je Runde",
            "Lichtlanzen: 8, je 400 Schaden und 3.000 Struktur",
            "Die nächste Stufe ab 16.000 Adamant und 4.800 Psikristall, Bauzeit 2 h, bringt 4 Lichtlanzen",
            "Verteidigung ausbauen",
        ] {
            assert!(text.contains(fact), "{fact}: {text}");
        }
        assert_eq!(
            selection(
                Viewer {
                    round: &round,
                    seat: KALTMARK
                },
                &ring
            ),
            None
        );
        let place: Place = ring.path.parse().unwrap();
        assert_eq!(
            act(&round, SELECTION, RING, &ring.path),
            Some(Ok(Command::Fleet(FleetCommand::RaiseRing {
                player: LEA,
                world: place
            })))
        );
        assert!(matches!(act(&round, SELECTION, RING, "x"), Some(Err(_))));
        let mut full = round;
        full.world.navy.rings.get_mut(&place).unwrap().level = 10;
        assert!(picked(&full, LEA, &ring).contains("Voll ausgebaut"));
        full.world.navy.rings.get_mut(&place).unwrap().raising = Some(GameMs(3_600_000));
        let growing = picked(&full, LEA, &ring);
        assert!(growing.contains("Die nächste Stufe ist fertig in 1 h"), "{growing}");
        assert!(!growing.contains("Verteidigung ausbauen"));
    }

    #[test]
    fn other_objects_have_no_part_of_the_fleets() {
        let round = round();
        let mut planet = mark(&round, LEA, RING_MARK);
        planet.kind = Kind::Planet;
        assert_eq!(
            selection(
                Viewer {
                    round: &round,
                    seat: LEA
                },
                &planet
            ),
            None
        );
        planet.kind = Kind::Mark("piraten".to_owned());
        assert_eq!(
            selection(
                Viewer {
                    round: &round,
                    seat: LEA
                },
                &planet
            ),
            None
        );
        planet.kind = Kind::Mark(BATTLE.to_owned());
        assert_eq!(
            selection(
                Viewer {
                    round: &round,
                    seat: LEA
                },
                &planet
            ),
            None,
            "no battle there"
        );
    }

    #[test]
    fn the_window_shows_the_situation_and_the_order_sheet() {
        let round = round();
        let id = *round.world.navy.battles.keys().next().unwrap();
        let situation = shown(&round, LEA, &format!("schlacht:{id}"));
        for fact in [
            "LAGE",
            "FLOTTEN",
            "Staffel Aurelia (Lea, Verteidiger)",
            "Nächste Runde in 40 Min",
            "\"Befehl\"",
        ] {
            assert!(situation.contains(fact), "{fact}: {situation}");
        }
        let orders = shown(&round, LEA, &format!("schlacht:{id}:befehl"));
        for fact in [
            "Der Befehl gilt ab Runde 20",
            "kommen zurzeit mit Vorrang „Großkampfschiffe zuerst“",
            "58 Schiffe",
            "fällt 30 % der Rohstoffe von Brennstein an Haus Kaltmark",
            "Verluste bisher: Angreifer 14, Verteidiger 9",
            "Auf die Waffen",
            "+30 % Schaden, Schilde 50 %",
            "+20 % Schaden, +30 % Treffer auf dich",
            "−20 % Schaden, −40 % Treffer auf dich",
            "Kein Vorteil, kein Nachteil",
            "Schneidlanze",
            "Befehl geben",
            "Rückzug nach Doktrin",
        ] {
            assert!(orders.contains(fact), "{fact}: {orders}");
        }
        let attacker = shown(&round, KALTMARK, &format!("schlacht:{id}:befehl"));
        assert!(attacker.contains("dazu 8 Lichtlanzen"), "{attacker}");
        assert!(attacker.contains("fällt 30 % der Rohstoffe an dich"), "{attacker}");
        assert!(
            view(
                Viewer {
                    round: &round,
                    seat: LEA
                },
                "schlacht:99",
                None
            )
            .is_none()
        );
        assert!(
            view(
                Viewer {
                    round: &round,
                    seat: LEA
                },
                &format!("schlacht:{id}:x"),
                None
            )
            .is_none()
        );
        assert!(
            view(
                Viewer {
                    round: &round,
                    seat: LEA
                },
                "auswahl",
                None
            )
            .is_none()
        );
    }

    #[test]
    fn a_player_without_ships_there_sees_but_cannot_order() {
        let round = round();
        let id = *round.world.navy.battles.keys().next().unwrap();
        let guest = shown(&round, PlayerId(9), &format!("schlacht:{id}:befehl"));
        assert!(guest.contains("\"enabled\":false"), "{guest}");
        assert!(guest.contains("Deine Doktrin kennt keinen Rückzug"));
    }

    #[test]
    fn the_sheet_becomes_one_command() {
        let round = round();
        let window = "schlacht:4:befehl";
        assert_eq!(
            act(&round, window, ORDER, "4:gedeih:vor:gross:waffen"),
            Some(Ok(Command::Fleet(FleetCommand::OrderBattle {
                player: LEA,
                battle: 4,
                sheet: Sheet {
                    from: 0,
                    position: Position::Forward,
                    focus: Focus::Large,
                    energy: Energy::Weapons,
                    hold: true,
                },
            })))
        );
        let sheet = parse_sheet("4:rueck:linie:jaeger:aus").unwrap().1;
        assert!(!sheet.hold);
        for wrong in [
            "4:x:vor:gross:waffen",
            "4:rueck:x:gross:waffen",
            "4:rueck:vor:x:waffen",
            "4:rueck:vor:gross:x",
            "4:rueck:vor:gross:waffen:mehr",
            "x",
            "4:rueck",
        ] {
            assert!(matches!(act(&round, window, ORDER, wrong), Some(Err(_))), "{wrong}");
        }
        assert_eq!(act(&round, "flotten", ORDER, "4:rueck:linie:jaeger:aus"), None);
        assert_eq!(act(&round, SELECTION, "anderes", "x"), None);
    }
}
