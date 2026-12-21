//! The windows of the missions (okf/features/missions-guilds.md): the list
//! „Missionen“ with its tabs, one detail window per mission (`mis:<code>`,
//! opened with `dtopen` as in the study) and the inventory. The texts are
//! German and carry what the player needs for the decision.

use polis_core::guilds::guild_of;
use polis_core::missions::{self, Effect, Happened, Journal, Next, Order, closed, cost, current_step, possible};
use polis_core::{Command, GameMs, PlayerId, World};
use serde_json::{Value, json};

use super::universe::{Button, Line, Section, grouped};
use super::{Action, Viewer};
use crate::game::Round;
use crate::game::notices::{self, Notice, Sheet};

/// The window keys of the missions.
pub const KEYS: &[&str] = &["missionen", "missionen:", "mis:", "inventar"];

/// Take a choice (`data-a` = its index).
pub const CHOOSE: &str = "miopt";
/// Offer the mission to the guild or take it back.
pub const SHARE: &str = "mishare";

/// A button.
#[must_use]
pub fn press(label: impl Into<String>, name: &str, argument: impl Into<String>, enabled: bool) -> Button {
    Button {
        label: label.into(),
        name: name.to_owned(),
        argument: argument.into(),
        enabled,
        amount: None,
    }
}

/// A line with a note.
#[must_use]
pub fn line_of(text: impl Into<String>, note: impl Into<String>) -> Line {
    let note = note.into();
    Line {
        text: text.into(),
        note: (!note.is_empty()).then_some(note),
        warn: false,
        buttons: Vec::new(),
    }
}

/// A section.
#[must_use]
pub fn section(heading: &str, lines: Vec<Line>) -> Section {
    Section {
        heading: heading.to_owned(),
        lines,
    }
}

/// The tabs of a window as the frontend draws them (`data-n="open"`).
#[must_use]
pub fn tabs(entries: &[(&str, &str)], active: &str) -> Value {
    Value::Array(
        entries
            .iter()
            .map(|(key, label)| json!({ "key": key, "label": label, "active": *key == active }))
            .collect(),
    )
}

/// „noch 4 T“ until `moment`.
fn left(round: &Round, moment: GameMs) -> String {
    notices::left_label(moment.0 - round.game_time().0)
}

/// The first sentence of a text, for a list.
fn first_sentence(text: &str) -> String {
    text.split_inclusive(['.', '!', '?'])
        .next()
        .unwrap_or(text)
        .trim()
        .to_owned()
}

fn journal(world: &World, seat: PlayerId) -> std::sync::Arc<Journal> {
    world.journals.get(&seat).cloned().unwrap_or_default()
}

const TABS: &[(&str, &str)] = &[
    ("missionen", "Offen"),
    ("missionen:folgen", "Folgen"),
    ("missionen:fertig", "Abgeschlossen"),
];

fn list(world: &World, round: &Round, seat: PlayerId, window_key: &str) -> Value {
    let journal = journal(world, seat);
    let sections = match window_key {
        "missionen:folgen" => vec![section(
            "WAS AUS DEINEN ENTSCHEIDUNGEN GEWORDEN IST",
            journal
                .marks
                .iter()
                .map(|mark| Line {
                    warn: mark.harmful,
                    ..line_of(mark.title.clone(), format!("{} · aus „{}“", mark.text, mark.source))
                })
                .collect(),
        )],
        "missionen:fertig" => vec![section(
            "ABGESCHLOSSEN",
            journal
                .done
                .iter()
                .map(|(code, done)| {
                    line_of(
                        missions::mission(code).map_or(code.as_str(), |found| found.title),
                        format!("{}. Ausgang: {}", done.history.join(", dann "), done.outcome),
                    )
                })
                .collect(),
        )],
        _ => vec![section(
            "OFFEN",
            journal
                .open
                .iter()
                .filter_map(|(code, open)| {
                    let mission = missions::mission(code)?;
                    let step = mission.step(&open.step)?;
                    let state = open.waiting.as_ref().map_or_else(
                        || {
                            open.deadline(&round.settings)
                                .map_or_else(String::new, |deadline| left(round, deadline))
                        },
                        |waiting| format!("läuft: {}", waiting.text),
                    );
                    let shared = if open.shared { "Mit der Gilde · " } else { "" };
                    Some(Line {
                        buttons: vec![press("Öffnen", "dtopen", format!("mis:{code}"), true)],
                        ..line_of(
                            mission.title,
                            format!("{shared}{} · {state}", first_sentence(step.text)),
                        )
                    })
                })
                .collect(),
        )],
    };
    json!({
        "title": "Missionen",
        "intro": "Was gerade offen ist. „Öffnen“ zeigt dir die Lage, deine Möglichkeiten und was auf dem Spiel steht.",
        "tabs": tabs(TABS, window_key),
        "sections": sections,
    })
}

/// What a choice brings, as the player reads it.
fn stakes(round: &Round, choice: &missions::Choice) -> String {
    let moment = round.game_time();
    let mut parts: Vec<String> = choice
        .effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::Pay(param) => Some(format!("−{} Adamant", grouped(round.settings.value(*param, moment)))),
            Effect::Item(code) => missions::item(code).map(|item| format!("Belohnung: {} ins Inventar", item.name)),
            Effect::Standing(param) => Some(format!(
                "Ansehen in der Gilde +{}",
                round.settings.value(*param, moment)
            )),
            Effect::Mark(title, text, harmful) => Some(format!(
                "{}: {title}, {text}",
                if *harmful { "Risiko" } else { "Folge" }
            )),
            Effect::GuildStanding(param) => Some(format!(
                "Ansehen bei der Raumfahrergilde +{}",
                round.settings.value(*param, moment)
            )),
            Effect::Feed { mood, weeks } => Some(format!(
                "Die hungernde Welt wird satt: Stimmung +{}, {} Wochen kein Hunger",
                round.settings.value(*mood, moment),
                round.settings.value(*weeks, moment)
            )),
            Effect::Flag(_) | Effect::Wake(_) => None,
        })
        .collect();
    parts.push(match choice.next {
        Next::Step(_) => "danach der nächste Schritt".to_owned(),
        Next::Wait(_, span, _) => format!(
            "dauert {}",
            notices::left_label(round.settings.value(span, moment)).trim_start_matches("noch ")
        ),
        Next::End(outcome) => format!("Ende: {outcome}"),
    });
    parts.join(" · ")
}

fn detail(world: &World, round: &Round, seat: PlayerId, code: &str) -> Option<Value> {
    let mission = missions::mission(code)?;
    let journal = journal(world, seat);
    let Some(open) = journal.open.get(code) else {
        let outcome = journal.done.get(code).map_or_else(
            || "Diese Mission ist nicht mehr offen.".to_owned(),
            |done| format!("{}. Ausgang: {}", done.history.join(", dann "), done.outcome),
        );
        return Some(json!({
            "title": mission.title,
            "sections": [section("ABGESCHLOSSEN", vec![line_of(outcome, "")])],
        }));
    };
    let step = current_step(world, seat, code)?;
    let moment = round.game_time();
    let mut situation = Vec::new();
    let state = open.waiting.as_ref().map_or_else(
        || {
            open.deadline(&round.settings).map_or_else(String::new, |deadline| {
                format!(
                    "{} · läuft die Frist ab, wählt dein Sprecher den sicheren Weg",
                    left(round, deadline)
                )
            })
        },
        |waiting| format!("läuft bis {}", left(round, waiting.until)),
    );
    let head = format!(
        "{} · Schritt {}{} · {state}",
        mission.source,
        open.history.len() + 1,
        if open.shared { " · mit der Gilde geteilt" } else { "" }
    );
    match &open.waiting {
        Some(waiting) => situation.push(line_of(waiting.text.clone(), head)),
        None => situation.push(line_of(step.text, head)),
    }
    if !open.history.is_empty() {
        situation.push(line_of(format!("Bisher gewählt: {}", open.history.join(", dann ")), ""));
    }
    let mut sections = vec![section("LAGE", situation)];
    if open.waiting.is_none() {
        let mut choices: Vec<Line> = step
            .choices
            .iter()
            .enumerate()
            .map(|(index, choice)| {
                let able = possible(world, &round.settings, moment, seat, choice);
                let price = cost(choice, &round.settings, moment);
                let reason_note = match closed(world, &round.settings, moment, seat, choice) {
                    Some(reason) => format!(" · {reason}"),
                    None if able => String::new(),
                    None => format!(" · Zu wenig Adamant: {} nötig", grouped(price)),
                };
                Line {
                    buttons: vec![press(choice.label, CHOOSE, index.to_string(), able)],
                    ..line_of(choice.label, format!("Erwartet: {}{reason_note}", choice.expect))
                }
            })
            .collect();
        if mission.shareable && guild_of(world, seat).is_some() {
            let (label, note) = if open.shared {
                ("Von der Gilde zurückziehen", "Die Mission gehört wieder dir allein.")
            } else {
                (
                    "Der Gilde antragen",
                    "Die Gilde sieht jeden Schritt und stimmt mit. Der Lohn wird geteilt.",
                )
            };
            choices.push(Line {
                buttons: vec![press(label, SHARE, code, true)],
                ..line_of(label, note)
            });
        }
        sections.push(section("DEINE MÖGLICHKEITEN", choices));
        sections.push(section(
            "WAS AUF DEM SPIEL STEHT",
            step.choices
                .iter()
                .map(|choice| line_of(choice.label, stakes(round, choice)))
                .collect(),
        ));
    }
    Some(json!({ "title": mission.title, "sections": sections }))
}

fn inventory(world: &World, seat: PlayerId) -> Value {
    let journal = journal(world, seat);
    let items: Vec<Line> = journal
        .items
        .iter()
        .filter_map(|code| missions::item(code))
        .map(|item| line_of(item.name, format!("{} · {}", item.kind, item.text)))
        .collect();
    json!({
        "title": "Inventar und Ausrüstung",
        "intro": "Fundstücke aus Missionen, Expeditionen und Kämpfen.",
        "sections": [section("GEGENSTÄNDE", items)],
    })
}

/// What a window of the missions shows.
#[must_use]
pub fn view(viewer: Viewer<'_>, window_key: &str, _argument: Option<&str>) -> Option<Value> {
    let world = viewer.round.world_now();
    if window_key == "inventar" {
        return Some(inventory(&world, viewer.seat));
    }
    if let Some(code) = window_key.strip_prefix("mis:") {
        return detail(&world, viewer.round, viewer.seat, code);
    }
    Some(list(&world, viewer.round, viewer.seat, window_key))
}

/// The command of an action in a mission window.
#[must_use]
pub fn action(viewer: Viewer<'_>, action: Action<'_>) -> Option<Result<Command, String>> {
    let code = action.window.strip_prefix("mis:")?;
    let player = viewer.seat;
    Some(match action.name {
        CHOOSE => action
            .argument
            .parse()
            .map(|choice| {
                Command::Mission(Order::Choose {
                    player,
                    mission: code.to_owned(),
                    choice,
                })
            })
            .map_err(|_| format!("Unbekannte Wahl: {}", action.argument)),
        SHARE => Ok(Command::Mission(Order::Share {
            player,
            mission: code.to_owned(),
        })),
        _ => return None,
    })
}

/// The open missions as decisions of the band.
#[must_use]
pub fn notices(round: &Round, seat: PlayerId) -> Vec<Notice> {
    // Copying and advancing the world costs milliseconds at 2,000 players;
    // the band of most players asks it on every read.
    if missions::nothing_open(&round.world, &round.settings, seat, round.game_time()) {
        return Vec::new();
    }
    let world = round.world_now();
    let journal = journal(&world, seat);
    journal
        .open
        .iter()
        .filter(|(_, open)| open.waiting.is_none())
        .filter_map(|(code, open)| {
            let mission = missions::mission(code)?;
            let step = mission.step(&open.step)?;
            let safe = step.choices.iter().find(|choice| choice.safe)?;
            Some(Notice {
                key: format!("mission:{code}:{}", open.history.len()),
                sheet: Sheet::Needs,
                decision: true,
                urgent: false,
                title: format!("Mission: {}", mission.title),
                stake: format!("Sonst wählt dein Sprecher: {}", safe.label),
                deadline: open.deadline(&round.settings),
                happened: None,
                window: Some(format!("mis:{code}")),
                category: Some("Missionen".to_owned()),
                ..Notice::default()
            })
        })
        .collect()
}

/// Who acted in a mission event.
#[must_use]
pub fn actor(happened: &Happened) -> PlayerId {
    match happened {
        Happened::Chose { player, .. } | Happened::Ended { player, .. } | Happened::Shared { player, .. } => *player,
    }
}

/// The German sentence of a mission event, for the log.
#[must_use]
pub fn describe(round: &Round, happened: &Happened) -> String {
    let title = |code: &str| missions::mission(code).map_or_else(|| code.to_owned(), |found| found.title.to_owned());
    let name = round.name_of(actor(happened));
    match happened {
        Happened::Chose { mission, choice, .. } => format!("{name} wählt in „{}“: {choice}", title(mission)),
        Happened::Ended { mission, outcome, .. } => format!("„{}“ endet für {name}: {outcome}", title(mission)),
        Happened::Shared { mission, shared, .. } => format!(
            "{name} {} „{}“ {}",
            if *shared { "trägt" } else { "zieht" },
            title(mission),
            if *shared {
                "der Gilde an"
            } else {
                "von der Gilde zurück"
            }
        ),
    }
}

#[cfg(test)]
mod tests {
    use polis_core::GameMs;

    use super::*;

    /// A round whose first mission is offered on joining.
    fn round() -> Round {
        let mut round = Round::for_tests();
        round.clock.frozen = Some(GameMs(0));
        round
            .settings
            .change(polis_core::Param::MissionsEisOfferMs, 0, GameMs(0), false)
            .unwrap();
        let settings = round.settings.clone();
        round
            .world
            .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        round
    }

    #[test]
    fn the_list_opens_each_mission_in_its_own_window() {
        let round = round();
        let viewer = Viewer {
            round: &round,
            seat: PlayerId(1),
        };
        let shown = view(viewer, "missionen", None).unwrap();
        let line = &shown["sections"][0]["lines"][0];
        assert_eq!(line["text"], "Das Signal im Eis");
        assert!(line["note"].as_str().unwrap().contains("noch 5 T"));
        assert_eq!(line["buttons"][0]["name"], "dtopen");
        assert_eq!(line["buttons"][0]["argument"], "mis:eis");
        assert_eq!(shown["tabs"][0]["active"], true);
    }

    #[test]
    fn the_detail_shows_choices_deadline_and_stakes() {
        let round = round();
        let viewer = Viewer {
            round: &round,
            seat: PlayerId(1),
        };
        let shown = view(viewer, "mis:eis", None).unwrap();
        let text = shown.to_string();
        assert!(text.contains("noch 5 T"), "{text}");
        assert!(text.contains("Erwartet: "));
        assert!(text.contains("WAS AUF DEM SPIEL STEHT"));
        assert!(text.contains("−20.000 Adamant"));
        assert!(view(viewer, "mis:gibt-es-nicht", None).is_none());
        let action = Action {
            window: "mis:eis",
            name: CHOOSE,
            argument: "0",
        };
        assert_eq!(
            super::action(viewer, action),
            Some(Ok(Command::Mission(Order::Choose {
                player: PlayerId(1),
                mission: "eis".to_owned(),
                choice: 0,
            })))
        );
    }

    fn press_button(round: &mut Round, window: &str, name: &str, argument: &str) -> Vec<polis_core::Event> {
        let viewer = Viewer {
            round: &*round,
            seat: PlayerId(1),
        };
        let Some(Ok(command)) = super::action(viewer, Action { window, name, argument }) else {
            return Vec::new();
        };
        let moment = round.game_time();
        round.world.apply(&round.settings, moment, &command).unwrap_or_default()
    }

    #[test]
    #[expect(clippy::too_many_lines, reason = "one long story, step after step")]
    fn every_mission_is_played_to_its_end_shown_and_logged() {
        let mut round = round();
        let found = polis_core::guilds::Order::Found {
            player: PlayerId(1),
            name: "Eisenbund".to_owned(),
            sigil: "EIS".to_owned(),
            doctrine: polis_core::guilds::Doctrine::Schwurbund,
        };
        polis_core::research::teach(
            &mut round.world,
            PlayerId(1),
            polis_core::research::Tech::Communication3,
        );
        round
            .world
            .apply(&round.settings, GameMs(0), &Command::Guild(found))
            .unwrap();
        let mut events = press_button(&mut round, "mis:eis", SHARE, "eis");
        events.extend(press_button(&mut round, "mis:eis", SHARE, "eis"));
        let viewer = Viewer {
            round: &round,
            seat: PlayerId(1),
        };
        assert!(
            super::action(
                viewer,
                Action {
                    window: "mis:eis",
                    name: "nix",
                    argument: ""
                }
            )
            .is_none()
        );
        assert_eq!(
            super::action(
                viewer,
                Action {
                    window: "mis:eis",
                    name: CHOOSE,
                    argument: "x"
                }
            ),
            Some(Err("Unbekannte Wahl: x".to_owned()))
        );
        let step = i64::try_from(laravel::time::SignedDuration::from_hours(12).as_millis()).unwrap();
        let mut shown = 0;
        for steps in 0..=80 {
            round.clock.frozen = Some(GameMs(steps * step));
            let viewer = Viewer {
                round: &round,
                seat: PlayerId(1),
            };
            for key in [
                "missionen",
                "missionen:folgen",
                "missionen:fertig",
                "inventar",
                "mis:eis",
                "mis:stimme",
                "mis:lotse",
            ] {
                shown += view(viewer, key, None).map_or(0, |value| value.to_string().len());
            }
            shown += notices(&round, PlayerId(1)).len();
            let world = round.world_now();
            let open: Vec<(String, usize)> = journal(&world, PlayerId(1))
                .open
                .iter()
                .filter(|(_, open)| open.waiting.is_none())
                .filter_map(|(code, _)| {
                    let step = current_step(&world, PlayerId(1), code)?;
                    Some((code.clone(), step.choices.len()))
                })
                .collect();
            for (code, choices) in open {
                for index in (0..choices).rev() {
                    let played = press_button(&mut round, &format!("mis:{code}"), CHOOSE, &index.to_string());
                    if !played.is_empty() {
                        events.extend(played);
                        break;
                    }
                }
            }
        }
        assert!(shown > 0);
        let world = round.world_now();
        let journal = journal(&world, PlayerId(1));
        assert!(journal.done.len() >= 2, "{:?}", journal.done.keys());
        let sentences: Vec<String> = events
            .iter()
            .filter_map(|event| match &event.kind {
                polis_core::EventKind::Mission(happened) => {
                    assert_eq!(actor(happened), PlayerId(1));
                    Some(describe(&round, happened))
                }
                _ => None,
            })
            .collect();
        for part in ["trägt", "zieht", "wählt", "endet"] {
            assert!(
                sentences.iter().any(|sentence| sentence.contains(part)),
                "{part} in {sentences:?}"
            );
        }
        let viewer = Viewer {
            round: &round,
            seat: PlayerId(1),
        };
        let done = view(viewer, "missionen:fertig", None).unwrap().to_string();
        assert!(done.contains("Ausgang"), "{done}");
    }

    #[test]
    fn an_open_mission_is_a_decision_in_the_band() {
        let round = round();
        let found = notices(&round, PlayerId(1));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].window.as_deref(), Some("mis:eis"));
        assert_eq!(found[0].stake, "Sonst wählt dein Sprecher: Auspex-Sonde schicken");
    }
}
