//! The battle on the map and in its window (okf/features/fleets-battle.md,
//! „Battle window and orders“): the parts of the window `auswahl` for the
//! marks of the fleets (the ring of an fighters world, a battle), the window
//! `schlacht:<id>` with its tabs „Lage“ and „Befehl“, and the order sheet.

use polis_core::chart::{ChartObject, Kind};
use polis_core::fleets::battle::Focus;
use polis_core::fleets::design::{Part, Parts};
use polis_core::fleets::ledger::{Ledger, Line as Booked, Round as Played, Side, Summary};
use polis_core::fleets::marks::{BATTLE, RING as RING_MARK};
use polis_core::fleets::orders::{Energy, Position, Sheet};
use polis_core::fleets::{Battle, Fleet, FleetCommand, Model, Outcome, Report, Task};
use polis_core::{Command, Param, Place, PlayerId};
use serde_json::{Value, json};

use super::fleets::{Look, RING, button, hours, line, noted, percent, plural, price_label, section};
use super::universe::{Line, grouped};
use super::{Action, Viewer};
use crate::game::map::SELECTION;
use crate::game::notices::largest_unit;

/// The window keys of the battle: the battle and the actions of the parts
/// of the map's window `auswahl`.
pub const KEYS: &[&str] = &["schlacht:", "schlachtbericht:", SELECTION];

/// The key of the window of a battle.
const WINDOW: &str = "schlacht:";
/// The window of the report of a finished battle.
const REPORT: &str = "schlachtbericht:";
/// The tab of the step-by-step history of a report.
const HISTORY: &str = "verlauf";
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

/// The parts of a model that act in battle: weapons, shields, armour.
fn acting(parts: &Parts) -> String {
    Part::ALL
        .iter()
        .filter(|part| !matches!(part, Part::Drive | Part::Wing))
        .filter_map(|part| {
            let many = parts.get(part).copied().filter(|many| *many > 0)?;
            let name = if many == 1 { part.label() } else { plural(*part) };
            Some(format!("{many} {name}"))
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The parts of a model as the viewer knows them: a standard hull is known
/// to all, a design of one's own only to its owner.
fn parts_of(look: &Look<'_>, model: Model) -> Option<Parts> {
    match model {
        Model::Standard(hull) => Some(hull.standard(look.rules())),
        Model::Custom(design) => look
            .navy()
            .designs
            .get(&design)
            .filter(|found| found.owner == look.seat)
            .map(|found| found.parts.clone()),
    }
}

/// What a line of the ledger did: „X Schaden, Y von Schilden gefangen, Z verloren“.
fn deeds(booked: &Booked) -> String {
    format!(
        "{} Schaden, {} von Schilden gefangen, {} verloren",
        grouped(booked.dealt),
        grouped(booked.absorbed),
        grouped(booked.lost)
    )
}

/// Every design of every fleet in the battle with the parts that act (the
/// blueprint of a foreign design stays hidden) and what it did in the last
/// round.
fn designs_section(look: &Look<'_>, id: u32, fight: &Battle) -> Vec<Line> {
    let last = fight.ledger().rounds.last();
    look.navy()
        .fleets
        .iter()
        .filter(|(_, fleet)| fleet.task == Task::Battle(id))
        .flat_map(|(fleet_id, fleet)| fleet.ships.keys().map(move |model| (*fleet_id, fleet, *model)))
        .map(|(fleet_id, fleet, model)| {
            let known = parts_of(look, model).map_or_else(|| "Bauplan unbekannt".to_owned(), |parts| acting(&parts));
            let text = format!("{}: {known}", look.navy().model_name(model));
            let done = last.and_then(|round| {
                round
                    .lines
                    .iter()
                    .find(|booked| booked.fleet == fleet_id && booked.model == Some(model))
            });
            let note = done.map_or_else(
                || fleet.name.clone(),
                |booked| format!("{} · Letzte Runde: {}", fleet.name, deeds(booked)),
            );
            noted(text, note)
        })
        .collect()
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
        section("ENTWÜRFE", designs_section(look, id, fight)),
    ];
    Some(json!({ "title": title, "tabs": tabs(id, false), "sections": sections }))
}

/// The windows of the battle; the window `auswahl` belongs to the map.
#[must_use]
pub fn view(viewer: Viewer<'_>, window_key: &str, _argument: Option<&str>) -> Option<Value> {
    if let Some(rest) = window_key.strip_prefix(REPORT) {
        return report_view(&Look::new(viewer), rest);
    }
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

/// The key of the window of a report among the reports `held` of a player:
/// `<g:s:p>:<ended>`, with `-<attacker>` after the moment when two battles
/// at the same world ended at the same moment.
#[must_use]
pub fn report_key(held: &[Report], report: &Report) -> String {
    let twins = held
        .iter()
        .filter(|found| found.place == report.place && found.ended == report.ended)
        .count();
    if twins > 1 {
        format!("{REPORT}{}:{}-{}", report.place, report.ended.0, report.attacker.0)
    } else {
        format!("{REPORT}{}:{}", report.place, report.ended.0)
    }
}

fn outcome_text(look: &Look<'_>, report: &Report) -> String {
    let attacker = look.round.name_of(report.attacker);
    let defender = look.owner_name(report.defender);
    match report.outcome {
        Outcome::AttackerWon => format!("{attacker} hat die Verteidigung von {defender} gebrochen"),
        Outcome::DefenderHeld => format!("{defender} hat gehalten, {attacker} zog ab oder fiel"),
        Outcome::Undecided => format!("Unentschieden zwischen {attacker} und {defender}"),
    }
}

fn report_tabs(base: &str, history: bool) -> Value {
    json!([
        { "key": base, "label": "Ergebnis", "active": !history },
        { "key": format!("{base}:{HISTORY}"), "label": "Verlauf", "active": history },
    ])
}

fn result_sections(look: &Look<'_>, report: &Report) -> Vec<super::universe::Section> {
    let mut lines = vec![
        line(outcome_text(look, report)),
        line(if report.rounds == 1 {
            "1 Runde".to_owned()
        } else {
            format!("{} Runden", report.rounds)
        }),
        line(format!(
            "Verluste: Angreifer {}, Verteidiger {}",
            grouped(report.lost.attacker),
            grouped(report.lost.defender)
        )),
    ];
    if report.lances_lost > 0 {
        lines.push(line(format!("Lichtlanzen verloren: {}", grouped(report.lances_lost))));
    }
    for (good, amount) in &report.loot {
        lines.push(line(format!("Beute: {} {}", grouped(*amount), good.label())));
    }
    vec![section("ERGEBNIS", lines)]
}

/// One step of the history: the rounds folded into one line, or one round.
enum Step<'ledger> {
    Folded(&'ledger Summary),
    Played(&'ledger Played),
}

impl Step<'_> {
    /// The first round it covers: how a step is addressed.
    fn first(&self) -> i64 {
        match self {
            Step::Folded(summary) => summary.first,
            Step::Played(round) => round.number,
        }
    }

    fn covers(&self, number: i64) -> bool {
        match self {
            Step::Folded(summary) => (summary.first..=summary.last).contains(&number),
            Step::Played(round) => round.number == number,
        }
    }

    fn lines(&self) -> &[Booked] {
        match self {
            Step::Folded(summary) => &summary.lines,
            Step::Played(round) => &round.lines,
        }
    }
}

fn steps(ledger: &Ledger) -> Vec<Step<'_>> {
    ledger
        .earlier
        .iter()
        .map(Step::Folded)
        .chain(ledger.rounds.iter().map(Step::Played))
        .collect()
}

/// The lines of a step by fleet: a section per side and fleet, a line per
/// design with what it did.
fn fleet_sections(look: &Look<'_>, lines: &[Booked]) -> Vec<super::universe::Section> {
    let mut groups: Vec<((Side, u32), Vec<Line>)> = Vec::new();
    for booked in lines {
        let name = match booked.model {
            Some(model) => format!("{} {}", grouped(booked.ships), look.navy().model_name(model)),
            None => format!("{} Lichtlanzen", grouped(booked.ships)),
        };
        let entry = noted(name, deeds(booked));
        let owner = (booked.side, booked.fleet);
        match groups.iter_mut().find(|(held, _)| *held == owner) {
            Some((_, found)) => found.push(entry),
            None => groups.push((owner, vec![entry])),
        }
    }
    groups
        .into_iter()
        .map(|((side, fleet), found)| {
            let side = match side {
                Side::Attacker => "ANGREIFER",
                Side::Defender => "VERTEIDIGER",
            };
            let name = if fleet == 0 {
                "Verteidigungsring".to_owned()
            } else {
                look.navy()
                    .fleets
                    .get(&fleet)
                    .map_or_else(|| format!("Flotte {fleet}"), |held| held.name.clone())
            };
            section(&format!("{side} · {name}"), found)
        })
        .collect()
}

/// Ships of both sides after a stretch of rounds: those that were there
/// less those lost (the ring is no ship).
fn standing(lines: &[Booked]) -> (i64, i64) {
    lines
        .iter()
        .filter(|booked| booked.model.is_some())
        .fold((0, 0), |(attack, defence), booked| {
            let left = booked.ships - booked.lost;
            match booked.side {
                Side::Attacker => (attack + left, defence),
                Side::Defender => (attack, defence + left),
            }
        })
}

fn step_view(look: &Look<'_>, base: &str, report: &Report, steps: &[Step<'_>], here: usize) -> Value {
    let step = &steps[here];
    let button_to = |index: Option<usize>, label: &str| {
        let target = index.and_then(|index| steps.get(index));
        button(
            label,
            OPEN,
            format!("{base}:{HISTORY}:{}", target.map_or(step.first(), Step::first)),
            target.is_some(),
        )
    };
    let header = |text: String| Line {
        buttons: vec![
            button_to(here.checked_sub(1), "Zurück"),
            button_to(here.checked_add(1), "Weiter"),
        ],
        ..line(text)
    };
    let mut sections = Vec::new();
    match step {
        Step::Folded(summary) => {
            let lost = |side| {
                summary
                    .lines
                    .iter()
                    .filter(|booked| booked.side == side && (side == Side::Attacker || booked.model.is_some()))
                    .map(|booked| booked.lost)
                    .sum::<i64>()
            };
            sections.push(section(
                "VERLAUF",
                vec![
                    Line {
                        note: Some(format!("von {} Runden", report.rounds)),
                        ..header(format!("Runden {} bis {} zusammengefasst", summary.first, summary.last))
                    },
                    line(format!(
                        "Verluste in diesen Runden: Angreifer {}, Verteidiger {}",
                        grouped(lost(Side::Attacker)),
                        grouped(lost(Side::Defender))
                    )),
                ],
            ));
        }
        Step::Played(round) => {
            let (attack, defence) = standing(&round.lines);
            sections.push(section(
                "VERLAUF",
                vec![
                    header(format!("Runde {} von {}", round.number, report.rounds)),
                    line(format!(
                        "Stand nach Runde {}: Angreifer {} Schiffe, Verteidiger {} Schiffe",
                        round.number,
                        grouped(attack),
                        grouped(defence)
                    )),
                ],
            ));
            let mut orders: Vec<Line> = round
                .orders
                .iter()
                .map(|(player, sheet)| {
                    line(format!(
                        "Befehl von {}: {}, {}",
                        look.round.name_of(*player),
                        sheet.focus.label(),
                        if sheet.hold {
                            "auf Gedeih und Verderb"
                        } else {
                            "Rückzug nach Doktrin"
                        }
                    ))
                })
                .collect();
            for fleet in &round.retreats {
                let name = look
                    .navy()
                    .fleets
                    .get(fleet)
                    .map_or_else(|| format!("Flotte {fleet}"), |held| held.name.clone());
                orders.push(line(format!("{name} zieht ab")));
            }
            if !orders.is_empty() {
                sections.push(section("BEFEHLE UND RÜCKZUG", orders));
            }
        }
    }
    sections.extend(fleet_sections(look, step.lines()));
    json!({
        "title": format!("Schlacht um {}", look.world_name(report.place)),
        "tabs": report_tabs(base, true),
        "sections": sections,
    })
}

/// The window of a report (`<g:s:p>:<ended>[:verlauf[:<round>]]`): only for
/// the players who got it.
fn report_view(look: &Look<'_>, rest: &str) -> Option<Value> {
    let parts: Vec<&str> = rest.split(':').collect();
    let (place, moment, tail) = match parts.as_slice() {
        [galaxy, system, planet, moment, tail @ ..] => (
            format!("{galaxy}:{system}:{planet}").parse::<Place>().ok()?,
            *moment,
            tail,
        ),
        _ => return None,
    };
    let (ended, attacker) = match moment.split_once('-') {
        Some((ended, attacker)) => (ended.parse::<i64>().ok()?, Some(attacker.parse::<u32>().ok()?)),
        None => (moment.parse::<i64>().ok()?, None),
    };
    let held = look.navy().reports.get(&look.seat)?;
    let report = held.iter().find(|found| {
        found.place == place && found.ended.0 == ended && attacker.is_none_or(|attacker| found.attacker.0 == attacker)
    })?;
    let base = report_key(held, report);
    let title = format!("Schlacht um {}", look.world_name(place));
    match tail {
        [] => Some(
            json!({ "title": title, "tabs": report_tabs(&base, false), "sections": result_sections(look, report) }),
        ),
        [HISTORY, rest @ ..] => {
            let ledger = report.ledger();
            let steps_all = steps(ledger);
            let here = match rest {
                [] => 0,
                [number] => {
                    let number = number.parse::<i64>().ok()?;
                    steps_all.iter().position(|step| step.covers(number))?
                }
                _ => return None,
            };
            if steps_all.is_empty() {
                return Some(json!({
                    "title": title,
                    "tabs": report_tabs(&base, true),
                    "sections": [section("VERLAUF", vec![line("Von dieser Schlacht gibt es kein Schlachtbuch")])],
                }));
            }
            Some(step_view(look, &base, report, &steps_all, here))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use polis_core::chart::{self, Kind};
    use polis_core::{GameMs, Settings};

    use polis_core::fleets::ledger::Side;

    use super::*;
    use crate::game::Round;
    use crate::game::seeds::fleets::{battle, data, stage};
    use crate::game::windows::universe::grouped;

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

    // ------------------------------------------------ ledger and replay
    // Gap/A4 (#433): the report of a battle is made from its ledger and
    // replayed round by round in its window; E/v3-principles/4 (#388): the
    // battle window shows each design with the parts that act and what it
    // did in the last round. Written red before the ledger is built.

    /// The window `key` through the registry of every window.
    fn opened(round: &Round, seat: PlayerId, key: &str) -> Option<Value> {
        crate::game::windows::view(Viewer { round, seat }, key, None)
    }

    /// Every button of a window: label, `data-n`, `data-a`, enabled.
    fn buttons_of(view: &Value) -> Vec<(String, String, String, bool)> {
        let text = |found: &Value, field: &str| found[field].as_str().unwrap_or_default().to_owned();
        view["sections"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|part| part["lines"].as_array().into_iter().flatten())
            .flat_map(|entry| entry["buttons"].as_array().into_iter().flatten())
            .map(|found| {
                (
                    text(found, "label"),
                    text(found, "name"),
                    text(found, "argument"),
                    found["enabled"].as_bool().unwrap_or_default(),
                )
            })
            .collect()
    }

    fn button_named(view: &Value, label: &str) -> (String, String, bool) {
        buttons_of(view).into_iter().find(|found| found.0 == label).map_or_else(
            || panic!("no button {label}: {view}"),
            |(_, name, argument, enabled)| (name, argument, enabled),
        )
    }

    /// The seeded battle at Brennstein started afresh, Kaltmark fighting to
    /// the bitter end, fought to its end after `rounds` rounds; Lea's report.
    fn fought(round: &mut Round, rounds: i64, kept: i64) -> polis_core::fleets::Report {
        round
            .settings
            .change(Param::FleetsBattleRounds, rounds, GameMs(0), true)
            .unwrap();
        round
            .settings
            .change(Param::FleetsLedgerRoundsKept, kept, GameMs(0), true)
            .unwrap();
        let id = *round.world.navy.battles.keys().next().unwrap();
        let sizes: std::collections::BTreeMap<u32, i64> = round
            .world
            .navy
            .fleets
            .iter()
            .filter(|(_, fleet)| fleet.task == Task::Battle(id))
            .map(|(fleet, found)| (*fleet, found.size()))
            .collect();
        let fight = round.world.navy.battles.get_mut(&id).unwrap();
        fight.round = 0;
        fight.lost = polis_core::fleets::Losses::default();
        fight.start = sizes;
        fight.orders.insert(
            KALTMARK,
            Sheet {
                from: 1,
                hold: true,
                ..Sheet::default()
            },
        );
        let end = GameMs(fight.next.0 + rounds * round.value(Param::FleetsBattleRoundMs));
        let settings = round.settings.clone();
        round.world.advance(&settings, end);
        round.clock.frozen = Some(end);
        assert!(round.world.navy.battles.is_empty(), "the battle is over");
        let report = round.world.navy.reports[&LEA].last().unwrap().clone();
        assert_eq!(report.rounds, rounds, "{report:?}");
        report
    }

    fn report_key(report: &polis_core::fleets::Report) -> String {
        format!("schlachtbericht:{}:{}", report.place, report.ended.0)
    }

    /// What one line of the ledger did, as the windows write it.
    fn deeds(line: &polis_core::fleets::ledger::Line) -> String {
        format!(
            "{} Schaden, {} von Schilden gefangen, {} verloren",
            grouped(line.dealt),
            grouped(line.absorbed),
            grouped(line.lost)
        )
    }

    #[test]
    fn the_seeded_battle_carries_a_ledger_that_adds_up() {
        let round = round();
        let fight = round.world.navy.battles.values().next().unwrap();
        let ledger = fight.ledger();
        assert_eq!(
            ledger.rounds.last().map(|last| last.number),
            Some(19),
            "the seed books the last round fought"
        );
        let (mut attacker, mut defender) = (0, 0);
        for line in ledger
            .earlier
            .iter()
            .flat_map(|summary| &summary.lines)
            .chain(ledger.rounds.iter().flat_map(|booked| &booked.lines))
        {
            match (line.side, line.model) {
                (Side::Attacker, _) => attacker += line.lost,
                (Side::Defender, Some(_)) => defender += line.lost,
                (Side::Defender, None) => {}
            }
        }
        assert_eq!((attacker, defender), (fight.lost.attacker, fight.lost.defender));
    }

    #[test]
    fn the_band_opens_the_report_window() {
        let mut round = round();
        let report = fought(&mut round, 3, 12);
        let key = report_key(&report);
        let notice = crate::game::windows::fleets::notices(&round, LEA)
            .into_iter()
            .find(|notice| notice.title.starts_with("Schlacht bei Brennstein"))
            .expect("the report in the band");
        assert_eq!(notice.window.as_deref(), Some(key.as_str()));
        let view = opened(&round, LEA, &key).expect("the window of the report");
        let text = view.to_string();
        for fact in [
            "Schlacht um Brennstein".to_owned(),
            "\"Ergebnis\"".to_owned(),
            "\"Verlauf\"".to_owned(),
            format!("\"{key}:verlauf\""),
            format!(
                "Verluste: Angreifer {}, Verteidiger {}",
                grouped(report.lost.attacker),
                grouped(report.lost.defender)
            ),
            "3 Runden".to_owned(),
        ] {
            assert!(text.contains(&fact), "{fact}: {text}");
        }
        assert!(opened(&round, KALTMARK, &key).is_some(), "the attacker reads it too");
        assert!(opened(&round, PlayerId(9), &key).is_none(), "nobody else");
        assert!(
            opened(&round, LEA, "schlachtbericht:1:31:5:1").is_none(),
            "no such report"
        );
        assert!(KEYS.contains(&"schlachtbericht:"));
    }

    #[test]
    fn two_battles_ended_at_one_world_at_one_moment_open_their_own_reports() {
        let mut round = round();
        let report = fought(&mut round, 3, 12);
        let twin = polis_core::fleets::Report {
            attacker: PlayerId(7),
            rounds: 99,
            ..report.clone()
        };
        round.world.navy.reports.get_mut(&LEA).unwrap().push(twin);
        let windows: Vec<String> = crate::game::windows::fleets::notices(&round, LEA)
            .into_iter()
            .filter(|notice| notice.title.starts_with("Schlacht bei Brennstein"))
            .filter_map(|notice| notice.window)
            .collect();
        assert_eq!(windows.len(), 2, "{windows:?}");
        assert_ne!(windows[0], windows[1], "each report its own window");
        let texts: Vec<String> = windows
            .iter()
            .map(|key| opened(&round, LEA, key).expect("the report").to_string())
            .collect();
        assert!(texts.iter().any(|text| text.contains("\"3 Runden\"")), "{texts:?}");
        assert!(texts.iter().any(|text| text.contains("\"99 Runden\"")), "{texts:?}");
        let base = report_key(&report);
        for malformed in [
            format!("{base}-"),
            format!("{base}-x"),
            format!("{base}-99999999999999999999"),
            format!("{base}0000000000000000000000"),
            "schlachtbericht:1:31:5:-1".to_owned(),
            "schlachtbericht:1:31:5".to_owned(),
            "schlachtbericht:99999999999:31:5:1".to_owned(),
            format!("{base}:verlauf:99999999999999999999999"),
            format!("{base}:verlauf:1:2"),
            format!("{base}:anders"),
        ] {
            assert!(opened(&round, LEA, &malformed).is_none(), "{malformed}");
        }
    }

    #[test]
    fn the_history_steps_through_the_ledger_round_by_round() {
        let mut round = round();
        let report = fought(&mut round, 3, 12);
        let key = report_key(&report);
        let first = opened(&round, LEA, &format!("{key}:verlauf")).expect("the tab „Verlauf“");
        assert!(first.to_string().contains("Runde 1 von 3"), "{first}");
        assert!(!button_named(&first, "Zurück").2, "nothing before round 1");
        assert_eq!(
            button_named(&first, "Weiter"),
            ("open".to_owned(), format!("{key}:verlauf:2"), true)
        );
        let last = opened(&round, LEA, &format!("{key}:verlauf:3")).expect("round 3");
        assert!(last.to_string().contains("Runde 3 von 3"), "{last}");
        assert!(!button_named(&last, "Weiter").2, "nothing after the last round");
        assert_eq!(
            button_named(&last, "Zurück"),
            ("open".to_owned(), format!("{key}:verlauf:2"), true)
        );
        assert!(opened(&round, LEA, &format!("{key}:verlauf:4")).is_none());
        assert!(opened(&round, LEA, &format!("{key}:verlauf:x")).is_none());
        let rounds = &report.ledger().rounds;
        assert_eq!(rounds.len(), 3, "every round is in the ledger");
        for booked in rounds {
            let step = opened(&round, LEA, &format!("{key}:verlauf:{}", booked.number))
                .unwrap()
                .to_string();
            let mut left = (0, 0);
            for line in booked.lines.iter().filter(|line| line.model.is_some()) {
                let name = round.world.navy.model_name(line.model.unwrap());
                let shown = format!("{} {name}", grouped(line.ships));
                assert!(step.contains(&shown), "{shown}: {step}");
                assert!(step.contains(&deeds(line)), "{}: {step}", deeds(line));
                match line.side {
                    Side::Attacker => left.0 += line.ships - line.lost,
                    Side::Defender => left.1 += line.ships - line.lost,
                }
            }
            let state = format!(
                "Stand nach Runde {}: Angreifer {} Schiffe, Verteidiger {} Schiffe",
                booked.number,
                grouped(left.0),
                grouped(left.1)
            );
            assert!(step.contains(&state), "{state}: {step}");
        }
    }

    #[test]
    fn folded_rounds_are_one_step_of_the_history() {
        let mut round = round();
        let report = fought(&mut round, 3, 1);
        let key = report_key(&report);
        let first = opened(&round, LEA, &format!("{key}:verlauf")).expect("the tab „Verlauf“");
        assert!(first.to_string().contains("Runden 1 bis 2 zusammengefasst"), "{first}");
        assert_eq!(button_named(&first, "Weiter").1, format!("{key}:verlauf:3"));
        let last = opened(&round, LEA, &format!("{key}:verlauf:3")).unwrap();
        assert_eq!(button_named(&last, "Zurück").1, format!("{key}:verlauf:1"));
        let inside = opened(&round, LEA, &format!("{key}:verlauf:2")).unwrap();
        assert!(inside.to_string().contains("Runden 1 bis 2 zusammengefasst"));
    }

    #[test]
    fn the_battle_window_shows_each_design_its_parts_and_its_last_round() {
        let mut round = round();
        round
            .settings
            .change(Param::FleetsBattleRounds, 100, GameMs(0), true)
            .unwrap();
        let spiny = round.world.navy.add_design(polis_core::fleets::design::Design {
            owner: LEA,
            name: "Stachelschwein".to_owned(),
            hull: polis_core::fleets::design::Hull::Interceptor,
            parts: std::collections::BTreeMap::from([
                (polis_core::fleets::design::Part::Blaster, 20),
                (polis_core::fleets::design::Part::Drive, 1),
            ]),
            ordered: Some(GameMs(0)),
            ready: Some(GameMs(0)),
        });
        let (staffel, fleet) = round
            .world
            .navy
            .fleets
            .iter_mut()
            .find(|(_, fleet)| fleet.name == "Staffel Aurelia")
            .unwrap();
        let staffel = *staffel;
        fleet.ships.insert(polis_core::fleets::Model::Custom(spiny), 3);
        let id = *round.world.navy.battles.keys().next().unwrap();
        let fight = round.world.navy.battles.get_mut(&id).unwrap();
        fight.orders.insert(
            KALTMARK,
            Sheet {
                from: 1,
                hold: true,
                ..Sheet::default()
            },
        );
        let next = fight.next;
        let settings = round.settings.clone();
        round.world.advance(&settings, next);
        round.clock.frozen = Some(next);
        let text = shown(&round, LEA, &format!("schlacht:{id}"));
        for fact in [
            "ENTWÜRFE",
            "Kathedralschiff: 2 Lichtlanzen, 1 Raketenwerfer, 1 Flak, 2 Schildgeneratoren",
            "Fregatte: 2 Blaster, 1 Lichtlanze, 1 Schildgenerator",
            "Abfangjäger: 2 Blaster",
            "Stachelschwein: 20 Blaster",
        ] {
            assert!(text.contains(fact), "{fact}: {text}");
        }
        assert!(!text.contains("Triebwerk"), "only the parts that act in battle: {text}");
        let foreign = shown(&round, KALTMARK, &format!("schlacht:{id}"));
        assert!(
            foreign.contains("Stachelschwein: Bauplan unbekannt") && !foreign.contains("20 Blaster"),
            "the blueprint of a foreign design stays hidden: {foreign}"
        );
        let fight = &round.world.navy.battles[&id];
        let last = fight.ledger().rounds.last().expect("the round just fought");
        assert_eq!(last.number, fight.round);
        let ours: Vec<_> = last.lines.iter().filter(|line| line.fleet == staffel).collect();
        assert_eq!(ours.len(), 4, "one line per design of the Staffel: {ours:?}");
        for line in ours {
            let fact = format!("Letzte Runde: {}", deeds(line));
            assert!(text.contains(&fact), "{fact}: {text}");
        }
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
