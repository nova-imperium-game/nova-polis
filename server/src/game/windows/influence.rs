//! The windows of influence (okf/features/influence.md): the table
//! „Einfluss und Korridore“ (`einfluss`) and the window of one system
//! (`einfluss:<g:s>`), and the part of a picked system in the window
//! `auswahl` of the map. Every decision names what it does to the shares
//! before it is taken.

use polis_core::chart::{ChartObject, Kind};
use polis_core::influence::{
    self, BeaconKind, Holder, InfluenceCommand, Level, Standing, changes_text, preview, price_text, standing,
};
use polis_core::universe::SystemRef;
use polis_core::{Command, GameMs, Param, PlayerId, World};
use serde_json::{Value, json};

use super::universe::{Button, Line, Section};
use super::{Action, Viewer};
use crate::game::Round;

/// The window keys of influence.
pub const KEYS: &[&str] = &[TABLE, SYSTEM, crate::game::map::SELECTION];

/// „Einfluss und Korridore“.
pub const TABLE: &str = "einfluss";
/// The window of one system: `einfluss:<g:s>`.
pub const SYSTEM: &str = "einfluss:";

/// Build a beacon (`data-a` = `<g:s>:<kind>`).
pub const BEACON: &str = "efbeacon";
/// Put an escort on a corridor (`data-a` = its number).
pub const ESCORT: &str = "tresc";

fn button(label: impl Into<String>, name: &str, argument: impl Into<String>, enabled: bool) -> Button {
    Button {
        label: label.into(),
        name: name.to_owned(),
        argument: argument.into(),
        enabled,
        amount: None,
    }
}

fn line(text: impl Into<String>, note: impl Into<String>) -> Line {
    let note = note.into();
    Line {
        text: text.into(),
        note: (!note.is_empty()).then_some(note),
        ..Line::default()
    }
}

fn section(heading: &str, lines: Vec<Line>) -> Section {
    Section {
        heading: heading.to_owned(),
        lines,
    }
}

struct Sight<'view> {
    world: std::sync::Arc<World>,
    round: &'view Round,
    seat: PlayerId,
    moment: GameMs,
}

impl Sight<'_> {
    fn value(&self, param: Param) -> i64 {
        self.round.settings.value(param, self.moment)
    }

    fn standing(&self, system: SystemRef) -> Standing {
        standing(&self.world, &self.round.settings, self.moment, self.seat, system)
    }

    fn holder_name(&self, holder: &Holder) -> String {
        match holder {
            Holder::Realm(seat) if *seat == self.seat => "du".to_owned(),
            Holder::Realm(seat) => self.round.name_of(*seat),
            Holder::Power(name) => name.clone(),
        }
    }

    fn others(&self, seen: &Standing) -> String {
        let others: Vec<String> = seen
            .shares
            .iter()
            .filter(|(holder, _)| *holder != Holder::Realm(self.seat))
            .map(|(holder, share)| format!("{} {share} %", self.holder_name(holder)))
            .collect();
        if others.is_empty() {
            "niemand sonst".to_owned()
        } else {
            others.join(", ")
        }
    }

    fn speed(&self, system: SystemRef) -> i64 {
        influence::speed_percent(&self.world, &self.round.settings, self.moment, self.seat, system)
    }

    fn capital_system(&self) -> Option<SystemRef> {
        self.world
            .players
            .get(&self.seat)
            .and_then(|seat| seat.capital)
            .map(polis_core::Place::system_ref)
    }

    fn escorts(&self) -> Vec<Line> {
        self.world
            .influence
            .corridors
            .iter()
            .enumerate()
            .filter(|(_, corridor)| corridor.owner == self.seat && corridor.plundered && !corridor.escorted)
            .map(|(index, corridor)| {
                let label = format!("Geleit für „{}“ stellen", corridor.name);
                let changes = preview(&self.world, &self.round.settings, self.moment, self.seat, |state| {
                    if let Some(guarded) = state.corridors.get_mut(index) {
                        guarded.escorted = true;
                    }
                });
                Line {
                    text: label.clone(),
                    note: Some(format!(
                        "Die Route wird geplündert, darum fällt der Einfluss dort um {} statt {} Punkte. Vorschau: {}",
                        self.value(Param::InfluenceLossPlundered),
                        self.value(Param::InfluenceLossJump),
                        changes_text(&changes)
                    )),
                    warn: true,
                    buttons: vec![button(label, ESCORT, index.to_string(), true)],
                }
            })
            .collect()
    }

    fn beacon_line(&self, system: SystemRef, kind: BeaconKind, seen: &Standing) -> Line {
        let price = kind.price(&self.world, &self.round.settings, self.moment, self.seat);
        let changes = preview(&self.world, &self.round.settings, self.moment, self.seat, |state| {
            state
                .beacons
                .insert(system, influence::Beacon { owner: self.seat, kind });
        });
        let capital = self
            .world
            .players
            .get(&self.seat)
            .and_then(|seat| seat.capital)
            .and_then(|place| self.world.universe.planets.get(&place));
        let affords =
            capital.is_some_and(|planet| price.iter().all(|(good, amount)| planet.stock_of(*good) >= *amount));
        let allowed = seen.level >= Level::Say;
        let label = format!("{} bauen", kind.label());
        let reason = if !allowed {
            format!(
                " Ein Leuchtfeuer braucht Mitsprache, also mindestens {} % Einfluss.",
                self.value(Param::InfluenceSay)
            )
        } else if !affords {
            " Auf der Hauptwelt fehlt der Preis.".to_owned()
        } else {
            String::new()
        };
        Line {
            text: label.clone(),
            note: Some(format!(
                "{} · Sprung hierher nur −{} Punkte · {} {}{reason}",
                price_text(&price),
                kind.loss(&self.round.settings, self.moment),
                changes_text(&changes),
                kind.benefit()
            )),
            warn: false,
            buttons: vec![button(
                label,
                BEACON,
                format!("{system}:{}", kind.code()),
                allowed && affords,
            )],
        }
    }

    fn thresholds(&self) -> Section {
        let rows = [
            (
                Param::InfluenceControl,
                Level::Control,
                "Hausstraße zwischen kontrollierten Systemen, treuere Statthalter",
            ),
            (Param::InfluenceSay, Level::Say, "günstigere Konvois, weniger Piraten"),
            (
                Param::InfluencePresence,
                Level::Presence,
                "frischere Berichte, schnellere Flotten je nach Anteil",
            ),
        ];
        let mut lines: Vec<Line> = rows
            .iter()
            .map(|(param, level, gain)| {
                line(
                    format!("ab {} %: {}", self.value(*param), level.label()),
                    format!("Du darfst: {}. Vorteil: {gain}.", level.rights()),
                )
            })
            .collect();
        lines.push(line(
            format!("zwei Mächte ab {} %: umstritten", self.value(Param::InfluenceContested)),
            "mehr Unruhe auf deinen Welten dort und mehr Ereignisse",
        ));
        lines.push(line(
            "Flugzeit",
            format!(
                "Flotten fliegen um {} ‰ deines Anteils schneller, mit eigenem Navigatorhaus um {} ‰ mehr.",
                self.value(Param::InfluenceSpeedPermilleOfShare),
                self.value(Param::InfluenceNavigatorsSpeedPermille)
            ),
        ));
        section("WAS EINFLUSS BRINGT", lines)
    }
}

fn sight(viewer: Viewer<'_>) -> Sight<'_> {
    Sight {
        world: viewer.round.world_now(),
        round: viewer.round,
        seat: viewer.seat,
        moment: viewer.round.game_time(),
    }
}

fn table(sight: &Sight<'_>) -> Value {
    let mut systems = influence::systems_of(&sight.world, &sight.round.settings, sight.moment, sight.seat);
    systems.sort_by_key(|system| std::cmp::Reverse(sight.standing(*system).ours));
    let home = sight.capital_system();
    let rows: Vec<Line> = systems
        .iter()
        .map(|system| {
            let seen = sight.standing(*system);
            let speed = sight.speed(*system);
            let beacon = sight
                .world
                .influence
                .beacons
                .get(system)
                .map_or("keines", |beacon| beacon.kind.label());
            let mut entry = line(
                format!(
                    "du {} % · {}{}",
                    seen.ours,
                    seen.level.label(),
                    if seen.contested { " · umstritten" } else { "" }
                ),
                format!(
                    "{}{} · {} · Leuchtfeuer: {beacon}",
                    if Some(*system) == home { "Heimat · " } else { "" },
                    sight.others(&seen),
                    if speed > 0 {
                        format!("−{speed} % Flugzeit")
                    } else {
                        "kein Vorteil".to_owned()
                    }
                ),
            );
            entry.warn = seen.contested;
            entry.buttons = vec![button(system.to_string(), SHOW, format!("{SYSTEM_ART}:{system}"), true)];
            entry
        })
        .collect();
    let mut decide = sight.escorts();
    let candidate = systems
        .iter()
        .filter(|system| {
            Some(**system) != home
                && !sight.world.influence.beacons.contains_key(*system)
                && sight.standing(**system).level >= Level::Say
        })
        .max_by_key(|system| {
            preview(&sight.world, &sight.round.settings, sight.moment, sight.seat, |state| {
                state.beacons.insert(
                    **system,
                    influence::Beacon {
                        owner: sight.seat,
                        kind: BeaconKind::Choir,
                    },
                );
            })
            .iter()
            .map(|change| change.after - change.before)
            .sum::<i64>()
        });
    if let Some(system) = candidate {
        let mut best = sight.beacon_line(*system, BeaconKind::Choir, &sight.standing(*system));
        best.text = format!("{} in {system} bauen", BeaconKind::Choir.label());
        decide.push(best);
    }
    if decide.is_empty() {
        decide.push(line(
            "Nichts zu entscheiden",
            "Keine Route wird geplündert, und kein System lohnt gerade ein Leuchtfeuer.",
        ));
    }
    let capital = sight
        .world
        .players
        .get(&sight.seat)
        .and_then(|seat| seat.capital)
        .map_or_else(
            || "deiner Hauptwelt".to_owned(),
            |place| polis_core::houses::world_name(&sight.world, place),
        );
    json!({
        "title": "Einfluss und Korridore",
        "intro": format!(
            "Dein Einfluss fließt von {capital} entlang deiner Handelsadern und Warp-Routen. Jeder Sprung kostet {} Punkte, über eine geplünderte Route {}, über den Korridor eines Verbündeten {}, durch den Strom in eine andere Galaxie {}, zu einem Leuchtfeuer nur {} bis {}.",
            sight.value(Param::InfluenceLossJump),
            sight.value(Param::InfluenceLossPlundered),
            sight.value(Param::InfluenceLossAlly),
            sight.value(Param::InfluenceLossStream),
            sight.value(Param::InfluenceLossChoir),
            sight.value(Param::InfluenceLossRelay),
        ),
        "sections": [
            section("SYSTEME", rows),
            section("WAS DU JETZT ENTSCHEIDEN KANNST", decide),
            sight.thresholds(),
        ],
    })
}

/// The lines about one system, for its window and later for the selection
/// of the map.
fn system_sections(sight: &Sight<'_>, system: SystemRef) -> Vec<Section> {
    let seen = sight.standing(system);
    let mut head = vec![
        line(
            format!("du {} % · {}", seen.ours, sight.others(&seen)),
            format!(
                "{}: {}.",
                seen.level.label(),
                if seen.level == Level::Nothing {
                    "du hast hier nichts zu sagen".to_owned()
                } else {
                    format!("du darfst hier {}", seen.level.rights())
                }
            ),
        ),
        line(
            format!(
                "Ab {} % Kontrolle, ab {} % Mitsprache, unter {} % nur Präsenz",
                sight.value(Param::InfluenceControl),
                sight.value(Param::InfluenceSay),
                sight.value(Param::InfluencePresence)
            ),
            "",
        ),
    ];
    if seen.contested {
        let mut contested = line(
            "Umstritten",
            format!(
                "Zwei Mächte halten je {} % oder mehr. Hier gibt es mehr Unruhe und mehr Ereignisse.",
                sight.value(Param::InfluenceContested)
            ),
        );
        contested.warn = true;
        head.push(contested);
    }
    if let Some(beacon) = sight.world.influence.beacons.get(&system) {
        head.push(line(format!("{} steht", beacon.kind.label()), beacon.kind.benefit()));
    }
    let speed = sight.speed(system);
    let gains = if seen.level == Level::Nothing {
        line(
            "Kein Vorteil",
            format!(
                "Erst ab {} % Einfluss spürst du hier etwas.",
                sight.value(Param::InfluencePresence)
            ),
        )
    } else {
        line(
            format!("Flotten fliegen hierher {speed} % schneller"),
            "Berichte von hier altern langsamer, Konvois zahlen weniger Zoll und treffen seltener Piraten.",
        )
    };
    let mut decide = sight
        .escorts()
        .into_iter()
        .filter(|entry| {
            entry.buttons.iter().any(|pressed| {
                pressed
                    .argument
                    .parse::<usize>()
                    .ok()
                    .and_then(|index| sight.world.influence.corridors.get(index))
                    .is_some_and(|corridor| corridor.touches(system))
            })
        })
        .collect::<Vec<_>>();
    if Some(system) != sight.capital_system() && !sight.world.influence.beacons.contains_key(&system) {
        decide.extend(
            BeaconKind::ALL
                .iter()
                .map(|kind| sight.beacon_line(system, *kind, &seen)),
        );
    }
    let mut sections = vec![section("ANTEILE", head), section("VORTEILE", vec![gains])];
    if !decide.is_empty() {
        sections.push(section("WAS DU HIER TUN KANNST", decide));
    }
    sections.push(section(
        "WEITER",
        vec![Line {
            text: "Alle Systeme, Schwellen und Vorteile".to_owned(),
            buttons: vec![button("Einfluss und Korridore öffnen", "open", TABLE, true)],
            ..Line::default()
        }],
    ));
    sections
}

/// The shell's handle that opens the window `auswahl` for a target.
pub const SHOW: &str = "zeige";

/// The art of a system on the map.
const SYSTEM_ART: &str = "sys";

/// What influence says about a system picked on the map: shares, rights,
/// gains and the decisions there; nothing where the realm has no influence,
/// no corridor and nobody holds a share.
#[must_use]
pub fn selection(viewer: Viewer<'_>, object: &ChartObject) -> Option<Value> {
    if object.kind != Kind::System || !object.known {
        return None;
    }
    let system: SystemRef = object.path.parse().ok()?;
    let sight = sight(viewer);
    let seen = sight.standing(system);
    if seen.shares.is_empty()
        && !influence::systems_of(&sight.world, &sight.round.settings, sight.moment, sight.seat).contains(&system)
    {
        return None;
    }
    let mut lines = Vec::new();
    let mut actions = Vec::new();
    for part in system_sections(&sight, system) {
        for entry in part.lines {
            lines.push(
                entry
                    .note
                    .map_or_else(|| entry.text.clone(), |note| format!("{} · {note}", entry.text)),
            );
            actions.extend(
                entry
                    .buttons
                    .into_iter()
                    .filter(|pressed| pressed.enabled)
                    .map(|pressed| json!({ "n": pressed.name, "a": pressed.argument, "label": pressed.label })),
            );
        }
    }
    Some(json!({ "title": "Einfluss", "lines": lines, "actions": actions }))
}

/// What a window of influence shows.
#[must_use]
pub fn view(viewer: Viewer<'_>, window_key: &str, _argument: Option<&str>) -> Option<Value> {
    let sight = sight(viewer);
    if window_key == TABLE {
        return Some(table(&sight));
    }
    let system: SystemRef = window_key.strip_prefix(SYSTEM)?.parse().ok()?;
    Some(json!({
        "title": format!("Einfluss in {system}"),
        "sections": system_sections(&sight, system),
    }))
}

/// The command of an action in a window of influence.
#[must_use]
pub fn action(viewer: Viewer<'_>, action: Action<'_>) -> Option<Result<Command, String>> {
    let player = viewer.seat;
    let unknown = || format!("Unbekannte Wahl: {}", action.argument);
    let command = match action.name {
        BEACON => action
            .argument
            .rsplit_once(':')
            .and_then(|(system, kind)| Some((system.parse().ok()?, BeaconKind::from_code(kind)?)))
            .map(|(system, kind)| InfluenceCommand::BuildBeacon { player, system, kind })
            .ok_or_else(unknown),
        ESCORT => action
            .argument
            .parse()
            .map(|corridor| InfluenceCommand::Escort { player, corridor })
            .map_err(|_| unknown()),
        _ => return None,
    };
    Some(command.map(Command::Influence))
}

/// The action and the German sentence of an event of influence.
#[must_use]
pub fn describe(round: &Round, event: &influence::InfluenceEvent) -> (&'static str, String) {
    use influence::InfluenceEvent;
    match event {
        InfluenceEvent::CorridorOpened {
            player, from, until, ..
        } => (
            "Einfluss",
            format!("{} vermisst eine Warp-Route {from} – {until}", round.name_of(*player)),
        ),
        InfluenceEvent::BeaconBuilt { player, system, kind } => (
            "Einfluss",
            format!("{} baut {} in {system}", round.name_of(*player), kind.label()),
        ),
        InfluenceEvent::Escorted { player, name, guarded } => (
            "Einfluss",
            format!(
                "{} {} „{name}“",
                round.name_of(*player),
                if *guarded {
                    "stellt Geleit für"
                } else {
                    "zieht das Geleit ab von"
                }
            ),
        ),
        InfluenceEvent::Shifted {
            player,
            system,
            before,
            after,
            contested,
        } => (
            "Einfluss",
            format!(
                "Einfluss von {} in {system}: {before} → {after} %{}",
                round.name_of(*player),
                if *contested { ", umstritten" } else { "" }
            ),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::seeds::houses::study_influence;

    fn round() -> Round {
        let mut round = Round::for_tests();
        round.clock.frozen = Some(GameMs(0));
        round
            .world
            .apply(
                &polis_core::Settings::defaults(),
                GameMs(0),
                &Command::Join { name: "Lea".to_owned() },
            )
            .unwrap();
        study_influence(&mut round.world, PlayerId(1));
        round
    }

    #[test]
    fn a_picked_system_shows_its_shares_and_decisions() {
        let round = round();
        let viewer = Viewer {
            round: &round,
            seat: PlayerId(1),
        };
        let chart = crate::game::map::chart_of(&round, Some(PlayerId(1)));
        let find = |path: &str| chart.objects.iter().find(|object| object.path == path).unwrap().clone();
        let part = selection(viewer, &find("1:39")).unwrap().to_string();
        for wanted in [
            "Kaltmark 44 %",
            "du darfst hier",
            "schneller",
            "60.000 Psikristall",
            "von 55 auf",
            "Astropathenchor bauen",
            "efbeacon",
        ] {
            assert!(part.contains(wanted), "{wanted} in {part}");
        }
        assert!(selection(viewer, &find("1")).is_none(), "a galaxy");
        let lonely = chart
            .objects
            .iter()
            .find(|object| {
                object.kind == Kind::System
                    && object
                        .path
                        .parse::<SystemRef>()
                        .is_ok_and(|system| system.galaxy != 1 && !round.world.influence.powers.contains_key(&system))
            })
            .unwrap();
        assert!(selection(viewer, lonely).is_none(), "no influence, nobody there");
        let table = text(&round, TABLE);
        assert!(table.contains("\"n\":\"zeige\"") || table.contains("zeige"), "{table}");
        assert!(view(viewer, crate::game::map::SELECTION, None).is_none());
    }

    fn text(round: &Round, key: &str) -> String {
        view(
            Viewer {
                round,
                seat: PlayerId(1),
            },
            key,
            None,
        )
        .unwrap()
        .to_string()
    }

    #[test]
    fn the_table_shows_shares_contested_and_the_escort() {
        let round = round();
        let shown = text(&round, TABLE);
        assert!(shown.contains("Kaltmark 44 %"), "{shown}");
        assert!(shown.contains("umstritten"), "{shown}");
        assert!(shown.contains("Geleit für „Kaltmark-Pass“ stellen"), "{shown}");
        assert!(shown.contains("1:39 von 55 auf 62 %, nicht mehr umstritten"), "{shown}");
        assert!(shown.contains("Flugzeit"), "{shown}");
        assert!(shown.contains("ab 50 %"), "{shown}");
    }

    #[test]
    fn a_system_offers_beacons_with_their_effect() {
        let round = round();
        let shown = text(&round, "einfluss:1:39");
        assert!(shown.contains("du darfst hier"), "{shown}");
        assert!(shown.contains("60.000 Psikristall"), "{shown}");
        assert!(shown.contains("1:22 von 27 auf 64 %"), "{shown}");
        assert!(shown.contains("Relais bauen"), "{shown}");
        assert!(shown.contains("Navigatorhaus bauen"), "{shown}");
        assert!(shown.contains("schneller"), "{shown}");
        let viewer = Viewer {
            round: &round,
            seat: PlayerId(1),
        };
        let pressed = action(
            viewer,
            Action {
                window: "einfluss:1:39",
                name: BEACON,
                argument: "1:39:chor",
            },
        );
        assert!(matches!(
            pressed,
            Some(Ok(Command::Influence(InfluenceCommand::BuildBeacon {
                kind: BeaconKind::Choir,
                ..
            })))
        ));
    }
}
