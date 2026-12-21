//! The windows of scouting and espionage (okf/features/intel.md): a report
//! (`report:<id>`), the window „Aufklärung“ with the Abwehr, the star chart
//! and the probes underway (`aufklaerung`), the trace map (`spuren`), the
//! part of the map's selection for systems and foreign worlds, and the
//! notices of reports for the sheet. The texts are German; the frontend only
//! draws them.

use laravel::time::{RoundMode, SignedDuration, Span, SpanRelativeTo, SpanRound, Unit};
use polis_core::chart::{ChartObject, Kind};
use polis_core::intel::border;
use polis_core::intel::{
    self, Category, Finding, Freshness, Guard, IntelCommand, Report, Sight, TRACES, Target, TraceState,
};
use polis_core::research;
use polis_core::universe::{Facility, Good};
use polis_core::{Command, GameMs, Param, Place, PlayerId, SystemRef, World};
use serde_json::{Value, json};

use super::universe::{Button, Line, Section, grouped};
use super::{Action, Viewer};
use crate::game::Round;
use crate::game::notices::{self, Notice, Sheet};

/// The window keys of scouting; `auswahl` only for the actions of the
/// selection, whose view belongs to the map.
pub const KEYS: &[&str] = &[REPORT, OVERVIEW, TRACE_MAP, crate::game::map::SELECTION];

/// A report: `report:<id>`.
const REPORT: &str = "report:";
/// The window „Aufklärung“.
const OVERVIEW: &str = "aufklaerung";
/// The trace map.
const TRACE_MAP: &str = "spuren";
/// Explore a system (`data-a` = `g:s`), as in the study.
pub const EXPLORE: &str = "sysscout";
/// Spy on a world (`data-a` = `g:s:p`).
pub const SPY: &str = "spy";
/// Steal the star chart of a world's owner (`data-a` = `g:s:p`).
pub const STEAL: &str = "chartsteal";
/// Set the Abwehr (`data-a` = `off`, `watch`, `deceive`).
pub const GUARD: &str = "guard";
/// Give the star chart to a realm (`data-a` = its seat).
pub const GIVE: &str = "chartgive";
/// Share a trace into the trace map (`data-a` = its id), as in the study.
pub const SHARE: &str = "spshare";

/// The German name, text and hint of each field of the trace map, as in the
/// study.
const TRACE_TEXTS: &[(&str, &str, &str, &str)] = &[
    (
        "signal1",
        "Das erste Signal",
        "Ein Signal von weit jenseits des Bekannten. Es wiederholt sich alle paar Minuten. Kein Antrieb reicht bis dorthin.",
        "",
    ),
    (
        "sonde",
        "Die Sonde im Eis",
        "Die Sonde unter dem Eis sendet im selben Takt wie das erste Signal. Sie wurde ausgeschickt, um etwas zu suchen, nicht um zu warnen.",
        "Irgendwo liegt eine Sonde im Eis. Erkunde Systeme, um sie zu finden.",
    ),
    (
        "ring",
        "Die Ringwelt",
        "In den Hallen des Rings steht eine Karte des Himmels, wie er am Ende aussieht: ohne Sterne. Ein Punkt darauf leuchtet noch.",
        "Ein fremder Ring liegt in einem fernen System. Erkunde Systeme, um ihn zu finden.",
    ),
    (
        "glut",
        "Die Alte Glut",
        "Die Erbauer der Sphären haben ihre Sterne nicht aus Gier eingeschlossen. Sie wollten Zeit gewinnen, um einen Ort zu erreichen.",
        "Die Baupläne aus der Alten Glut enthalten mehr als Technik. Erkunde Systeme, um sie zu finden.",
    ),
    (
        "schlund",
        "Inschrift am Schlund",
        "Am Schwarzen Loch steht eine Inschrift: „Zwei rufen. Nur einer ist da.“",
        "Erkunde Systeme, um die Inschrift zu finden.",
    ),
    (
        "asche",
        "Stimmen in der Aschenkrone",
        "Funksprüche einer untergegangenen Flotte. Sie flog auf ein Signal zu und kam nicht an.",
        "Erkunde Systeme, um die Stimmen zu finden.",
    ),
    (
        "nyx",
        "Fund in der Ferne",
        "In einem fernen System liegt etwas, ohne das eine Verbindung offen bleibt.",
        "Erkunde Systeme, um den Fund zu machen.",
    ),
    (
        "volk",
        "Lied der Glutgeborenen",
        "Die Glutgeborenen singen von denen, die vor ihnen in den Stollen lebten. Sie gingen fort, „als das zweite Rufen begann“.",
        "Erkunde Systeme, um das Lied zu hören.",
    ),
    (
        "signal2",
        "Das zweite Signal",
        "Ein zweites Signal, näher und lauter. Es benutzt dieselben Worte wie das erste. Es kommt auf uns zu.",
        "",
    ),
    (
        "luege",
        "Eines der Signale lügt",
        "Das zweite Signal ahmt das erste nach. Es lockt an, wer das Auge sucht. Was antwortet, wird gefunden.",
        "",
    ),
    (
        "macht",
        "Die Macht sucht auch",
        "Die Macht von außen sucht das Auge selbst, seit Zeitaltern. Sie kann es nie erreichen. Sie sammelt Wissen nur mit Gewalt.",
        "",
    ),
    (
        "sphaere",
        "Die unsichtbare Sphäre",
        "Der Ort des ersten Signals liegt hinter einer Sphäre, die man nicht sieht. Der Eingang zeigt sich nur, solange noch Sterne leuchten.",
        "",
    ),
    (
        "auge",
        "Das Auge des Universums",
        "Alle Spuren laufen hier zusammen. Niemand trägt das allein zusammen.",
        "",
    ),
];

fn trace_text(id: &str) -> (&'static str, &'static str, &'static str) {
    TRACE_TEXTS
        .iter()
        .find(|(key, ..)| *key == id)
        .map_or(("Unbekannte Spur", "", ""), |(_, name, text, hint)| {
            (*name, *text, *hint)
        })
}

fn button(label: impl Into<String>, name: &str, argument: impl Into<String>, enabled: bool) -> Button {
    Button {
        label: label.into(),
        name: name.to_owned(),
        argument: argument.into(),
        enabled,
        amount: None,
    }
}

fn line(text: impl Into<String>) -> Line {
    Line {
        text: text.into(),
        ..Line::default()
    }
}

fn section(heading: &str, lines: Vec<Line>) -> Section {
    Section {
        heading: heading.to_owned(),
        lines,
    }
}

/// A span of game time as hours and minutes: „01:05“.
#[must_use]
pub fn clock_label(millis: i64) -> String {
    let hour = SignedDuration::from_hours(1).as_millis();
    let minute = SignedDuration::from_mins(1).as_millis();
    let millis = i128::from(millis.max(0));
    format!("{:02}:{:02}", millis / hour, millis % hour / minute)
}

fn freshness_label(freshness: Freshness) -> &'static str {
    match freshness {
        Freshness::Fresh => "frisch",
        Freshness::Ageing => "altert",
        Freshness::Stale => "veraltet",
    }
}

/// „◆ Bestand · ■ Ausbau frisch · ▲ Flotte altert“ for a report `elapsed` ms old.
fn knowledge_line(round: &Round, world: &World, seat: PlayerId, elapsed: i64) -> String {
    let settings = &round.settings;
    let moment = world.settled;
    // A spymaster who works less lets reports age faster (§87).
    let pace = polis_core::politics::aging_pace(world, settings, moment, seat);
    let elapsed = elapsed.saturating_mul(pace) / polis_core::universe::PER_MILLE;
    Category::ALL
        .iter()
        .map(|category| {
            let state = freshness_label(category.freshness(settings, moment, elapsed));
            match category {
                Category::Lasting => "◆ Bestand".to_owned(),
                Category::Slow => format!("■ Ausbau {state}"),
                Category::Fleeting => format!("▲ Flotte und Lager {state}"),
            }
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

fn world_name(world: &World, place: Place) -> String {
    world
        .universe
        .planets
        .get(&place)
        .map_or_else(|| place.to_string(), |planet| planet.name.clone())
}

fn target_name(world: &World, target: Target) -> String {
    match target {
        Target::System(system) => format!("System {system}"),
        Target::World(place) | Target::Chart(place) => world_name(world, place),
    }
}

/// The title of a report, as in the sheet.
fn report_title(round: &Round, world: &World, report: &Report) -> String {
    match &report.finding {
        Finding::Explored { system, .. } => format!("System {system} erkundet"),
        Finding::Spied { world: place, .. } => format!("Auspex-Bericht {}", world_name(world, *place)),
        Finding::ChartStolen { holder, .. } => format!("Sternkarte von {} erbeutet", round.name_of(*holder)),
        Finding::Lost { target } => format!("Spähschädel nach {} verloren", target_name(world, *target)),
        Finding::Caught {
            world: place, intruder, ..
        } => {
            format!(
                "Abwehr: {}-Späher an {}",
                round.name_of(*intruder),
                world_name(world, *place)
            )
        }
    }
}

fn report_stake(round: &Round, report: &Report) -> String {
    match &report.finding {
        Finding::Explored { settled, traces, .. } => {
            let mut text = match settled.len() {
                0 => "Keine besetzten Welten.".to_owned(),
                1 => "1 besetzte Welt.".to_owned(),
                count => format!("{count} besetzte Welten."),
            };
            if !traces.is_empty() {
                text.push_str(" Eine Spur gefunden.");
            }
            text
        }
        Finding::Spied { .. } => "Rohstoffe, Bauten, Flotte und Verteidigung.".to_owned(),
        Finding::ChartStolen { systems, .. } => format!("{systems} neue Systeme auf deiner Karte."),
        Finding::Lost { .. } => "Er kehrte nicht zurück.".to_owned(),
        Finding::Caught { deceived, intruder, .. } => {
            if *deceived {
                format!(
                    "Der Späher wurde abgefangen und trägt einen falschen Bericht zu {}.",
                    round.name_of(*intruder)
                )
            } else {
                "Der Späher wurde abgefangen.".to_owned()
            }
        }
    }
}

fn report_category(report: &Report) -> &'static str {
    match report.finding {
        Finding::Caught { .. } => "Kampf",
        _ => "Auspex",
    }
}

fn capital_name(world: &World, seat: PlayerId) -> String {
    world
        .players
        .get(&seat)
        .and_then(|player| player.capital)
        .map_or_else(|| "deiner Hauptwelt".to_owned(), |place| world_name(world, place))
}

fn flight_from_capital(world: &World, round: &Round, seat: PlayerId, system: SystemRef) -> Option<i64> {
    let capital = world.players.get(&seat)?.capital?;
    intel::flight_ms(world, &round.settings, world.settled, capital.system_ref(), system)
}

fn hours(millis: i64) -> i64 {
    let hour = i64::try_from(SignedDuration::from_hours(1).as_millis()).unwrap_or(i64::MAX);
    millis / hour.max(1)
}

/// Whom a world belongs to, as a realm knows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Holder {
    /// Not known.
    Unknown,
    /// Nobody holds it.
    Free,
    /// This realm.
    Realm(PlayerId),
}

impl From<Option<PlayerId>> for Holder {
    fn from(owner: Option<PlayerId>) -> Self {
        owner.map_or(Self::Free, Self::Realm)
    }
}

/// The owner of `place` as `seat` knows it: visible when the system is
/// sighted, else from the newest report.
fn known_holder(world: &World, seat: PlayerId, place: Place, moment: GameMs) -> Holder {
    let Some(planet) = world.universe.planets.get(&place) else {
        return Holder::Unknown;
    };
    if intel::sight(world, seat, place.system_ref(), moment).sees_owners() {
        return planet.owner.into();
    }
    world
        .intel
        .latest_on(seat, place)
        .map_or(Holder::Unknown, |report| match report.finding {
            Finding::Spied { holder, .. } => holder.into(),
            _ => Holder::Unknown,
        })
}

fn holder_label(round: &Round, holder: Holder) -> String {
    match holder {
        Holder::Realm(seat) => round.name_of(seat),
        Holder::Free => "Frei, kein Besitzer".to_owned(),
        Holder::Unknown => "Besitzer unbekannt".to_owned(),
    }
}

/// The part of the map's selection for a system or a foreign world.
#[must_use]
pub fn selection(viewer: Viewer<'_>, object: &ChartObject) -> Option<Value> {
    match object.kind {
        Kind::System => system_part(viewer, object.path.parse().ok()?),
        Kind::Planet => world_part(viewer, object.path.parse().ok()?),
        Kind::Mark(ref art) if art == border::ART && object.path == border::PATH => border_part(viewer),
        _ => None,
    }
}

/// The selection of the border of the known: what the next level of
/// Astronomie shows, its price and its duration.
fn border_part(viewer: Viewer<'_>) -> Option<Value> {
    let round = viewer.round;
    let world = round.world_now();
    let moment = world.settled;
    let system = border::nearest_unknown(&world, viewer.seat)?;
    let level = research::astronomy(&world, viewer.seat);
    let mut lines = vec![format!(
        "Hinter System {system} liegt der Nebel. Was dort ist, zeigt erst die Astronomie."
    )];
    match research::astronomy_stage(&round.settings, moment, level + 1) {
        Some(next) => {
            lines.push(format!(
                "Astronomie {} zeigt: {} ({})",
                next.level, next.reveals, next.name
            ));
            lines.push(format!(
                "Das kostet {} Adamant und {} Psikristall.",
                grouped(next.price.adamant),
                grouped(next.price.psikristall)
            ));
            lines.push(format!("Die Forschung dauert {}.", research_span(next.duration_ms)));
            if let Some(after) = research::astronomy_stage(&round.settings, moment, next.level + 1) {
                lines.push(format!(
                    "Danach Astronomie {} ({}): {}",
                    after.level,
                    after.name,
                    research_span(after.duration_ms)
                ));
            }
        }
        None => lines.push(format!("Astronomie {level} ist die höchste Stufe.")),
    }
    Some(json!({
        "title": "Grenze des Bekannten",
        "lines": lines,
        "actions": [{ "n": "open", "a": "astro", "label": "Astronomie öffnen" }],
    }))
}

/// A research time: whole days from two days on, else hours and minutes.
fn research_span(millis: i64) -> String {
    let rounding = SpanRound::new()
        .largest(Unit::Day)
        .smallest(Unit::Day)
        .mode(RoundMode::Trunc)
        .relative(SpanRelativeTo::days_are_24_hours());
    let days = Span::try_from(SignedDuration::from_millis(millis.max(0)))
        .and_then(|span| span.round(rounding))
        .map_or(0, |span| i64::from(span.get_days()));
    if days > 1 {
        format!("{days} Tage")
    } else {
        super::gates::span_label(millis)
    }
}

fn system_part(viewer: Viewer<'_>, system: SystemRef) -> Option<Value> {
    let round = viewer.round;
    let world = round.world_now();
    let moment = world.settled;
    let seat = viewer.seat;
    if !world.universe.systems.contains_key(&system) {
        return None;
    }
    let state = intel::sight(&world, seat, system, moment);
    let mut lines = vec![match state {
        Sight::Hidden => "Im Nebel. Du weißt nur, dass es hier einen Stern gibt.".to_owned(),
        Sight::Known => "Bekannt, aber du weißt nicht, wer hier siedelt.".to_owned(),
        Sight::Scouted(until) => format!(
            "Erkundet. Wer hier siedelt, siehst du {}.",
            notices::left_label(until.0 - moment.0)
        ),
        Sight::Full => "Sichtbar, weil du hier siedelst.".to_owned(),
    }];
    if state.sees_owners() {
        for (place, planet) in world.universe.planets.range(
            Place {
                galaxy: system.galaxy,
                system: system.system,
                position: 0,
            }..=Place {
                galaxy: system.galaxy,
                system: system.system,
                position: u32::MAX,
            },
        ) {
            if let Some(owner) = planet.owner.filter(|owner| *owner != seat) {
                let spied = world.intel.latest_on(seat, *place).is_some();
                lines.push(format!(
                    "{} ({}){}",
                    planet.name,
                    round.name_of(owner),
                    if spied { "" } else { " · noch nicht ausgespäht" }
                ));
            }
        }
    }
    let mut actions = Vec::new();
    if state != Sight::Full {
        let underway = world.intel.underway(seat, Target::System(system)).is_some();
        let flight = flight_from_capital(&world, round, seat, system).unwrap_or_default();
        lines.push(if underway {
            "Ein Spähschädel ist unterwegs.".to_owned()
        } else {
            format!(
                "1 Spähschädel von {} · Flug {} · zeigt {} h, wer hier siedelt",
                capital_name(&world, seat),
                clock_label(flight),
                hours(round.value(Param::IntelSightingMs))
            )
        });
        let label = if state == Sight::Hidden {
            "Erkunden"
        } else {
            "Erneut erkunden"
        };
        actions.push(json!({ "n": EXPLORE, "a": system.to_string(), "label": label, "enabled": !underway }));
    }
    lines.push("Danach: einzelne Welten ausspähen, dann angreifen.".to_owned());
    Some(json!({ "title": "Aufklärung", "lines": lines, "actions": actions }))
}

fn world_part(viewer: Viewer<'_>, place: Place) -> Option<Value> {
    let round = viewer.round;
    let world = round.world_now();
    let moment = world.settled;
    let seat = viewer.seat;
    let planet = world.universe.planets.get(&place)?;
    if planet.owner == Some(seat) {
        return None;
    }
    let holder = known_holder(&world, seat, place, moment);
    let mut lines = vec![holder_label(round, holder)];
    let latest = world.intel.latest_on(seat, place);
    lines.push(latest.map_or_else(
        || "Kein Bericht".to_owned(),
        |report| {
            let elapsed = moment.0 - report.taken.0;
            format!(
                "Bericht {} · {}",
                notices::ago_label(elapsed),
                knowledge_line(round, &world, seat, elapsed)
            )
        },
    ));
    let in_fog = intel::sight(&world, seat, place.system_ref(), moment) == Sight::Hidden;
    let underway = world.intel.underway(seat, Target::World(place)).is_some();
    let flight = flight_from_capital(&world, round, seat, place.system_ref()).unwrap_or_default();
    lines.push(if in_fog {
        "Das System liegt im Nebel. Erkunde es zuerst.".to_owned()
    } else if underway {
        "Ein Spähschädel ist unterwegs.".to_owned()
    } else {
        format!(
            "1 Spähschädel von {} · Flug {} · zeigt Rohstoffe, Flotte, Verteidigung",
            capital_name(&world, seat),
            clock_label(flight)
        )
    });
    let mut actions =
        vec![json!({ "n": SPY, "a": place.to_string(), "label": "Ausspähen", "enabled": !in_fog && !underway })];
    if let Holder::Realm(_) = holder {
        actions.push(json!({ "n": STEAL, "a": place.to_string(), "label": "Sternkarte stehlen", "enabled": !in_fog }));
    }
    if let Some(report) = latest {
        actions.push(
            json!({ "n": "open", "a": format!("{REPORT}{}", report.id), "label": "Bericht öffnen", "enabled": true }),
        );
    }
    Some(json!({ "title": "Aufklärung", "lines": lines, "actions": actions }))
}

/// The view of a window of scouting.
#[must_use]
pub fn view(viewer: Viewer<'_>, window_key: &str, _argument: Option<&str>) -> Option<Value> {
    if let Some(id) = window_key.strip_prefix(REPORT) {
        return report_view(viewer, id.parse().ok()?);
    }
    match window_key {
        OVERVIEW => Some(overview(viewer)),
        TRACE_MAP => Some(trace_map(viewer)),
        _ => None,
    }
}

fn goods_lines(stock: &std::collections::BTreeMap<Good, i64>) -> Vec<Line> {
    if stock.is_empty() {
        return vec![line("Keine Vorräte gesehen")];
    }
    stock
        .iter()
        .map(|(good, amount)| line(format!("{} {}", good.label(), grouped(*amount))))
        .collect()
}

fn facility_lines(facilities: &std::collections::BTreeMap<Facility, i64>) -> Vec<Line> {
    if facilities.is_empty() {
        return vec![line("Keine Bauten gesehen")];
    }
    facilities
        .iter()
        .map(|(facility, level)| line(format!("{} Stufe {level}", facility.label())))
        .collect()
}

fn report_view(viewer: Viewer<'_>, id: u64) -> Option<Value> {
    let round = viewer.round;
    let world = round.world_now();
    let report = world.intel.report(viewer.seat, id)?;
    let elapsed = world.settled.0 - report.taken.0;
    let mut sections = Vec::new();
    let head = format!(
        "{} · Alter: {}",
        report_stake(round, report),
        notices::ago_label(elapsed)
    );
    match &report.finding {
        Finding::Spied {
            world: place,
            holder,
            stock,
            facilities,
            workshops,
            ..
        } => {
            sections.push(section(
                "BERICHT",
                vec![
                    line(format!(
                        "Auspex-Bericht über {} [{place}], {}. Alter: {}.",
                        world_name(&world, *place),
                        holder_label(round, (*holder).into()),
                        notices::ago_label(elapsed)
                    )),
                    line(knowledge_line(round, &world, viewer.seat, elapsed)),
                ],
            ));
            sections.push(section("ROHSTOFFE", goods_lines(stock)));
            let mut built = facility_lines(facilities);
            built.push(line(format!("{workshops} Werkstätten")));
            sections.push(section("BAUTEN", built));
            sections.push(section("FLOTTE", vec![line("Keine Schiffe gesehen")]));
            sections.push(section("VERTEIDIGUNG", vec![line("Keine Verteidigung gesehen")]));
            sections.push(section(
                "WAS KANN ICH DAMIT TUN?",
                vec![Line {
                    text: "Mit dem Bericht greifst du nicht blind an.".to_owned(),
                    buttons: vec![
                        button("Angreifen", "open", format!("angriff:{place}"), true),
                        button("Erneut ausspähen", SPY, place.to_string(), true),
                    ],
                    ..Line::default()
                }],
            ));
        }
        Finding::Explored {
            system,
            settled,
            traces,
        } => {
            let mut lines = vec![line(head)];
            lines.extend(settled.iter().map(|(place, owner)| Line {
                text: format!("{} ({})", world_name(&world, *place), round.name_of(*owner)),
                buttons: vec![button("Ausspähen", SPY, place.to_string(), *owner != viewer.seat)],
                ..Line::default()
            }));
            lines.extend(traces.iter().map(|trace| Line {
                text: format!("Spur gefunden: {}", trace_text(trace).0),
                buttons: vec![button("Spurenkarte", "open", TRACE_MAP, true)],
                ..Line::default()
            }));
            sections.push(section(&format!("SYSTEM {system}"), lines));
        }
        Finding::Caught { deceived, .. } => {
            let mut lines = vec![line(head)];
            if !deceived {
                lines.push(line(
                    "Stellst du die Abwehr auf Täuschen, trägt er einen falschen Bericht heim.",
                ));
            }
            lines.push(Line {
                text: "Abwehr".to_owned(),
                buttons: vec![button("Aufklärung öffnen", "open", OVERVIEW, true)],
                ..Line::default()
            });
            sections.push(section("ABWEHR", lines));
        }
        Finding::ChartStolen { .. } | Finding::Lost { .. } => sections.push(section("BERICHT", vec![line(head)])),
    }
    Some(json!({ "title": report_title(round, &world, report), "sections": sections }))
}

fn guard_label(guard: Guard) -> &'static str {
    match guard {
        Guard::Off => "Aus",
        Guard::Watch => "Wachen",
        Guard::Deceive => "Täuschen",
    }
}

fn guard_code(guard: Guard) -> &'static str {
    match guard {
        Guard::Off => "off",
        Guard::Watch => "watch",
        Guard::Deceive => "deceive",
    }
}

const GUARDS: &[Guard] = &[Guard::Off, Guard::Watch, Guard::Deceive];

/// The realms `seat` has met: owners in its reports.
fn realms_met(world: &World, seat: PlayerId) -> Vec<PlayerId> {
    let mut seats: Vec<PlayerId> = world
        .intel
        .reports_of(seat)
        .flat_map(|report| match &report.finding {
            Finding::Explored { settled, .. } => settled.iter().map(|(_, owner)| *owner).collect(),
            Finding::Spied { holder, .. } => holder.iter().copied().collect(),
            Finding::ChartStolen { holder, .. } => vec![*holder],
            Finding::Caught { intruder, .. } => vec![*intruder],
            Finding::Lost { .. } => Vec::new(),
        })
        .filter(|other| *other != seat)
        .collect();
    seats.sort_unstable();
    seats.dedup();
    seats
}

fn overview(viewer: Viewer<'_>) -> Value {
    let round = viewer.round;
    let world = round.world_now();
    let seat = viewer.seat;
    let guard = world.intel.guard_of(seat);
    let chance = round.value(Param::IntelGuardCatchPermille);
    let cost = round.price(&world, seat, Param::IntelGuardCostAdamant);
    let mut sections = vec![section(
        "ABWEHR",
        vec![
            line(format!(
                "Abwehr: {}. Sie fängt {} ‰ der fremden Späher an deinen Welten.",
                guard_label(guard),
                chance
            )),
            Line {
                text: "Wachen fängt Späher. Täuschen lässt sie mit einem falschen Bericht ziehen.".to_owned(),
                note: Some(format!("Umstellen kostet {} Adamant.", grouped(cost))),
                warn: false,
                buttons: GUARDS
                    .iter()
                    .map(|choice| button(guard_label(*choice), GUARD, guard_code(*choice), *choice != guard))
                    .collect(),
            },
        ],
    )];
    let known = world
        .universe
        .knowledge
        .get(&seat)
        .map_or(0, std::collections::BTreeSet::len);
    let mut chart = vec![line(format!("Deine Sternkarte zeigt {known} Systeme."))];
    chart.extend(realms_met(&world, seat).into_iter().map(|other| Line {
        text: round.name_of(other),
        note: Some("Er sieht danach alle Systeme, die du kennst.".to_owned()),
        warn: false,
        buttons: vec![button("Sternkarte geben", GIVE, other.0.to_string(), true)],
    }));
    sections.push(section("STERNKARTE", chart));
    let moment = world.settled;
    let mut underway: Vec<Line> = world
        .intel
        .probes_of(seat)
        .map(|probe| {
            line(format!(
                "Spähschädel nach {}, Ankunft {}",
                target_name(&world, probe.target),
                notices::left_label(probe.arrives.0 - moment.0)
            ))
        })
        .collect();
    if underway.is_empty() {
        underway.push(line("Kein Spähschädel unterwegs."));
    }
    sections.push(section("UNTERWEGS", underway));
    let reports: Vec<Line> = world
        .intel
        .reports_of(seat)
        .map(|report| Line {
            text: report_title(round, &world, report),
            note: Some(notices::ago_label(moment.0 - report.taken.0)),
            warn: false,
            buttons: vec![button("Öffnen", "open", format!("{REPORT}{}", report.id), true)],
        })
        .collect();
    sections.push(section("BERICHTE", reports));
    json!({ "title": "Aufklärung", "sections": sections })
}

fn trace_map(viewer: Viewer<'_>) -> Value {
    let round = viewer.round;
    let world = round.world_now();
    let seat = viewer.seat;
    let traces = &world.intel.traces;
    let fields: Vec<Value> = TRACES
        .iter()
        .map(|field| {
            let state = traces.state(seat, field.id);
            let (name, text, hint) = trace_text(field.id);
            let conclusion = !field.needs.is_empty();
            let subline = match state {
                TraceState::Open if conclusion => "Schluss · für alle".to_owned(),
                TraceState::Open => traces.shared.get(field.id).map_or_else(String::new, |sharer| {
                    if *sharer == seat {
                        "von dir · eingetragen".to_owned()
                    } else {
                        format!("von {}", round.name_of(*sharer))
                    }
                }),
                TraceState::Mine if conclusion => "Schluss · nur du".to_owned(),
                TraceState::Mine => "von dir · nicht eingetragen".to_owned(),
                TraceState::Held(holder) => format!("{} hält es zurück", round.name_of(holder)),
                TraceState::Missing if conclusion => "Schluss fehlt".to_owned(),
                TraceState::Missing => "noch niemand".to_owned(),
            };
            let shown_name = if state == TraceState::Missing && !conclusion {
                "? ? ?"
            } else {
                name
            };
            let needs: Vec<Value> = field
                .needs
                .iter()
                .map(|need| json!({ "name": trace_text(need).0, "known": traces.state(seat, need).known() }))
                .collect();
            json!({
                "id": field.id,
                "name": shown_name,
                "state": state_code(state),
                "sub": subline,
                "text": if state.known() || matches!(state, TraceState::Held(_)) { text } else { "" },
                "hint": if state.known() { "" } else { hint },
                "needs": needs,
                "share": state == TraceState::Mine && !conclusion,
            })
        })
        .collect();
    let renown = world.intel.renown.get(&seat).copied().unwrap_or_default();
    let reward = round.value(Param::SpurenShareRenown);
    json!({
        "title": "Spurenkarte",
        "appeared": traces.appeared.is_some(),
        "intro": format!(
            "Hier sammeln alle Spieler, was sie über das Auge herausfinden. Trägst du eine Spur ein, sehen sie alle, und jeder weiß, dass du sie hattest. Niemand findet alles allein. {} von {} Feldern sind dir bekannt.",
            traces.known_count(seat),
            TRACES.len()
        ),
        "reward": format!("Jede eingetragene Spur bringt {reward} Ansehen. Dein Ansehen: {renown}."),
        "fields": fields,
    })
}

fn state_code(state: TraceState) -> &'static str {
    match state {
        TraceState::Open => "offen",
        TraceState::Mine => "mein",
        TraceState::Held(_) => "fremd",
        TraceState::Missing => "fehlt",
    }
}

fn parse_target(argument: &str, make: fn(Place) -> Target) -> Result<Target, String> {
    argument.parse::<Place>().map(make).map_err(|error| error.to_string())
}

/// The command of an action of scouting.
#[must_use]
pub fn action(viewer: Viewer<'_>, action: Action<'_>) -> Option<Result<Command, String>> {
    let player = viewer.seat;
    let send =
        |target: Result<Target, String>| target.map(|target| Command::Intel(IntelCommand::Send { player, target }));
    Some(match action.name {
        EXPLORE => send(
            action
                .argument
                .parse::<SystemRef>()
                .map(Target::System)
                .map_err(|error| error.to_string()),
        ),
        SPY => send(parse_target(action.argument, Target::World)),
        STEAL => send(parse_target(action.argument, Target::Chart)),
        GUARD => GUARDS
            .iter()
            .find(|guard| guard_code(**guard) == action.argument)
            .map(|guard| Command::Intel(IntelCommand::Guard { player, guard: *guard }))
            .ok_or_else(|| format!("Unbekannte Abwehr: {}", action.argument)),
        GIVE => action
            .argument
            .parse::<u32>()
            .map(|receiver| {
                Command::Intel(IntelCommand::GiveChart {
                    player,
                    receiver: PlayerId(receiver),
                })
            })
            .map_err(|error| error.to_string()),
        SHARE => Ok(Command::Intel(IntelCommand::ShareTrace {
            player,
            trace: action.argument.to_owned(),
        })),
        _ => return None,
    })
}

/// The notices of scouting: every report in the sheet „Berichte“, the probes
/// underway on the time line, and the first signal.
#[must_use]
pub fn notices(round: &Round, seat: PlayerId) -> Vec<Notice> {
    let world = round.world_now();
    let mut found: Vec<Notice> = world
        .intel
        .reports_of(seat)
        .map(|report| Notice {
            key: format!("bericht:{}", report.id),
            sheet: Sheet::Reports,
            decision: false,
            urgent: false,
            title: report_title(round, &world, report),
            stake: report_stake(round, report),
            deadline: None,
            happened: Some(report.taken),
            window: Some(format!("{REPORT}{}", report.id)),
            category: Some(report_category(report).to_owned()),
            button: Some("Bericht lesen".to_owned()),
            ..Notice::default()
        })
        .collect();
    found.extend(world.intel.probes_of(seat).map(|probe| Notice {
        key: format!("spaeher:{}", probe.id),
        sheet: Sheet::Timeline,
        decision: false,
        urgent: false,
        title: format!("Spähschädel nach {}", target_name(&world, probe.target)),
        stake: "Ankunft, dann liegt ein Bericht vor.".to_owned(),
        deadline: Some(probe.arrives),
        happened: None,
        window: Some(OVERVIEW.to_owned()),
        category: Some("Aufklärung".to_owned()),
        ..Notice::default()
    }));
    if let Some(appeared) = world.intel.traces.appeared {
        found.push(Notice {
            key: "spuren:signal".to_owned(),
            sheet: Sheet::Universe,
            decision: false,
            urgent: false,
            title: "Ein Signal vom Rand des Bekannten".to_owned(),
            stake: "Hinweise darauf liegen im ganzen Universum. Die Spurenkarte sammelt sie.".to_owned(),
            deadline: None,
            happened: Some(appeared),
            window: Some(TRACE_MAP.to_owned()),
            category: Some("Spuren".to_owned()),
            button: Some("Spurenkarte öffnen".to_owned()),
            ..Notice::default()
        });
    }
    found
}

#[cfg(test)]
mod tests {
    use polis_core::Settings;
    use polis_core::intel::Guard;

    use super::*;
    use crate::game::seeds::intel::{data, situation};

    fn round(scenario: &str) -> Round {
        let mut round = Round::for_tests();
        round.clock.frozen = Some(GameMs(0));
        for name in ["Lea", "Kaltmark"] {
            round
                .world
                .apply(
                    &Settings::defaults(),
                    GameMs(0),
                    &Command::Join { name: name.to_owned() },
                )
                .unwrap();
        }
        situation(&mut round.world, scenario, &data().unwrap(), PlayerId(2)).unwrap();
        round
    }

    fn viewer(round: &Round) -> Viewer<'_> {
        Viewer {
            round,
            seat: PlayerId(1),
        }
    }

    fn text(value: &Value) -> String {
        value.to_string()
    }

    fn object(kind: Kind, path: &str) -> ChartObject {
        ChartObject {
            kind,
            path: path.to_owned(),
            parent: None,
            pos_x: 0,
            pos_y: 0,
            radius: 0,
            extent: 0,
            orbit: 0,
            angle_step: 0,
            name: String::new(),
            owned: false,
            known: true,
        }
    }

    #[test]
    fn the_border_shows_the_next_level_of_astronomy() {
        let mut round = round("grenze-des-bekannten");
        let mark = object(Kind::Mark(border::ART.to_owned()), border::PATH);
        let shown = text(&selection(viewer(&round), &mark).unwrap());
        let next = research::astronomy_stage(&round.settings, GameMs(0), 1).unwrap();
        let after = research::astronomy_stage(&round.settings, GameMs(0), 2).unwrap();
        let system = border::nearest_unknown(&round.world, PlayerId(1)).unwrap();
        for fact in [
            format!("Hinter System {system} liegt der Nebel"),
            format!("Astronomie 1 zeigt: {} ({})", next.reveals, next.name),
            format!(
                "Das kostet {} Adamant und {} Psikristall.",
                grouped(next.price.adamant),
                grouped(next.price.psikristall)
            ),
            format!("Die Forschung dauert {}.", research_span(next.duration_ms)),
            format!(
                "Danach Astronomie 2 ({}): {}",
                after.name,
                research_span(after.duration_ms)
            ),
            "Grenze des Bekannten".to_owned(),
            r#"{"n":"open","a":"astro","label":"Astronomie öffnen"}"#.to_owned(),
        ] {
            assert!(shown.contains(&fact), "{fact} in {shown}");
        }
        let elsewhere = object(Kind::Mark(border::ART.to_owned()), "anderswo");
        assert_eq!(selection(viewer(&round), &elsewhere), None);
        let foreign = object(Kind::Mark("thing".to_owned()), border::PATH);
        assert_eq!(selection(viewer(&round), &foreign), None);
        round.world.research.realms.entry(PlayerId(1)).or_default().astronomy = research::deepest();
        let shown = text(&selection(viewer(&round), &mark).unwrap());
        assert!(
            shown.contains(&format!("Astronomie {} ist die höchste Stufe.", research::deepest())),
            "{shown}"
        );
        assert!(!shown.contains("kostet"), "{shown}");
    }

    #[test]
    fn research_times_read_in_days_from_two_days_on() {
        let hour = 3_600_000;
        assert_eq!(research_span(72 * hour + 5), "3 Tage");
        assert_eq!(research_span(48 * hour), "2 Tage");
        assert_eq!(research_span(47 * hour), "47 Std");
        assert_eq!(research_span(24 * hour), "24 Std");
        assert_eq!(research_span(hour + 30 * 60_000), "1 Std 30 Min");
    }

    #[test]
    fn a_foreign_world_offers_spying_with_the_age_of_the_report() {
        let round = round("ausspaehen");
        let part = selection(viewer(&round), &object(Kind::Planet, "1:29:7")).unwrap();
        let shown = text(&part);
        for fact in [
            "Bericht vor 2 h",
            "zeigt Rohstoffe",
            "Kaltmark",
            "Flug 0",
            "Ausspähen",
            "Sternkarte stehlen",
        ] {
            assert!(shown.contains(fact), "{fact} in {shown}");
        }
        let capital = round.world.players[&PlayerId(1)].capital.unwrap();
        assert!(selection(viewer(&round), &object(Kind::Planet, &capital.to_string())).is_none());
        assert!(selection(viewer(&round), &object(Kind::Galaxy, "1")).is_none());
        assert!(selection(viewer(&round), &object(Kind::Planet, "9:9:9")).is_none());
    }

    #[test]
    fn a_system_in_the_fog_offers_exploring() {
        let round = round("erkunden");
        let part = selection(viewer(&round), &object(Kind::System, "1:5")).unwrap();
        let shown = text(&part);
        for fact in [
            "Im Nebel",
            "Spähschädel",
            "Flug ",
            "wer hier siedelt",
            "ausspähen",
            "\"Erkunden\"",
        ] {
            assert!(shown.contains(fact), "{fact} in {shown}");
        }
        assert!(selection(viewer(&round), &object(Kind::System, "99:1")).is_none());
        let capital = round.world.players[&PlayerId(1)].capital.unwrap();
        let home = selection(viewer(&round), &object(Kind::System, &capital.system_ref().to_string())).unwrap();
        assert!(text(&home).contains("Sichtbar, weil du hier siedelst"));
        assert_eq!(home["actions"], json!([]));
    }

    #[test]
    fn the_report_names_stock_fleet_defence_and_attack() {
        let round = round("bericht-lesen");
        let shown = notices(&round, PlayerId(1));
        let report = shown
            .iter()
            .find(|notice| notice.title == "Auspex-Bericht Eisenfall")
            .unwrap();
        assert_eq!(report.sheet, Sheet::Reports);
        let key = report.window.clone().unwrap();
        let view = view(viewer(&round), &key, None).unwrap();
        let shown = text(&view);
        for fact in [
            "Adamant",
            "Flotte",
            "Verteidigung",
            "vor 2 h",
            "Angreifen",
            "angriff:1:29:7",
        ] {
            assert!(shown.contains(fact), "{fact} in {shown}");
        }
        let stranger = Viewer {
            round: &round,
            seat: PlayerId(2),
        };
        assert!(super::view(stranger, &key, None).is_none(), "a report is its owner's");
        assert!(super::view(viewer(&round), "report:x", None).is_none());
    }

    #[test]
    fn a_caught_spy_is_a_battle_report() {
        let round = round("schieber-berichte");
        let shown = notices(&round, PlayerId(1));
        let caught = shown
            .iter()
            .find(|notice| notice.category.as_deref() == Some("Kampf"))
            .unwrap();
        assert_eq!(caught.title, "Abwehr: Kaltmark-Späher an Nox");
        assert!(caught.stake.contains("abgefangen"));
        assert_eq!(caught.happened, Some(GameMs(-10_800_000)));
    }

    #[test]
    fn the_trace_map_shows_mine_held_and_the_reward() {
        let round = round("spur-eintragen");
        let view = view(viewer(&round), TRACE_MAP, None).unwrap();
        let shown = text(&view);
        for fact in [
            "2 von 13",
            "nicht eingetragen",
            "sehen sie alle",
            "Ansehen",
            "Kaltmark hält es zurück",
        ] {
            assert!(shown.contains(fact), "{fact} in {shown}");
        }
        let sonde = view["fields"]
            .as_array()
            .unwrap()
            .iter()
            .find(|field| field["id"] == "sonde")
            .unwrap();
        assert_eq!(sonde["share"], true);
        assert!(
            notices(&round, PlayerId(1))
                .iter()
                .any(|notice| notice.window.as_deref() == Some(TRACE_MAP))
        );
    }

    #[test]
    fn actions_become_commands() {
        let round = round("ausspaehen");
        let act = |name, argument| {
            action(
                viewer(&round),
                Action {
                    window: OVERVIEW,
                    name,
                    argument,
                },
            )
        };
        let player = PlayerId(1);
        let place: Place = "1:29:7".parse().unwrap();
        let sent = |target| Some(Ok(Command::Intel(IntelCommand::Send { player, target })));
        assert_eq!(act(SPY, "1:29:7"), sent(Target::World(place)));
        assert_eq!(act(STEAL, "1:29:7"), sent(Target::Chart(place)));
        assert_eq!(act(EXPLORE, "1:29"), sent(Target::System(place.system_ref())));
        assert!(matches!(act(EXPLORE, "x"), Some(Err(_))));
        assert!(matches!(act(SPY, "1:2"), Some(Err(_))));
        assert_eq!(
            act(GUARD, "deceive"),
            Some(Ok(Command::Intel(IntelCommand::Guard {
                player,
                guard: Guard::Deceive
            })))
        );
        assert!(matches!(act(GUARD, "x"), Some(Err(_))));
        assert_eq!(
            act(GIVE, "2"),
            Some(Ok(Command::Intel(IntelCommand::GiveChart {
                player,
                receiver: PlayerId(2)
            })))
        );
        assert!(matches!(act(GIVE, "x"), Some(Err(_))));
        assert_eq!(
            act(SHARE, "sonde"),
            Some(Ok(Command::Intel(IntelCommand::ShareTrace {
                player,
                trace: "sonde".to_owned()
            })))
        );
        assert_eq!(act("anderes", ""), None);
    }

    #[test]
    fn the_overview_shows_abwehr_chart_probes_and_reports() {
        let mut round = round("ausspaehen");
        let settings = round.settings.clone();
        let send = IntelCommand::Send {
            player: PlayerId(1),
            target: Target::System(SystemRef { galaxy: 2, system: 3 }),
        };
        round.world.apply(&settings, GameMs(0), &Command::Intel(send)).unwrap();
        let view = view(viewer(&round), OVERVIEW, None).unwrap();
        let shown = text(&view);
        for fact in [
            "Abwehr: Aus",
            "350 ‰",
            "Täuschen",
            "Sternkarte geben",
            "Spähschädel nach System 2:3",
            "Auspex-Bericht Eisenfall",
        ] {
            assert!(shown.contains(fact), "{fact} in {shown}");
        }
        assert!(
            notices(&round, PlayerId(1))
                .iter()
                .any(|notice| notice.sheet == Sheet::Timeline)
        );
        assert_eq!(clock_label(3_900_000), "01:05");
        assert_eq!(clock_label(-5), "00:00");
    }
}
