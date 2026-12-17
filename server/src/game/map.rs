//! The map of a player (okf/architecture/map.md): the chart of the round as
//! the player sees it, and the detail window `auswahl` of what was picked on
//! the map. Every system that has something to say about a picked object adds
//! one line to [`SELECTION_PARTS`]; its actions go through the register of
//! the windows with the key `auswahl`.

use polis_core::chart::{self, Chart, ChartObject, Kind};
use polis_core::{Command, PlayerId};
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
    crate::game::windows::gates::selection_part,
    crate::game::windows::intel::selection,
    crate::game::windows::ground::selection,
    crate::game::windows::battle::selection,
];

/// The map of `seat`; a guest sees every system in the fog. The numbers of
/// the drawing (`chart.*`) are read at the last settled tick.
#[must_use]
pub fn chart_of(round: &Round, seat: Option<PlayerId>) -> Chart {
    chart::chart(&round.world, &round.settings, round.world.settled, seat)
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
        .into_iter()
        .find(|object| object.path == path && art_of(&object.kind) == kind)?;
    let parts: Vec<Value> = parts.iter().filter_map(|part| part(viewer, &object)).collect();
    Some(json!({
        "target": format!("{kind}:{path}"),
        "name": object.name,
        "kind": kind_label(&object.kind),
        "path": object.path,
        "parent": object.parent,
        "owned": object.owned,
        "fog": !object.known,
        "parts": parts,
    }))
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
}
