//! The map of a player (okf/architecture/map.md): the chart of the round as
//! the player sees it, and the detail window `auswahl` of what was picked on
//! the map. Every system that has something to say about a picked object adds
//! one line to [`SELECTION_PARTS`]; its actions go through the register of
//! the windows with the key `auswahl`.

use polis_core::chart::{self, Chart, ChartObject, Kind};
use polis_core::{Command, Param, PlayerId, stages};
use serde_json::{Value, json};

use crate::game::Round;
use crate::game::windows::{Action, Viewer, WindowSystem};

/// The key of the detail window of the map (the `#sel` of the study).
pub const SELECTION: &str = "auswahl";

/// One part of the window `auswahl` from one system: `{ "title": …,
/// "lines": […], "actions": [{ "n": …, "a": …, "label": … }] }`, or `None`
/// when the system has nothing to say about the object.
pub type PartFn = fn(Viewer<'_>, &ChartObject) -> Option<Value>;

/// Every system with a part in the window `auswahl`: one line each.
pub const SELECTION_PARTS: &[PartFn] = &[
    crate::game::windows::trade_map::selection,
    crate::game::windows::influence::selection,
    crate::game::windows::outside::selection,
    crate::game::windows::monuments::selection,
    crate::game::windows::monuments::belt_selection,
    crate::game::windows::void::selection,
    crate::game::windows::gates::selection_part,
    crate::game::windows::intel::selection,
    crate::game::windows::ground::selection,
    crate::game::windows::battle::selection,
];

/// The map of `seat`; a guest sees every system in the fog. The numbers of
/// the drawing (`chart.*`) are read at the last settled tick.
#[must_use]
pub fn chart_of(round: &Round, seat: Option<PlayerId>) -> Chart {
    let moment = round.world.settled;
    // The stage of the player at the last settled tick, as the map is drawn.
    let stage = seat.map_or(stages::LAST, |player| {
        let derived = stages::stage_of(&round.world, player, &round.settings, moment);
        stages::with_floor(derived, round.settings.value(Param::StageFloor, round.game_time()))
    });
    chart::chart_at(&round.world, &round.settings, moment, seat, stage)
}

fn kind_label(kind: &Kind) -> &'static str {
    match kind {
        Kind::Galaxy => "Galaxie",
        Kind::System => "Sternsystem",
        Kind::Planet => "Welt",
        Kind::Mark(_) => "Ziel",
    }
}

fn art_of(kind: &Kind) -> String {
    serde_json::to_value(kind)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}

fn view_with(parts: &[PartFn], viewer: Viewer<'_>, argument: Option<&str>) -> Option<Value> {
    let (kind, path) = argument?.split_once(':')?;
    let chart = chart_of(viewer.round, Some(viewer.seat));
    let object = chart
        .objects
        .iter()
        .find(|object| object.path == path && art_of(&object.kind) == kind)?
        .clone();
    // A world or a system with a world the player does not know yet shows
    // its header only: the parts look the real world up by its path and
    // would name its holder (the first hours, okf/features/v3-first-hours.md).
    let hides = !object.known && object.kind == Kind::Planet
        || object.kind == Kind::System
            && chart
                .objects
                .iter()
                .any(|other| other.kind == Kind::Planet && !other.known && other.parent.as_deref() == Some(path));
    let parts: Vec<Value> = if hides {
        Vec::new()
    } else {
        parts.iter().filter_map(|part| part(viewer, &object)).collect()
    };
    let moment = viewer.round.game_time();
    let most = usize::try_from(viewer.round.settings.value(Param::MapActionsMax, moment)).unwrap_or(usize::MAX);
    let actions = actions_of(&parts, most);
    Some(json!({
        "target": format!("{kind}:{path}"),
        "name": object.name,
        "kind": kind_label(&object.kind),
        "path": object.path,
        "parent": object.parent,
        "owned": object.owned,
        "fog": !object.known,
        "parts": parts,
        "actions": actions,
    }))
}

/// The reason shown for an action a part marks `enabled: false` without a
/// reason of its own.
const NOT_NOW: &str = "Im Moment nicht möglich";

/// The actions of every part in one list, the card „Was kann ich hier tun?“
/// (study §27): in part order, each `{ n, a, label, detail?, lock?, main }`;
/// `main` is true on the first one without a lock. At most `most` rows stay;
/// the main action always stays (it takes the last row when it lies behind).
/// Only what the card can draw is taken from a part: text for `n`, `a` and
/// `label`, text for `detail` and `lock`; a row without them is dropped.
fn actions_of(parts: &[Value], most: usize) -> Vec<Value> {
    let mut rows: Vec<serde_json::Map<String, Value>> = parts
        .iter()
        .filter_map(|part| part["actions"].as_array())
        .flatten()
        .filter_map(|action| {
            let mut entry = serde_json::Map::new();
            for field in ["n", "a", "label"] {
                entry.insert(field.to_owned(), json!(action.get(field)?.as_str()?));
            }
            if let Some(detail) = action.get("detail").and_then(Value::as_str) {
                entry.insert("detail".to_owned(), json!(detail));
            }
            let reason = match (action.get("lock").and_then(Value::as_str), action.get("enabled")) {
                (Some(reason), _) if !reason.is_empty() => Some(reason),
                (_, Some(Value::Bool(false))) => Some(NOT_NOW),
                _ => None,
            };
            if let Some(reason) = reason {
                entry.insert("lock".to_owned(), json!(reason));
            }
            Some(entry)
        })
        .collect();
    let found = rows.iter().position(|entry| !entry.contains_key("lock"));
    let main = found.map(|place| place.min(most.saturating_sub(1)));
    if let (Some(place), Some(kept)) = (found, main) {
        rows.swap(place, kept);
    }
    rows.truncate(most);
    rows.into_iter()
        .enumerate()
        .map(|(index, mut entry)| {
            entry.insert("main".to_owned(), json!(Some(index) == main));
            Value::Object(entry)
        })
        .collect()
}

/// What the window `auswahl` shows for the target `<art>:<id>`.
fn view(viewer: Viewer<'_>, _window: &str, argument: Option<&str>) -> Option<Value> {
    view_with(SELECTION_PARTS, viewer, argument)
}

/// The map has no actions of its own; the systems answer theirs.
fn no_action(_viewer: Viewer<'_>, _action: Action<'_>) -> Option<Result<Command, String>> {
    None
}

/// The windows of the map.
pub const WINDOWS: WindowSystem = WindowSystem {
    keys: &[SELECTION],
    view,
    action: no_action,
};

#[cfg(test)]
mod tests {
    use super::*;
    use polis_core::GameMs;

    fn round() -> Round {
        let mut round = Round::for_tests();
        round.clock.frozen = Some(GameMs(0));
        round
            .world
            .apply(&round.settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .expect("a seat");
        round
    }

    #[expect(clippy::unnecessary_wraps, reason = "the signature of a PartFn")]
    fn spy(_viewer: Viewer<'_>, object: &ChartObject) -> Option<Value> {
        Some(json!({ "title": "Aufklärung", "lines": [object.path.clone()] }))
    }

    fn silent(_viewer: Viewer<'_>, _object: &ChartObject) -> Option<Value> {
        None
    }

    #[test]
    fn the_selection_names_the_object_and_its_fog() {
        let round = round();
        let viewer = Viewer {
            round: &round,
            seat: PlayerId(1),
        };
        let capital = round.world.players[&PlayerId(1)].capital.expect("a capital");
        let home = view(viewer, SELECTION, Some(&format!("planet:{capital}"))).expect("the capital");
        assert_eq!(home["kind"], "Welt");
        assert_eq!(home["owned"], true);
        assert_eq!(home["fog"], false);
        assert_eq!(home["parent"], capital.system_ref().to_string());
        assert_eq!(home["parts"], json!([]));
        let galaxy = view(viewer, SELECTION, Some("gal:1")).expect("a galaxy");
        assert_eq!(galaxy["kind"], "Galaxie");
        assert_eq!(galaxy["name"], "Galaxie 1");
        let chart = chart_of(&round, Some(PlayerId(1)));
        let foggy = chart
            .objects
            .iter()
            .find(|object| object.kind == Kind::System && !object.known)
            .expect("a system in the fog");
        let shown = view(viewer, SELECTION, Some(&format!("sys:{}", foggy.path))).expect("a system");
        assert_eq!(shown["kind"], "Sternsystem");
        assert_eq!(shown["fog"], true);
        assert_eq!(shown["target"], format!("sys:{}", foggy.path));
        assert_eq!(view(viewer, SELECTION, Some("sys:9:9999")), None);
        assert_eq!(view(viewer, SELECTION, Some("gal:1:5")), None);
        assert_eq!(view(viewer, SELECTION, Some("ohne")), None);
        assert_eq!(view(viewer, SELECTION, None), None);
        let action = Action {
            window: SELECTION,
            name: "x",
            argument: "",
        };
        assert!(no_action(viewer, action).is_none());
    }

    #[test]
    fn the_systems_add_their_parts() {
        let round = round();
        let viewer = Viewer {
            round: &round,
            seat: PlayerId(1),
        };
        let shown = view_with(&[spy, silent], viewer, Some("sys:1:1")).expect("a system");
        assert_eq!(shown["parts"], json!([{ "title": "Aufklärung", "lines": ["1:1"] }]));
        assert_eq!(kind_label(&Kind::Mark("battle".to_owned())), "Ziel");
        assert_eq!(art_of(&Kind::Mark("battle".to_owned())), "battle");
        assert_eq!(art_of(&Kind::Planet), "planet");
    }

    // #386 (study §27): the card „Was kann ich hier tun?“ lists the actions of
    // every part in one list, the usual one first and marked, a locked one
    // with its reason, at most `map.actions_max` of them.

    #[expect(clippy::unnecessary_wraps, reason = "the signature of a PartFn")]
    fn scout(_viewer: Viewer<'_>, _object: &ChartObject) -> Option<Value> {
        Some(json!({
            "title": "Aufklärung",
            "lines": ["Im Nebel."],
            "actions": [
                { "n": "sysscout", "a": "1:1", "label": "Erkunden", "detail": "1 Spähschädel · Flug 06:53" },
                { "n": "spy", "a": "1:1:3", "label": "Ausspähen", "lock": "Erst erkunden" },
            ],
        }))
    }

    #[expect(clippy::unnecessary_wraps, reason = "the signature of a PartFn")]
    fn influence(_viewer: Viewer<'_>, _object: &ChartObject) -> Option<Value> {
        Some(json!({
            "title": "Einfluss",
            "lines": [],
            "actions": [{ "n": "open", "a": "einfluss", "label": "Einfluss öffnen" }],
        }))
    }

    #[expect(clippy::unnecessary_wraps, reason = "the signature of a PartFn")]
    fn locked_first(_viewer: Viewer<'_>, _object: &ChartObject) -> Option<Value> {
        Some(json!({
            "title": "Gesperrt",
            "actions": [
                { "n": "ring", "a": "1:1:3", "label": "Verteidigung ausbauen", "lock": "Zu wenig Adamant" },
                { "n": "open", "a": "astro", "label": "Astronomie öffnen" },
                { "n": "open", "a": "flotten", "label": "Flotten öffnen" },
            ],
        }))
    }

    #[expect(clippy::unnecessary_wraps, reason = "the signature of a PartFn")]
    fn all_locked(_viewer: Viewer<'_>, _object: &ChartObject) -> Option<Value> {
        Some(json!({
            "title": "Gesperrt",
            "actions": [
                { "n": "ring", "a": "1:1:3", "label": "Verteidigung ausbauen", "lock": "Zu wenig Adamant" },
                { "n": "spy", "a": "1:1:3", "label": "Ausspähen", "lock": "Erst erkunden" },
            ],
        }))
    }

    #[expect(clippy::unnecessary_wraps, reason = "the signature of a PartFn")]
    fn many(_viewer: Viewer<'_>, _object: &ChartObject) -> Option<Value> {
        let actions: Vec<Value> = (1..=10)
            .map(|index| json!({ "n": "open", "a": format!("w{index}"), "label": format!("Fenster {index}") }))
            .collect();
        Some(json!({ "title": "Viele", "actions": actions }))
    }

    fn param(code: &str) -> polis_core::Param {
        polis_core::Param::from_code(code).unwrap_or_else(|| panic!("the admin number {code} in params/"))
    }

    fn viewer(round: &Round) -> Viewer<'_> {
        Viewer {
            round,
            seat: PlayerId(1),
        }
    }

    #[test]
    fn the_actions_of_all_parts_are_one_list_in_part_order() {
        let round = round();
        let shown = view_with(&[scout, silent, spy, influence], viewer(&round), Some("sys:1:1")).expect("a system");
        assert_eq!(
            shown["actions"],
            json!([
                { "n": "sysscout", "a": "1:1", "label": "Erkunden", "detail": "1 Spähschädel · Flug 06:53", "main": true },
                { "n": "spy", "a": "1:1:3", "label": "Ausspähen", "lock": "Erst erkunden", "main": false },
                { "n": "open", "a": "einfluss", "label": "Einfluss öffnen", "main": false },
            ]),
            "flattened in part order, detail and lock passed through, the first unlocked is the main one"
        );
    }

    #[test]
    fn the_main_action_is_the_first_one_without_a_lock() {
        let round = round();
        let shown = view_with(&[locked_first], viewer(&round), Some("sys:1:1")).expect("a system");
        let mains: Vec<bool> = shown["actions"]
            .as_array()
            .expect("a list of actions")
            .iter()
            .map(|action| action["main"] == true)
            .collect();
        assert_eq!(mains, [false, true, false]);
        assert_eq!(shown["actions"][0]["lock"], "Zu wenig Adamant");
    }

    #[test]
    fn with_every_action_locked_there_is_no_main_one() {
        let round = round();
        let shown = view_with(&[all_locked], viewer(&round), Some("sys:1:1")).expect("a system");
        let actions = shown["actions"].as_array().expect("a list of actions");
        assert_eq!(actions.len(), 2);
        assert!(actions.iter().all(|action| action["main"] == false));
    }

    #[test]
    fn without_actions_the_list_is_empty() {
        let round = round();
        let shown = view_with(&[spy, silent], viewer(&round), Some("sys:1:1")).expect("a system");
        assert_eq!(shown["actions"], json!([]));
    }

    #[test]
    fn the_list_has_at_most_map_actions_max_entries() {
        let mut round = round();
        let shown = view_with(&[many], viewer(&round), Some("sys:1:1")).expect("a system");
        let actions = shown["actions"].as_array().expect("a list of actions");
        assert_eq!(actions.len(), 7, "the default of map.actions_max");
        assert_eq!(actions[0]["a"], "w1");
        assert_eq!(actions[6]["a"], "w7");
        round
            .settings
            .change(param("map.actions_max"), 3, GameMs(0), true)
            .expect("a live number");
        let shown = view_with(&[locked_first, many], viewer(&round), Some("sys:1:1")).expect("a system");
        let labels: Vec<&str> = shown["actions"]
            .as_array()
            .expect("a list of actions")
            .iter()
            .filter_map(|action| action["label"].as_str())
            .collect();
        assert_eq!(labels, ["Verteidigung ausbauen", "Astronomie öffnen", "Flotten öffnen"]);
    }

    #[expect(clippy::unnecessary_wraps, reason = "the signature of a PartFn")]
    fn crooked(_viewer: Viewer<'_>, _object: &ChartObject) -> Option<Value> {
        Some(json!({
            "title": "Schief",
            "actions": [
                { "n": "open", "a": "astro", "label": "Leerer Grund", "lock": "" },
                { "n": "open", "a": "flotten", "label": "Zahl", "lock": 0 },
                { "n": "open", "a": "handel", "label": "Objekt", "lock": { "grund": "x" } },
                { "n": "open", "a": "gesperrt", "label": "Nicht jetzt", "enabled": false },
                { "n": "open", "a": 5, "label": "Ohne Text als Ziel" },
                { "a": "ohne", "label": "Ohne Name" },
                { "n": "open", "a": "ohnelabel" },
            ],
        }))
    }

    #[test]
    fn a_part_that_sends_crooked_actions_gets_clean_rows() {
        let round = round();
        let shown = view_with(&[crooked], viewer(&round), Some("sys:1:1")).expect("a system");
        let actions = shown["actions"].as_array().expect("a list of actions");
        let rows: Vec<(&str, bool, Option<&str>)> = actions
            .iter()
            .map(|action| {
                (
                    action["label"].as_str().expect("a label"),
                    action["main"] == true,
                    action["lock"].as_str(),
                )
            })
            .collect();
        assert_eq!(
            rows,
            [
                ("Leerer Grund", true, None),
                ("Zahl", false, None),
                ("Objekt", false, None),
                ("Nicht jetzt", false, Some(NOT_NOW)),
            ],
            "only text locks; a row without text for n, a or label is dropped"
        );
    }

    #[test]
    fn the_main_action_keeps_its_place_when_it_lies_behind_the_cap() {
        let mut round = round();
        round
            .settings
            .change(param("map.actions_max"), 2, GameMs(0), true)
            .expect("a live number");
        let shown = view_with(&[all_locked, influence], viewer(&round), Some("sys:1:1")).expect("a system");
        let labels: Vec<(&str, bool)> = shown["actions"]
            .as_array()
            .expect("a list of actions")
            .iter()
            .map(|action| (action["label"].as_str().expect("a label"), action["main"] == true))
            .collect();
        assert_eq!(labels, [("Verteidigung ausbauen", false), ("Einfluss öffnen", true)]);
    }

    #[test]
    fn the_map_has_the_numbers_of_the_quick_actions() {
        for (code, default, lowest, highest) in [("map.actions_max", 7, 1, 24), ("map.long_press_ms", 500, 100, 5000)] {
            let spec = param(code).spec();
            assert_eq!(spec.system, "map", "{code}");
            assert_eq!(
                (spec.default, spec.lowest, spec.highest, spec.live),
                (default, lowest, highest, true),
                "{code}"
            );
        }
        // the numbers of the map reach the browser with the chart
        let round = round();
        let chart = crate::http::handlers::game::chart_view(&round, Some(PlayerId(1)));
        assert_eq!(chart["numbers"]["map.long_press_ms"], 500);
        assert_eq!(chart["numbers"]["map.actions_max"], 7);
    }
}
