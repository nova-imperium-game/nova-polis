//! The windows of the fleets (okf/features/fleets-battle.md): the shipyard
//! of a world (`world:<handle>:werft`), the construction kit (`werft`,
//! `werft:<design>`), the fleets with stance, priority and commander
//! (`flotten`), the known targets (`ziele`), the attack on a world
//! (`angriff:<g:s:p>`) and the defence of an own world under threat
//! (`abwehr:<handle>`). The texts are German and carry what the player needs
//! for the decision; the frontend draws them with the sections of the worlds.

use laravel::time::SignedDuration;
use polis_core::fleets::battle::Focus;
use polis_core::fleets::design::{self, Hull, Part, Rules};
use polis_core::fleets::{Fleet, FleetCommand, Mission, Model, Navy, Outcome, Sighting, Stance, Task};
use polis_core::universe::{Good, PER_MILLE, Price};
use polis_core::{Command, Param, Place, PlayerId, World};
use serde_json::{Value, json};

use super::universe::{Button, Line, Section, grouped};
use super::{Action, Viewer};
use crate::game::Round;
use crate::game::notices::{Notice, Sheet, ago_label, largest_unit, left_label};

/// The window keys of the fleets.
pub const KEYS: &[&str] = &["werft", "werft:", "flotten", "ziele", "angriff:", "abwehr:", "world:"];

/// The shipyard tab of a world.
const YARD: &str = "werft";
/// Order ships (`data-a` = `<model>:<count>`).
pub const ORDER: &str = "schiffe";
/// Raise the defence ring of the window's world.
pub const RING: &str = "ring";
/// Start a design (`data-a` = hull code).
pub const DRAFT: &str = "entwurf-neu";
/// Change a part of a draft (`data-a` = `<design>:<part>:plus|minus`).
pub const REFIT: &str = "teil";
/// Develop a draft (`data-a` = design).
pub const DEVELOP: &str = "entwickeln";
/// Set a stance (`data-a` = `<fleet>:<stance>`).
pub const STANCE: &str = "haltung";
/// Set a priority (`data-a` = `<fleet>:<priority>`).
pub const FOCUS: &str = "vorrang";
/// Send a fleet to the window's target (`data-a` = fleet).
pub const SEND: &str = "senden";
/// Turn a flight back (`data-a` = fleet).
pub const RECALL: &str = "zurueck";
/// More of a part.
const PLUS: &str = "plus";
/// Less of a part.
const MINUS: &str = "minus";

/// What the windows read: the world now, its numbers and the viewer.
pub(super) struct Look<'view> {
    pub(super) world: std::sync::Arc<World>,
    pub(super) round: &'view Round,
    pub(super) seat: PlayerId,
}

impl Look<'_> {
    pub(super) fn new(viewer: Viewer<'_>) -> Look<'_> {
        Look {
            world: viewer.round.world_now(),
            round: viewer.round,
            seat: viewer.seat,
        }
    }

    /// Whether the realm may build, draft and launch ships: space flight
    /// begins with Kommunikation 1 (the same gate as the core's fleet orders).
    pub(super) fn flies(&self) -> bool {
        polis_core::research::knows(&self.world, self.seat, polis_core::research::Tech::Communication1)
    }

    pub(super) fn rules(&self) -> Rules<'_> {
        Rules {
            settings: &self.round.settings,
            moment: self.round.game_time(),
        }
    }

    pub(super) fn navy(&self) -> &Navy {
        &self.world.navy
    }

    pub(super) fn moment(&self) -> i64 {
        self.round.game_time().0
    }

    pub(super) fn world_name(&self, place: Place) -> String {
        self.world
            .universe
            .planets
            .get(&place)
            .map_or_else(|| place.to_string(), |planet| planet.name.clone())
    }

    pub(super) fn owner_name(&self, owner: Option<PlayerId>) -> String {
        owner.map_or_else(|| "niemandem".to_owned(), |seat| self.round.name_of(seat))
    }

    fn own_place(&self, handle: &str) -> Option<Place> {
        self.world.universe.by_handle(self.seat, handle)
    }

    fn whereabouts(&self, fleet: &Fleet) -> String {
        let name = self.world_name(fleet.place);
        match &fleet.task {
            Task::Flight(flight) => format!(
                "unterwegs nach {}, Ankunft {}",
                self.world_name(flight.target),
                left_label(flight.arrive.0 - self.moment())
            ),
            Task::Battle(_) => format!("im Kampf bei {name} ({})", fleet.place),
            Task::Idle => {
                let owned = self
                    .world
                    .universe
                    .planets
                    .get(&fleet.place)
                    .is_some_and(|planet| planet.owner == Some(fleet.owner));
                if owned {
                    format!("Orbit von {name}")
                } else {
                    format!("bei {name} ({})", fleet.place)
                }
            }
        }
    }
}

pub(super) fn line(text: impl Into<String>) -> Line {
    Line {
        text: text.into(),
        ..Line::default()
    }
}

pub(super) fn noted(text: impl Into<String>, note: impl Into<String>) -> Line {
    Line {
        text: text.into(),
        note: Some(note.into()),
        ..Line::default()
    }
}

pub(super) fn button(label: impl Into<String>, name: &str, argument: impl Into<String>, enabled: bool) -> Button {
    Button {
        label: label.into(),
        name: name.to_owned(),
        argument: argument.into(),
        enabled,
        amount: None,
    }
}

pub(super) fn section(heading: &str, lines: Vec<Line>) -> Section {
    Section {
        heading: heading.to_owned(),
        lines,
    }
}

pub(super) fn price_label(price: Price) -> String {
    format!(
        "{} Adamant und {} Psikristall",
        grouped(price.adamant),
        grouped(price.psikristall)
    )
}

pub(super) fn hours(millis: i64) -> i64 {
    let hour = i64::try_from(SignedDuration::from_hours(1).as_millis()).unwrap_or(i64::MAX);
    millis.saturating_add(hour - 1) / hour
}

pub(super) fn outcome_label(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::AttackerWon => "Sieg",
        Outcome::DefenderHeld => "Niederlage",
        Outcome::Undecided => "unentschieden",
    }
}

/// Whether the yard at `place` offers `hull`: the Bergungsschiff only where
/// the system has an asteroid belt it could mine (belts part 2), so that
/// every other yard reads as before.
fn offers(world: &World, hull: Hull, place: Place) -> bool {
    hull != Hull::Salvage
        || world
            .universe
            .sky
            .get(&place.system_ref())
            .is_some_and(|entry| entry.belt)
}

/// The hulls the yard at `place` builds apart from the capital ships.
fn buildable_hulls(world: &World, place: Place) -> impl Iterator<Item = &'static Hull> + '_ {
    Hull::ALL
        .iter()
        .filter(move |hull| !hull.is_capital() && offers(world, **hull, place))
}

/// One line per model the yard of `place` builds, with its values.
fn yard_lines(look: &Look<'_>, place: Place) -> Vec<Line> {
    let rules = look.rules();
    let navy = look.navy();
    let planet = look.world.universe.planets.get(&place);
    let mut models: Vec<Model> = Hull::ALL
        .iter()
        .filter(|hull| offers(&look.world, **hull, place))
        .map(|hull| Model::Standard(*hull))
        .collect();
    models.extend(
        navy.designs
            .iter()
            .filter(|(_, found)| found.owner == look.seat && found.buildable(rules.moment))
            .map(|(id, _)| Model::Custom(*id)),
    );
    let in_orbit = |model: Model| -> i64 {
        navy.fleets_of(look.seat)
            .filter(|(_, fleet)| fleet.place == place && fleet.task == Task::Idle)
            .map(|(_, fleet)| fleet.ships.get(&model).copied().unwrap_or_default())
            .sum()
    };
    models
        .into_iter()
        .map(|model| {
            let stats = navy.stats(model, rules);
            let hull = navy.hull(model).map_or("", Hull::label);
            let name = navy.model_name(model);
            let title = if name == hull {
                format!("{name} (Standard)")
            } else {
                format!("{name} ({hull})")
            };
            let affordable = look.flies() && planet.is_some_and(|planet| planet.affords(stats.price));
            Line {
                text: format!(
                    "{title}: Angriff {}, Schild {}, Rumpf {}, Tempo {}",
                    grouped(stats.attack),
                    grouped(stats.shield),
                    grouped(stats.structure),
                    grouped(stats.speed)
                ),
                note: Some(format!(
                    "Kosten {} je Schiff · Bauzeit {} · {} im Orbit",
                    price_label(stats.price),
                    largest_unit(stats.build_ms),
                    grouped(in_orbit(model))
                )),
                warn: false,
                buttons: vec![Button {
                    amount: Some(1),
                    ..button("Bauen", ORDER, model.to_string(), affordable)
                }],
            }
        })
        .collect()
}

fn order_lines(look: &Look<'_>, place: Place) -> Vec<Line> {
    let lines: Vec<Line> = look
        .navy()
        .orders
        .iter()
        .filter(|order| order.world == place)
        .map(|order| {
            line(format!(
                "{} {}: {} fertig, alle {}",
                grouped(order.count),
                look.navy().model_name(order.model),
                grouped(order.delivered),
                left_label(order.finish().0 - look.moment()).replace("noch", "in")
            ))
        })
        .collect();
    if lines.is_empty() {
        vec![line("Die Werft ist frei.")]
    } else {
        lines
    }
}

/// Why the ship buttons are off before space flight, as the first line.
fn grounded(look: &Look<'_>) -> Option<Line> {
    (!look.flies()).then(|| Line {
        warn: true,
        ..line("Die Raumfahrt beginnt erst mit Kommunikation 1: bis dahin baut, entwirft und sendet dein Reich keine Schiffe.")
    })
}

fn yard_view(look: &Look<'_>, handle: &str) -> Option<Value> {
    let place = look.own_place(handle)?;
    let name = look.world_name(place);
    let sections = vec![
        section(
            &format!("SCHIFFSBAU AUF {}", name.to_uppercase()),
            grounded(look).into_iter().chain(yard_lines(look, place)).collect(),
        ),
        section("IN DER WERFT", order_lines(look, place)),
        section(
            "ENTWÜRFE",
            vec![Line {
                buttons: vec![button("Zum Flottenbaukasten", "open", YARD, true)],
                ..line("Hier wählst du Vorlage und Zahl. Neue Vorlagen entstehen im Flottenbaukasten.")
            }],
        ),
    ];
    Some(json!({
        "title": format!("{name}: Schiffsbau"),
        "world": { "handle": handle, "name": name, "place": place.to_string() },
        "tabs": [
            { "key": format!("{handle}:bauen"), "label": "Bauen", "active": false },
            { "key": format!("{handle}:ueber"), "label": "Überblick", "active": false },
            { "key": format!("{handle}:{YARD}"), "label": "Schiffsbau", "active": true },
        ],
        "sections": sections,
    }))
}

fn kit_view(look: &Look<'_>) -> Value {
    let rules = look.rules();
    let navy = look.navy();
    let mut lines: Vec<Line> = Hull::ALL
        .iter()
        .filter(|hull| **hull != Hull::Salvage)
        .map(|hull| Line {
            buttons: vec![button("Neuer Entwurf", DRAFT, hull.code(), look.flies())],
            ..noted(
                format!("{} (Standard)", hull.label()),
                "Der Standard kostet nichts. Ein geänderter Entwurf wird entwickelt.",
            )
        })
        .collect();
    for (id, found) in navy.designs.iter().filter(|(_, found)| found.owner == look.seat) {
        let state = match found.ready {
            None => "Entwurf, noch nicht entwickelt".to_owned(),
            Some(ready) if ready.0 > rules.moment.0 => {
                format!("in Entwicklung, {}", left_label(ready.0 - rules.moment.0))
            }
            Some(_) => "entwickelt".to_owned(),
        };
        lines.push(Line {
            buttons: vec![button(found.name.clone(), "open", format!("{YARD}:{id}"), true)],
            ..noted(found.hull.label(), state)
        });
    }
    lines.splice(0..0, grounded(look));
    json!({ "title": "Flottenbaukasten", "sections": [section("ENTWÜRFE", lines)] })
}

fn change_label(change: i64, part: Part) -> String {
    if change > 0 {
        format!("+{change} {}", plural(part))
    } else {
        format!("−{} {}", change.abs(), plural(part))
    }
}

fn plural(part: Part) -> &'static str {
    match part {
        Part::Blaster => "Blaster",
        Part::Lance => "Lichtlanzen",
        Part::Rocket => "Raketenwerfer",
        Part::Flak => "Flak",
        Part::Shield => "Schildgeneratoren",
        Part::Armour => "Panzerplatten",
        Part::Drive => "Triebwerke",
        Part::Wing => "Flügel",
    }
}

/// A share in per mille written as percent with at most one decimal:
/// 300 is "30 %", 125 is "12,5 %". The decimal point moves by one digit.
pub(super) fn percent(per_mille: i64) -> String {
    let digits = per_mille.abs().to_string();
    let sign = if per_mille < 0 { "−" } else { "" };
    let (whole, tenth) = digits.split_at(digits.len() - 1);
    let whole = if whole.is_empty() { "0" } else { whole };
    if tenth == "0" {
        format!("{sign}{whole} %")
    } else {
        format!("{sign}{whole},{tenth} %")
    }
}

fn compare(label: &str, before: i64, after: i64) -> Line {
    let change = if before == after {
        "gleich".to_owned()
    } else if before == 0 {
        "neu".to_owned()
    } else {
        let share = (after - before).saturating_mul(PER_MILLE) / before;
        if share >= 0 {
            format!("+{}", percent(share))
        } else {
            format!("−{}", percent(share.abs()))
        }
    };
    Line {
        warn: after < before,
        ..line(format!("{label} {} → {} ({change})", grouped(before), grouped(after)))
    }
}

fn design_view(look: &Look<'_>, id: u32) -> Option<Value> {
    let rules = look.rules();
    let found = look.navy().designs.get(&id).filter(|found| found.owner == look.seat)?;
    let standard = design::stats(found.hull, &found.hull.standard(rules), rules);
    let stats = design::stats(found.hull, &found.parts, rules);
    let draft = found.ordered.is_none();
    let changes: Vec<Line> = design::changes(found.hull, &found.parts, rules)
        .into_iter()
        .map(|(part, change)| line(change_label(change, part)))
        .collect();
    let changes = if changes.is_empty() {
        vec![line("Noch gleich dem Standard.")]
    } else {
        changes
    };
    let effects = vec![
        compare("Schaden", standard.attack, stats.attack),
        compare("Schild", standard.shield, stats.shield),
        compare("Rumpf", standard.structure, stats.structure),
        compare("Tempo", standard.speed, stats.speed),
        compare("Preis je Schiff (Adamant)", standard.price.adamant, stats.price.adamant),
    ];
    let parts: Vec<Line> = Part::ALL
        .iter()
        .map(|part| Line {
            buttons: if draft {
                vec![
                    button("+", REFIT, format!("{id}:{}:{PLUS}", part.code()), true),
                    button(
                        "−",
                        REFIT,
                        format!("{id}:{}:{MINUS}", part.code()),
                        design::count(&found.parts, *part) > 0,
                    ),
                ]
            } else {
                Vec::new()
            },
            ..line(format!("{}: {}", plural(*part), design::count(&found.parts, *part)))
        })
        .collect();
    let (price, span) = design::development(found.hull, &found.parts, rules);
    let capital = look.world.players.get(&look.seat).and_then(|player| player.capital);
    let affordable = capital
        .and_then(|place| look.world.universe.planets.get(&place))
        .is_some_and(|planet| planet.affords(price));
    let development = match found.ready {
        None => vec![
            line(format!("Kosten: {}", price_label(price))),
            line(format!(
                "Dauer: {} Stunden in der Schiffsschmiede. Solange baust du weiter den alten Entwurf.",
                hours(span)
            )),
            line("Bringt: Erfahrung für deine Konstrukteure in den Linien, auf die der Entwurf setzt."),
            Line {
                buttons: vec![button(
                    "Entwurf entwickeln",
                    DEVELOP,
                    id.to_string(),
                    affordable && design::count(&found.parts, Part::Drive) > 0,
                )],
                ..line(if design::count(&found.parts, Part::Drive) > 0 {
                    "Danach darf jede Werft ihn bauen."
                } else {
                    "Ohne Triebwerk verlässt dieses Schiff die Werft nicht."
                })
            },
        ],
        Some(ready) if ready.0 > rules.moment.0 => vec![line(format!(
            "In Entwicklung, fertig {}. Solange baust du weiter den alten Entwurf.",
            left_label(ready.0 - rules.moment.0)
        ))],
        Some(_) => vec![line("Entwickelt: jede deiner Werften baut ihn.")],
    };
    Some(json!({
        "title": format!("Entwurf {}", found.name),
        "sections": [
            section(&format!("WAS GEÄNDERT IST ({})", found.hull.label().to_uppercase()), changes),
            section("FOLGEN", effects),
            section("TEILE", parts),
            section("ENTWICKLUNG", development),
        ],
    }))
}

fn fleets_view(look: &Look<'_>) -> Value {
    let rules = look.rules();
    let navy = look.navy();
    let mut sections: Vec<Section> = navy
        .fleets_of(look.seat)
        .map(|(id, fleet)| {
            let stance_buttons = Stance::ALL
                .iter()
                .map(|stance| {
                    button(
                        stance.label(),
                        STANCE,
                        format!("{id}:{}", stance.code()),
                        *stance != fleet.stance,
                    )
                })
                .collect();
            let focus_buttons = Focus::ALL
                .iter()
                .map(|focus| {
                    button(
                        focus.label(),
                        FOCUS,
                        format!("{id}:{}", focus.code()),
                        *focus != fleet.focus,
                    )
                })
                .collect();
            let supply = navy.supplied(fleet, &look.world.universe, rules).map_or_else(
                || {
                    Line {
                        warn: true,
                        ..line("Versorgung: nicht versorgt, kein eigener Hafen in Reichweite; Treibstoff wird teurer, keine Reparatur")
                    }
                },
                |base| line(format!("Versorgung: versorgt von {}", look.world_name(base))),
            );
            let mut lines = vec![
                line(format!(
                    "Ort: {} · {} Schiffe · Angriff {}",
                    look.whereabouts(fleet),
                    grouped(fleet.size()),
                    grouped(navy.attack(fleet, rules))
                )),
                Line {
                    buttons: stance_buttons,
                    ..line(format!("Haltung: {} ({})", fleet.stance.label(), fleet.stance.meaning()))
                },
                Line {
                    buttons: focus_buttons,
                    ..line(format!("Zielvorrang: {} ({})", fleet.focus.label(), fleet.focus.meaning()))
                },
                supply,
            ];
            lines.extend(commander_lines(fleet, rules));
            if matches!(&fleet.task, Task::Flight(flight) if flight.mission == Mission::Assault) {
                lines.push(Line {
                    buttons: vec![button("Zurückrufen", RECALL, id.to_string(), true)],
                    ..line("Der Angriff lässt sich noch abbrechen.")
                });
            }
            section(&fleet.name.to_uppercase(), lines)
        })
        .collect();
    if sections.is_empty() {
        sections.push(section(
            "FLOTTEN",
            vec![line("Du hast noch keine Schiffe. Baue sie in der Werft einer Welt.")],
        ));
    }
    json!({ "title": "Flotten und Kommandeure", "sections": sections })
}

fn commander_lines(fleet: &Fleet, rules: Rules<'_>) -> Vec<Line> {
    let retreat = fleet.doctrine().retreat(rules).map_or_else(
        || "Folge: sucht die Schlacht, Rückzug nur auf Befehl".to_owned(),
        |limit| format!("Folge: Rückzug bei Verlusten über {}", percent(limit)),
    );
    let Some(commander) = &fleet.commander else {
        return vec![
            line("Kommandeur: keiner; der Marschall führt nach der Doktrin des Reichs"),
            line("Treue: zählt erst mit einem Kommandeur"),
            line(retreat),
        ];
    };
    let facts = commander
        .facts
        .iter()
        .map(|fact| {
            let sign = if fact.weight >= 0 { "+" } else { "−" };
            format!("{} ({sign}{})", fact.text, fact.weight.abs())
        })
        .collect::<Vec<_>>()
        .join(" · ");
    vec![
        line(format!(
            "Kommandeur: {}, {}, {}, Stufe {}, Ruhm {}",
            commander.name,
            commander.doctrine.label(),
            commander.character,
            commander.level,
            commander.renown
        )),
        Line {
            warn: commander.loyalty(rules) < rules.value(Param::FleetsLoyaltyBase),
            ..noted(
                format!(
                    "Treue: {} von {}",
                    commander.loyalty(rules),
                    rules.value(Param::FleetsLoyaltyMax)
                ),
                facts,
            )
        },
        line(retreat),
    ]
}

fn sighting_lines(look: &Look<'_>, target: Place, seen: Option<&Sighting>) -> Vec<Line> {
    let rules = look.rules();
    let Some(seen) = seen else {
        return vec![line(
            "Kein Bericht: Verteidigung des Ziels und Flotte des Ziels sind unbekannt. Späh die Welt erst aus.",
        )];
    };
    let ships: i64 = seen.ships.values().sum();
    let hulls = seen
        .ships
        .iter()
        .map(|(hull, many)| format!("{many} {}", hull.label()))
        .collect::<Vec<_>>()
        .join(", ");
    let defence = seen.lances.saturating_mul(rules.value(Param::FleetsRingLanceDamage));
    vec![
        line(format!(
            "Bericht {} über {}",
            ago_label(look.moment() - seen.seen.0),
            look.world_name(target)
        )),
        line(format!(
            "Verteidigung des Ziels: Verteidigungswert {} ({} Lichtlanzen)",
            grouped(defence),
            grouped(seen.lances)
        )),
        line(if ships > 0 {
            format!(
                "Flotte des Ziels: {} Schiffe dort ({hulls}), Angriff {}",
                grouped(ships),
                grouped(seen.attack)
            )
        } else {
            "Flotte des Ziels: keine Schiffe dort".to_owned()
        }),
    ]
}

fn attack_view(look: &Look<'_>, target: Place) -> Option<Value> {
    let rules = look.rules();
    let navy = look.navy();
    let planet = look.world.universe.planets.get(&target)?;
    if planet.owner == Some(look.seat) {
        return None;
    }
    let seen = navy.sightings.get(&look.seat).and_then(|known| known.get(&target));
    // A marshal who works less lets every flight last longer (§87).
    let pace = polis_core::politics::flight_pace(&look.world, rules.settings, rules.moment, look.seat);
    let marshal_hint = polis_core::politics::loyalty_of(
        &look.world,
        rules.settings,
        rules.moment,
        look.seat,
        polis_core::politics::Office::Marshal,
    )
    .map_or_else(
        || format!("+{} % ohne Marschall", (pace - polis_core::universe::PER_MILLE) / 10),
        |loyal| {
            format!(
                "+{} % Marschall, Treue {loyal}",
                (pace - polis_core::universe::PER_MILLE) / 10
            )
        },
    );
    let mut owned: Vec<Line> = navy
        .fleets_of(look.seat)
        .filter(|(_, fleet)| fleet.task == Task::Idle && fleet.size() > 0)
        .map(|(id, fleet)| {
            let (span, fuel) = navy.flight(fleet, target, &look.world.universe, rules);
            let span = span.saturating_mul(pace) / polis_core::universe::PER_MILLE;
            let forecast = seen.map_or_else(
                || "Prognose: offen, ohne Bericht".to_owned(),
                |seen| {
                    let guess = navy.forecast(fleet, seen, rules);
                    format!(
                        "Prognose: {} nach {} Runden, {} Schiffe verloren",
                        outcome_label(guess.outcome),
                        guess.rounds,
                        guess.lost
                    )
                },
            );
            let tank = look
                .world
                .universe
                .planets
                .get(&fleet.place)
                .filter(|planet| planet.owner == Some(look.seat))
                .map_or(0, |planet| planet.stock_of(Good::Promethium));
            Line {
                text: format!(
                    "{}: {} da, Angriff {}",
                    fleet.name,
                    grouped(fleet.size()),
                    grouped(navy.attack(fleet, rules))
                ),
                note: Some(format!(
                    "Flugzeit {}{} · Verbrauch {} Promethium · {forecast}",
                    largest_unit(span),
                    if pace > polis_core::universe::PER_MILLE {
                        format!(" ({marshal_hint})")
                    } else {
                        String::new()
                    },
                    grouped(fuel)
                )),
                warn: false,
                buttons: vec![button("Senden", SEND, id.to_string(), look.flies() && tank >= fuel)],
            }
        })
        .collect();
    if owned.is_empty() {
        owned.push(line("Keine Flotte steht bereit: 0 da."));
    }
    owned.splice(0..0, grounded(look));
    Some(json!({
        "title": format!("Angriff auf {}", planet.name),
        "sections": [
            section("ZIEL", vec![line(format!(
                "{} ({target}), gehört {}",
                planet.name,
                look.owner_name(planet.owner)
            ))]),
            section("WAS DU WEISST", sighting_lines(look, target, seen)),
            section("DEINE FLOTTEN", owned),
        ],
    }))
}

fn targets_view(look: &Look<'_>) -> Value {
    let navy = look.navy();
    let known = navy.sightings.get(&look.seat);
    let limit = usize::try_from(look.round.value(Param::FleetsTargetsRows)).unwrap_or(usize::MAX);
    let mut places: Vec<(bool, Place)> = look
        .world
        .universe
        .planets
        .iter()
        .filter(|(place, planet)| {
            planet.owner.is_some_and(|owner| owner != look.seat)
                && look.world.universe.knows(look.seat, place.system_ref())
        })
        .map(|(place, _)| (known.is_none_or(|known| !known.contains_key(place)), *place))
        .collect();
    for place in known.into_iter().flat_map(|known| known.keys()) {
        if !places.iter().any(|(_, listed)| listed == place) {
            places.push((false, *place));
        }
    }
    places.sort();
    let lines: Vec<Line> = places
        .into_iter()
        .take(limit)
        .filter_map(|(_, place)| {
            let planet = look.world.universe.planets.get(&place)?;
            let report = known.and_then(|known| known.get(&place)).map_or_else(
                || "kein Bericht".to_owned(),
                |seen| format!("Bericht {}", ago_label(look.moment() - seen.seen.0)),
            );
            Some(Line {
                buttons: vec![
                    button("Angreifen", "z45att", place.to_string(), true),
                    button("Belagern", "zlbel", place.to_string(), true),
                ],
                ..noted(
                    format!("{} ({place}), {}", planet.name, look.owner_name(planet.owner)),
                    report,
                )
            })
        })
        .collect();
    let lines = if lines.is_empty() {
        vec![line("Du kennst noch keine fremde Welt.")]
    } else {
        lines
    };
    json!({ "title": "Ziele", "sections": [section("BEKANNTE FREMDE WELTEN", lines)] })
}

/// The hostile flights against `place`, the first arriving first.
fn threats(world: &World, place: Place, seat: PlayerId) -> Vec<(u32, &Fleet, i64)> {
    let mut found: Vec<(u32, &Fleet, i64)> = world
        .navy
        .fleets
        .iter()
        .filter(|(_, fleet)| fleet.owner != seat)
        .filter_map(|(id, fleet)| match &fleet.task {
            Task::Flight(flight) if flight.mission == Mission::Assault && flight.target == place => {
                Some((*id, fleet, flight.arrive.0))
            }
            Task::Idle | Task::Battle(_) | Task::Flight(_) => None,
        })
        .collect();
    found.sort_by_key(|(id, _, arrive)| (*arrive, *id));
    found
}

fn defence_view(look: &Look<'_>, handle: &str) -> Option<Value> {
    let (rules, flies) = (look.rules(), look.flies());
    let navy = look.navy();
    let place = look.own_place(handle)?;
    let name = look.world_name(place);
    let planet = look.world.universe.planets.get(&place)?;
    let threats = threats(&look.world, place, look.seat);
    let first = threats.first().map(|(_, _, arrive)| *arrive);
    let mut attack = Vec::new();
    for (_, fleet, arrive) in &threats {
        attack.push(line(format!(
            "Feindflotte von {}: {} Schiffe, Angriffswert {}",
            look.owner_name(Some(fleet.owner)),
            grouped(fleet.size()),
            grouped(navy.attack(fleet, rules))
        )));
        attack.push(line(format!("Angriff in {}", largest_unit(arrive - look.moment()))));
    }
    if attack.is_empty() {
        attack.push(line(format!("Kein Angriff auf {name} bekannt.")));
    }
    let ring = navy.rings.get(&place).cloned().unwrap_or_default();
    let mut today = vec![line(format!(
        "Vorhanden: Verteidigungsring Stufe {} von {} ({} Lichtlanzen), Verteidigungswert {}",
        ring.level,
        rules.value(Param::FleetsRingLevels),
        ring.lances(rules),
        grouped(navy.defence(place, Some(look.seat), rules))
    ))];
    for (_, fleet) in navy.defenders(place, look.seat) {
        today.push(line(format!(
            "{}: {} Schiffe, Angriff {}",
            fleet.name,
            grouped(fleet.size()),
            grouped(navy.attack(fleet, rules))
        )));
    }
    let in_time = |ready: i64| -> &'static str {
        match first {
            Some(arrive) if ready > arrive => "zu spät",
            Some(_) => "rechtzeitig",
            None => "kein Angriff in Sicht",
        }
    };
    let build_ms = rules.value(Param::FleetsRingBuildMs);
    let price = navy.ring_price(place, rules);
    let ring_open = ring.raising.is_none() && ring.level < rules.value(Param::FleetsRingLevels);
    let mut build = vec![Line {
        text: format!(
            "Verteidigungsring Stufe {}: Kosten {}",
            ring.level + 1,
            price_label(price)
        ),
        note: Some(format!(
            "Bauzeit {}: {} · +{} Lichtlanzen",
            largest_unit(build_ms),
            in_time(look.moment().saturating_add(build_ms)),
            rules.value(Param::FleetsRingLances)
        )),
        warn: false,
        buttons: vec![button("Bauen", RING, "", ring_open && planet.affords(price))],
    }];
    let queued = navy
        .orders
        .iter()
        .filter(|order| order.world == place)
        .map(|order| order.finish().0)
        .max()
        .unwrap_or(look.moment())
        .max(look.moment());
    for hull in buildable_hulls(&look.world, place) {
        let model = Model::Standard(*hull);
        let stats = navy.stats(model, rules);
        build.push(Line {
            text: format!(
                "{}: Angriff {}, Kosten {} je Schiff",
                hull.label(),
                grouped(stats.attack),
                price_label(stats.price)
            ),
            note: Some(format!(
                "Bauzeit {} je Schiff: das erste {}",
                largest_unit(stats.build_ms),
                in_time(queued.saturating_add(stats.build_ms))
            )),
            warn: false,
            buttons: vec![Button {
                amount: Some(1),
                ..button("Bauen", ORDER, model.to_string(), flies && planet.affords(stats.price))
            }],
        });
    }
    build.splice(0..0, grounded(look));
    Some(json!({
        "title": format!("Abwehr von {name}"),
        "sections": [
            section("ANGRIFF", attack),
            section("DEINE ABWEHR HEUTE", today),
            section("VERTEIDIGUNG BAUEN", build),
        ],
    }))
}

/// What a window of the fleets shows.
#[must_use]
pub fn view(viewer: Viewer<'_>, window_key: &str, _argument: Option<&str>) -> Option<Value> {
    let look = Look::new(viewer);
    match window_key {
        "werft" => return Some(kit_view(&look)),
        "flotten" => return Some(fleets_view(&look)),
        "ziele" => return Some(targets_view(&look)),
        _ => {}
    }
    if let Some(rest) = window_key.strip_prefix("werft:") {
        return design_view(&look, rest.parse().ok()?);
    }
    if let Some(rest) = window_key.strip_prefix("angriff:") {
        return attack_view(&look, rest.parse().ok()?);
    }
    if let Some(handle) = window_key.strip_prefix("abwehr:") {
        return defence_view(&look, handle);
    }
    let handle = window_key.strip_prefix("world:")?.strip_suffix(":werft")?;
    yard_view(&look, handle)
}

/// The own world a window stands for: `world:<handle>:werft` or `abwehr:<handle>`.
fn window_world(viewer: Viewer<'_>, window: &str) -> Option<Place> {
    let handle = window.strip_prefix("abwehr:").or_else(|| {
        window
            .strip_prefix("world:")
            .and_then(|rest| rest.strip_suffix(":werft"))
    })?;
    viewer.round.world.universe.by_handle(viewer.seat, handle)
}

fn pair(argument: &str) -> Option<(u32, &str)> {
    let (id, rest) = argument.split_once(':')?;
    Some((id.parse().ok()?, rest))
}

/// The command of an action in a window of the fleets.
#[must_use]
pub fn action(viewer: Viewer<'_>, action: Action<'_>) -> Option<Result<Command, String>> {
    let player = viewer.seat;
    let unknown = || format!("Unbekannte Angabe: {}", action.argument);
    let command = match action.name {
        ORDER => {
            let world = window_world(viewer, action.window)?;
            let (model, count) = action.argument.rsplit_once(':').unwrap_or((action.argument, "1"));
            match (Model::parse(model), count.parse::<i64>()) {
                (Some(model), Ok(count)) => Ok(FleetCommand::OrderShips {
                    player,
                    world,
                    model,
                    count,
                }),
                _ => Err(unknown()),
            }
        }
        RING => window_world(viewer, action.window)
            .map(|world| FleetCommand::RaiseRing { player, world })
            .ok_or_else(unknown),
        DRAFT => Hull::from_code(action.argument)
            .map(|hull| {
                let made = viewer
                    .round
                    .world
                    .navy
                    .designs
                    .values()
                    .filter(|found| found.owner == player && found.hull == hull)
                    .count();
                FleetCommand::Draft {
                    player,
                    hull,
                    name: format!("{} Entwurf {}", hull.label(), made + 1),
                }
            })
            .ok_or_else(unknown),
        REFIT => {
            let parsed = pair(action.argument).and_then(|(design, rest)| {
                let (part, way) = rest.split_once(':')?;
                let delta = match way {
                    PLUS => 1,
                    MINUS => -1,
                    _ => return None,
                };
                Some(FleetCommand::Refit {
                    player,
                    design,
                    part: Part::from_code(part)?,
                    delta,
                })
            });
            parsed.ok_or_else(unknown)
        }
        DEVELOP => action
            .argument
            .parse()
            .map(|design| FleetCommand::Develop { player, design })
            .map_err(|_| unknown()),
        STANCE => pair(action.argument)
            .and_then(|(fleet, code)| {
                Some(FleetCommand::SetStance {
                    player,
                    fleet,
                    stance: Stance::from_code(code)?,
                })
            })
            .ok_or_else(unknown),
        FOCUS => pair(action.argument)
            .and_then(|(fleet, code)| {
                Some(FleetCommand::SetFocus {
                    player,
                    fleet,
                    focus: Focus::from_code(code)?,
                })
            })
            .ok_or_else(unknown),
        SEND => {
            let target: Place = action.window.strip_prefix("angriff:")?.parse().ok()?;
            action
                .argument
                .parse()
                .map(|fleet| FleetCommand::Launch {
                    player,
                    fleet,
                    target,
                    mission: Mission::Assault,
                })
                .map_err(|_| unknown())
        }
        RECALL => action
            .argument
            .parse()
            .map(|fleet| FleetCommand::Recall { player, fleet })
            .map_err(|_| unknown()),
        _ => return None,
    };
    Some(command.map(Command::Fleet))
}

/// The notices of the fleets: an attack on an own world, the reports of
/// battles, a design ready.
#[must_use]
pub fn notices(round: &Round, seat: PlayerId) -> Vec<Notice> {
    let world = round.world_now();
    let rules = Rules {
        settings: &round.settings,
        moment: round.game_time(),
    };
    let mut found = Vec::new();
    for (place, planet) in world.universe.worlds_of(seat) {
        let handle = world.universe.handle(*place);
        for (id, fleet, arrive) in threats(&world, *place, seat) {
            found.push(Notice {
                key: format!("feindflotte:{id}"),
                sheet: Sheet::Needs,
                decision: true,
                urgent: true,
                title: format!("Feindflotte greift {} an", planet.name),
                stake: format!(
                    "{} Schiffe von {}. Sonst verliert {} Lanzen und ein Teil des Lagers: Verteidigung bauen",
                    grouped(fleet.size()),
                    round.name_of(fleet.owner),
                    planet.name
                ),
                deadline: Some(polis_core::GameMs(arrive)),
                happened: None,
                window: Some(format!("abwehr:{handle}")),
                category: Some("Kampf".to_owned()),
                ..Notice::default()
            });
        }
    }
    for report in world.navy.reports.get(&seat).into_iter().flatten() {
        let ours = report.attacker == seat;
        let result = match (report.outcome, ours) {
            (Outcome::AttackerWon, true) => "gewonnen",
            (Outcome::AttackerWon, false) => "verloren",
            (Outcome::DefenderHeld, true) => "abgewehrt worden",
            (Outcome::DefenderHeld, false) => "gehalten",
            (Outcome::Undecided, _) => "unentschieden",
        };
        let name = world
            .universe
            .planets
            .get(&report.place)
            .map_or_else(|| report.place.to_string(), |planet| planet.name.clone());
        found.push(Notice {
            key: format!("schlacht:{}:{}", report.place, report.ended.0),
            sheet: Sheet::Reports,
            decision: false,
            urgent: false,
            title: format!("Schlacht bei {name}: {result}"),
            stake: format!(
                "{} Runden, Verluste {} gegen {}",
                report.rounds,
                grouped(report.lost.attacker),
                grouped(report.lost.defender)
            ),
            deadline: None,
            happened: Some(report.ended),
            window: Some("flotten".to_owned()),
            category: Some("Kampf".to_owned()),
            ..Notice::default()
        });
    }
    for (id, found_design) in world.navy.designs.iter().filter(|(_, found)| found.owner == seat) {
        if let Some(ready) = found_design.ready.filter(|ready| *ready <= rules.moment) {
            found.push(Notice {
                key: format!("entwurf:{id}"),
                sheet: Sheet::Reports,
                decision: false,
                urgent: false,
                title: format!("Entwurf {} ist entwickelt", found_design.name),
                stake: "Jede deiner Werften baut ihn jetzt.".to_owned(),
                deadline: None,
                happened: Some(ready),
                window: Some(format!("werft:{id}")),
                category: Some("Werft".to_owned()),
                ..Notice::default()
            });
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use polis_core::{EventKind, GameMs, Settings};

    use super::*;
    use crate::game::seeds::fleets::{data, stage};

    const LEA: PlayerId = PlayerId(1);

    fn round(attacked: bool) -> Round {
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
        stage(&mut round.world, LEA, PlayerId(2), &data().unwrap(), attacked);
        round
    }

    fn shown(round: &Round, key: &str) -> String {
        let viewer = Viewer { round, seat: LEA };
        view(viewer, key, None).unwrap_or_else(|| panic!("{key}")).to_string()
    }

    fn act(round: &Round, window: &str, name: &str, argument: &str) -> Option<Result<Command, String>> {
        let viewer = Viewer { round, seat: LEA };
        action(viewer, Action { window, name, argument })
    }

    fn fleet_of(command: Option<Result<Command, String>>) -> FleetCommand {
        match command {
            Some(Ok(Command::Fleet(order))) => order,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_share_in_per_mille_reads_as_percent() {
        assert_eq!(percent(300), "30 %");
        assert_eq!(percent(125), "12,5 %");
        assert_eq!(percent(5), "0,5 %");
        assert_eq!(percent(-40), "−4 %");
        assert_eq!(percent(0), "0 %");
    }

    #[test]
    fn the_yard_offers_the_salvage_ship_only_in_a_system_with_a_belt() {
        let mut round = round(false);
        let capital = round.world.players[&LEA].capital.unwrap();
        for entry in round.world.universe.sky.values_mut() {
            entry.belt = false;
        }
        for key in ["world:aur:werft", "abwehr:aur"] {
            assert!(!shown(&round, key).contains("Bergungsschiff"), "{key}");
        }
        assert!(!shown(&round, "werft").contains("Bergungsschiff"));
        round.world.universe.sky.get_mut(&capital.system_ref()).unwrap().belt = true;
        assert!(shown(&round, "world:aur:werft").contains("Bergungsschiff"));
        assert!(shown(&round, "abwehr:aur").contains("Bergungsschiff"));
    }

    #[test]
    fn the_yard_of_a_world_shows_values_price_time_and_stock() {
        let round = round(false);
        let text = shown(&round, "world:aur:werft");
        for fact in [
            "Angriff 16",
            "Kosten 3.700 Adamant",
            "Bauzeit 1 Min",
            "24 im Orbit",
            "Schiffsbau",
            "Die Werft ist frei",
        ] {
            assert!(text.contains(fact), "{fact} in {text}");
        }
        assert_eq!(
            view(
                Viewer {
                    round: &round,
                    seat: LEA
                },
                "world:aur:bauen",
                None
            ),
            None
        );
        assert_eq!(
            view(
                Viewer {
                    round: &round,
                    seat: LEA
                },
                "world:xyz:werft",
                None
            ),
            None
        );
        let order = fleet_of(act(&round, "world:aur:werft", ORDER, "aj:12"));
        let aurelia = round.world.universe.by_handle(LEA, "aur").unwrap();
        assert_eq!(
            order,
            FleetCommand::OrderShips {
                player: LEA,
                world: aurelia,
                model: Model::Standard(Hull::Interceptor),
                count: 12
            }
        );
        assert!(matches!(
            fleet_of(act(&round, "world:aur:werft", ORDER, "fr")),
            FleetCommand::OrderShips { count: 1, .. }
        ));
        assert!(matches!(act(&round, "world:aur:werft", ORDER, "xx:1"), Some(Err(_))));
        assert!(act(&round, "world:aur:bauen", ORDER, "aj:1").is_none());
        assert!(act(&round, "world:aur:werft", "ausbauen", "x").is_none());
    }

    #[test]
    fn an_order_shows_in_the_yard() {
        let mut round = round(false);
        let aurelia = round.world.universe.by_handle(LEA, "aur").unwrap();
        polis_core::research::teach(&mut round.world, LEA, polis_core::research::Tech::Communication1);
        round
            .world
            .apply(
                &Settings::defaults(),
                GameMs(0),
                &Command::Fleet(FleetCommand::OrderShips {
                    player: LEA,
                    world: aurelia,
                    model: Model::Standard(Hull::Frigate),
                    count: 2,
                }),
            )
            .unwrap();
        let text = shown(&round, "world:aur:werft");
        assert!(text.contains("2 Fregatte: 0 fertig, alle in 10 Min"), "{text}");
    }

    #[test]
    fn the_kit_lists_designs_and_a_draft_shows_its_changes() {
        let round = round(false);
        let kit = shown(&round, "werft");
        assert!(kit.contains("Stachelschwein") && kit.contains("Abfangjäger (Standard)"));
        let id = round.world.navy.designs.keys().next().copied().unwrap();
        let text = shown(&round, &format!("werft:{id}"));
        for fact in [
            "+18 Blaster",
            "−2 Flügel",
            "Tempo",
            "Schaden 16 → 160",
            "5.000 Adamant",
            "5 Stunden",
            "baust du weiter den alten",
            "Entwurf entwickeln",
        ] {
            assert!(text.contains(fact), "{fact} in {text}");
        }
        assert_eq!(
            view(
                Viewer {
                    round: &round,
                    seat: LEA
                },
                "werft:999",
                None
            ),
            None
        );
        assert_eq!(
            view(
                Viewer {
                    round: &round,
                    seat: LEA
                },
                "werft:x",
                None
            ),
            None
        );
        assert_eq!(
            fleet_of(act(&round, "werft", DRAFT, "fr")),
            FleetCommand::Draft {
                player: LEA,
                hull: Hull::Frigate,
                name: "Fregatte Entwurf 1".to_owned()
            }
        );
        assert!(matches!(
            fleet_of(act(&round, "werft", DRAFT, "aj")),
            FleetCommand::Draft { name, .. } if name == "Abfangjäger Entwurf 2"
        ));
        assert_eq!(
            fleet_of(act(&round, &format!("werft:{id}"), REFIT, &format!("{id}:schild:plus"))),
            FleetCommand::Refit {
                player: LEA,
                design: id,
                part: Part::Shield,
                delta: 1
            }
        );
        assert!(matches!(
            fleet_of(act(&round, "werft", REFIT, &format!("{id}:trieb:minus"))),
            FleetCommand::Refit { delta: -1, .. }
        ));
        assert!(matches!(
            act(&round, "werft", REFIT, &format!("{id}:trieb:mehr")),
            Some(Err(_))
        ));
        assert!(matches!(act(&round, "werft", REFIT, "x"), Some(Err(_))));
        assert_eq!(
            fleet_of(act(&round, "werft", DEVELOP, &id.to_string())),
            FleetCommand::Develop {
                player: LEA,
                design: id
            }
        );
        assert!(matches!(act(&round, "werft", DEVELOP, "x"), Some(Err(_))));
        assert!(matches!(act(&round, "werft", DRAFT, "x"), Some(Err(_))));
    }

    #[test]
    fn a_developing_and_a_developed_design_say_so() {
        let mut round = round(false);
        let id = round.world.navy.designs.keys().next().copied().unwrap();
        round.world.navy.designs.get_mut(&id).unwrap().ordered = Some(GameMs(0));
        round.world.navy.designs.get_mut(&id).unwrap().ready = Some(GameMs(10));
        assert!(shown(&round, &format!("werft:{id}")).contains("In Entwicklung"));
        assert!(shown(&round, "werft").contains("in Entwicklung"));
        round.clock.frozen = Some(GameMs(10));
        assert!(shown(&round, &format!("werft:{id}")).contains("Entwickelt"));
        assert!(shown(&round, "world:aur:werft").contains("Stachelschwein (Abfangjäger)"));
        let notices = notices(&round, LEA);
        assert!(
            notices
                .iter()
                .any(|notice| notice.title == "Entwurf Stachelschwein ist entwickelt")
        );
    }

    #[test]
    fn the_fleets_show_stance_supply_commander_and_loyalty() {
        let round = round(false);
        let text = shown(&round, "flotten");
        for fact in [
            "HEIMATFLOTTE AURELIA",
            "Haltung: Halten",
            "versorgt von Aurelia",
            "Kommandeur: Ysolde Karn",
            "Treue: 71 von 100",
            "Rückzug bei Verlusten über 30 %",
            "Rückzug nur auf Befehl",
            "Raubzug",
            "Geleit",
            "Jäger zuerst",
        ] {
            assert!(text.contains(fact), "{fact} in {text}");
        }
        let id = *round.world.navy.fleets_of(LEA).next().unwrap().0;
        assert_eq!(
            fleet_of(act(&round, "flotten", STANCE, &format!("{id}:raub"))),
            FleetCommand::SetStance {
                player: LEA,
                fleet: id,
                stance: Stance::Raid
            }
        );
        assert_eq!(
            fleet_of(act(&round, "flotten", FOCUS, &format!("{id}:turm"))),
            FleetCommand::SetFocus {
                player: LEA,
                fleet: id,
                focus: Focus::Towers
            }
        );
        assert!(matches!(
            act(&round, "flotten", STANCE, &format!("{id}:x")),
            Some(Err(_))
        ));
        assert!(matches!(act(&round, "flotten", FOCUS, "x"), Some(Err(_))));
        assert_eq!(
            fleet_of(act(&round, "flotten", RECALL, &id.to_string())),
            FleetCommand::Recall { player: LEA, fleet: id }
        );
        assert!(matches!(act(&round, "flotten", RECALL, "x"), Some(Err(_))));
    }

    #[test]
    fn a_fleet_far_away_and_without_commander() {
        let mut round = round(false);
        let target: Place = "1:29:7".parse().unwrap();
        let id = *round.world.navy.fleets_of(LEA).next().unwrap().0;
        let fleet = round.world.navy.fleets.get_mut(&id).unwrap();
        fleet.commander = None;
        fleet.task = Task::Flight(polis_core::fleets::Flight {
            target,
            mission: Mission::Assault,
            depart: GameMs(0),
            arrive: GameMs(7_200_000),
            loot: std::collections::BTreeMap::new(),
        });
        let text = shown(&round, "flotten");
        assert!(text.contains("unterwegs nach Kaltmark"), "{text}");
        assert!(text.contains("Kommandeur: keiner"));
        assert!(text.contains("Zurückrufen"));
        round.world.navy.fleets.get_mut(&id).unwrap().task = Task::Idle;
        round.world.navy.fleets.get_mut(&id).unwrap().place = target;
        round.world.navy.fleets.get_mut(&id).unwrap().home = target;
        round
            .settings
            .change(Param::FleetsSupplyRange, 0, GameMs(0), true)
            .unwrap();
        let text = shown(&round, "flotten");
        assert!(
            text.contains("bei Kaltmark (1:29:7)") && text.contains("nicht versorgt"),
            "{text}"
        );
        round.world.navy.fleets.retain(|_, fleet| fleet.owner != LEA);
        assert!(shown(&round, "flotten").contains("noch keine Schiffe"));
    }

    #[test]
    fn the_targets_and_the_attack_show_what_the_decision_needs() {
        let round = round(false);
        let targets = shown(&round, "ziele");
        assert!(
            targets.contains("Kaltmark (1:29:7), Haus Kaltmark") && targets.contains("z45att"),
            "{targets}"
        );
        assert!(targets.contains("Bericht vor 3 h"));
        let text = shown(&round, "angriff:1:29:7");
        for fact in [
            "34 da",
            "Flugzeit",
            "Verbrauch",
            "Verteidigung des Ziels: Verteidigungswert 1.600",
            "Flotte des Ziels: 6 Schiffe dort",
            "Prognose: Niederlage nach 2 Runden",
            "Bericht vor 3 h",
            "Senden",
        ] {
            assert!(text.contains(fact), "{fact} in {text}");
        }
        let id = *round.world.navy.fleets_of(LEA).next().unwrap().0;
        assert_eq!(
            fleet_of(act(&round, "angriff:1:29:7", SEND, &id.to_string())),
            FleetCommand::Launch {
                player: LEA,
                fleet: id,
                target: "1:29:7".parse().unwrap(),
                mission: Mission::Assault
            }
        );
        assert!(matches!(act(&round, "angriff:1:29:7", SEND, "x"), Some(Err(_))));
        assert!(act(&round, "angriff:x", SEND, "1").is_none());
        let aurelia = round.world.universe.by_handle(LEA, "aur").unwrap();
        assert_eq!(
            view(
                Viewer {
                    round: &round,
                    seat: LEA
                },
                &format!("angriff:{aurelia}"),
                None
            ),
            None
        );
        assert_eq!(
            view(
                Viewer {
                    round: &round,
                    seat: LEA
                },
                "angriff:9:9:9",
                None
            ),
            None
        );
        assert!(act(&round, "ziele", "unbekannt", "").is_none());
    }

    #[test]
    fn without_a_report_or_a_fleet_the_attack_says_so() {
        let mut round = round(false);
        round.world.navy.sightings.clear();
        round.world.navy.fleets.retain(|_, fleet| fleet.owner != LEA);
        let text = shown(&round, "angriff:1:29:7");
        assert!(text.contains("Kein Bericht") && text.contains("0 da"), "{text}");
        let targets = shown(&round, "ziele");
        assert!(targets.contains("kein Bericht"), "{targets}");
        round.world.universe.knowledge.clear();
        assert!(shown(&round, "ziele").contains("noch keine fremde Welt"));
    }

    #[test]
    fn the_defence_weighs_build_time_against_the_arrival() {
        let round = round(true);
        let text = shown(&round, "abwehr:nox");
        for fact in [
            "Feindflotte von Haus Kaltmark: 24 Schiffe, Angriffswert",
            "Angriff in 5 h",
            "Vorhanden: Verteidigungsring Stufe 2 von 10 (8 Lichtlanzen), Verteidigungswert 3.200",
            "Kosten",
            "rechtzeitig",
            "Bauen",
        ] {
            assert!(text.contains(fact), "{fact} in {text}");
        }
        assert!(text.contains("zu spät") || !text.contains("Kathedralschiff"));
        let nox = round.world.universe.by_handle(LEA, "nox").unwrap();
        assert_eq!(
            fleet_of(act(&round, "abwehr:nox", RING, "")),
            FleetCommand::RaiseRing {
                player: LEA,
                world: nox
            }
        );
        assert!(matches!(
            fleet_of(act(&round, "abwehr:nox", ORDER, "aj:3")),
            FleetCommand::OrderShips { count: 3, .. }
        ));
        assert!(matches!(act(&round, "abwehr:xyz", RING, ""), Some(Err(_))));
        let calm = shown(&round, "abwehr:aur");
        assert!(
            calm.contains("Kein Angriff auf Aurelia bekannt") && calm.contains("kein Angriff in Sicht"),
            "{calm}"
        );
        assert!(calm.contains("Heimatflotte Aurelia: 34 Schiffe"));
        assert_eq!(
            view(
                Viewer {
                    round: &round,
                    seat: LEA
                },
                "abwehr:xyz",
                None
            ),
            None
        );
    }

    #[test]
    fn a_slow_ring_comes_too_late() {
        let mut round = round(true);
        round
            .settings
            .change(Param::FleetsRingBuildMs, 86_400_000, GameMs(0), true)
            .unwrap();
        assert!(shown(&round, "abwehr:nox").contains("zu spät"));
    }

    #[test]
    fn the_band_names_the_attack_and_reports_the_battles() {
        let mut round = round(true);
        let found = notices(&round, LEA);
        let attack = found
            .iter()
            .find(|notice| notice.title == "Feindflotte greift Nox an")
            .unwrap();
        assert!(attack.decision && attack.urgent);
        assert_eq!(attack.window.as_deref(), Some("abwehr:nox"));
        assert!(attack.stake.contains("Verteidigung bauen") && attack.stake.contains("24 Schiffe"));
        assert_eq!(attack.deadline, Some(GameMs(5 * 3_600_000)));
        let settings = Settings::defaults();
        round.world.advance(&settings, GameMs(12 * 3_600_000));
        round.clock.frozen = Some(GameMs(12 * 3_600_000));
        let found = notices(&round, LEA);
        assert!(!found.iter().any(|notice| notice.decision));
        let report = found
            .iter()
            .find(|notice| notice.title.starts_with("Schlacht bei Nox"))
            .unwrap();
        assert_eq!(report.sheet, Sheet::Reports);
        let theirs = notices(&round, PlayerId(2));
        assert!(theirs.iter().any(|notice| notice.title.starts_with("Schlacht bei Nox")));
        for (outcome, ours) in [
            (Outcome::AttackerWon, true),
            (Outcome::AttackerWon, false),
            (Outcome::DefenderHeld, true),
            (Outcome::Undecided, true),
        ] {
            let mut copy = round.clone();
            for list in copy.world.navy.reports.values_mut() {
                for entry in list.iter_mut() {
                    entry.outcome = outcome;
                    entry.attacker = if ours { LEA } else { PlayerId(2) };
                }
            }
            assert!(notices(&copy, LEA).iter().any(|notice| notice.sheet == Sheet::Reports));
        }
        assert_eq!(outcome_label(Outcome::Undecided), "unentschieden");
        assert!(matches!(
            round
                .world
                .apply(
                    &settings,
                    GameMs(6 * 3_600_000),
                    &Command::Join { name: "X".to_owned() }
                )
                .unwrap()[0]
                .kind,
            EventKind::Joined { .. }
        ));
    }

    #[test]
    fn numbers_and_names() {
        assert_eq!(hours(1), 1);
        assert_eq!(hours(3_600_000), 1);
        assert_eq!(hours(3_600_001), 2);
        assert_eq!(change_label(3, Part::Lance), "+3 Lichtlanzen");
        assert_eq!(change_label(-1, Part::Wing), "−1 Flügel");
        for part in Part::ALL {
            assert_ne!(plural(*part), "");
        }
        assert_eq!(compare("Schild", 0, 0).text, "Schild 0 → 0 (gleich)");
        assert_eq!(compare("Schild", 0, 5).text, "Schild 0 → 5 (neu)");
        assert_eq!(compare("Tempo", 200, 150).text, "Tempo 200 → 150 (−25 %)");
        assert!(compare("Tempo", 200, 150).warn);
        assert_eq!(compare("Tempo", 100, 150).text, "Tempo 100 → 150 (+50 %)");
        assert_eq!(outcome_label(Outcome::AttackerWon), "Sieg");
        assert_eq!(outcome_label(Outcome::DefenderHeld), "Niederlage");
    }
}
