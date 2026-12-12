//! The map of a player (okf/architecture/map.md): the chart of the round as
//! the player sees it, and the detail window `auswahl` of what was picked on
//! the map. The systems fill the window per kind of object later.

use polis_core::PlayerId;
use polis_core::chart::{self, Chart, Kind};
use serde_json::{Value, json};

use crate::game::Round;
use crate::game::windows::{Action, Viewer, WindowSystem};
use polis_core::Command;

/// The key of the detail window of the map (the `#sel` of the study).
pub const SELECTION: &str = "auswahl";

/// The map of `seat`; a guest sees it without a home. The numbers of the
/// test universe (`chart.*`) change only between rounds, so the game time of
/// the last settled tick reads them.
#[must_use]
pub fn chart_of(round: &Round, seat: Option<PlayerId>) -> Chart {
    let seats: Vec<PlayerId> = round.world.players.keys().copied().collect();
    let seed = u64::try_from(round.id).unwrap_or_default();
    chart::sample(&round.settings, round.world.settled, seed, &seats, seat)
}

fn kind_label(kind: Kind) -> &'static str {
    match kind {
        Kind::Galaxy => "Galaxie",
        Kind::System => "Sternsystem",
        Kind::Planet => "Welt",
    }
}

/// What the window `auswahl` shows for the target `<art>:<id>`.
fn view(viewer: Viewer<'_>, _window: &str, argument: Option<&str>) -> Option<Value> {
    let (kind, path) = argument?.split_once(':')?;
    let chart = chart_of(viewer.round, Some(viewer.seat));
    let object = chart
        .objects
        .into_iter()
        .find(|object| object.path == path && serde_json::to_value(object.kind).ok() == Some(json!(kind)))?;
    let parent = object.parent.clone();
    Some(json!({
        "target": format!("{kind}:{path}"),
        "name": object.name,
        "kind": kind_label(object.kind),
        "path": object.path,
        "parent": parent,
        "owned": object.owned,
    }))
}

/// The window has no actions of its own yet.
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

    #[test]
    fn the_selection_names_the_object() {
        let round = Round::for_tests();
        let viewer = Viewer {
            round: &round,
            seat: PlayerId(1),
        };
        let shown = view(viewer, SELECTION, Some("sys:1:5")).expect("a system");
        assert_eq!(shown["name"], "System 1:5");
        assert_eq!(shown["kind"], "Sternsystem");
        assert_eq!(shown["parent"], "1");
        assert_eq!(
            view(viewer, SELECTION, Some("gal:1")).expect("a galaxy")["kind"],
            "Galaxie"
        );
        assert_eq!(
            view(viewer, SELECTION, Some("planet:1:5:1")).expect("a world")["kind"],
            "Welt"
        );
        assert_eq!(view(viewer, SELECTION, Some("sys:9:9")), None);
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
}
