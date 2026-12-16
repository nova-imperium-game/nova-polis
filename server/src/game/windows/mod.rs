//! The windows of the game on the server: what a window shows (`GET
//! /fenster/{key}`) and which command an action in it stands for (`POST
//! /handeln`). Every system adds one line to [`SYSTEMS`]
//! (okf/architecture/shell.md).

use polis_core::{Command, PlayerId};
use serde_json::Value;

use crate::game::Round;

pub mod battle;
pub mod captains;
pub mod fleets;
pub mod gates;
pub mod ground;
pub mod guilds;
pub mod hanse;
pub mod houses;
pub mod influence;
pub mod intel;
pub mod marque;
pub mod missions;
pub mod monuments;
pub mod mother;
pub mod outside;
pub mod politics;
pub mod research;
pub mod trade;
pub mod trade_map;
pub mod union;
pub mod universe;

/// Who looks: the round as it stands and the seat of the player.
#[derive(Clone, Copy, Debug)]
pub struct Viewer<'round> {
    /// The round, read now.
    pub round: &'round Round,
    /// The seat of the player.
    pub seat: PlayerId,
}

/// What a player asks in a window: the action (`data-n`) and its argument
/// (`data-a`).
#[derive(Clone, Copy, Debug)]
pub struct Action<'text> {
    /// The window the action sits in.
    pub window: &'text str,
    /// What (`data-n`).
    pub name: &'text str,
    /// On what (`data-a`).
    pub argument: &'text str,
}

/// The view of a window; `None` when the key is not this system's.
pub type ViewFn = fn(Viewer<'_>, &str, Option<&str>) -> Option<Value>;

/// The command an action stands for: `None` when not this system's, an
/// error text when the action is not possible.
pub type ActFn = fn(Viewer<'_>, Action<'_>) -> Option<Result<Command, String>>;

/// The windows of one system.
#[derive(Clone, Copy, Debug)]
pub struct WindowSystem {
    /// The window keys: exact, or a prefix that ends with `:`.
    pub keys: &'static [&'static str],
    /// What a window shows.
    pub view: ViewFn,
    /// What an action does.
    pub action: ActFn,
}

/// Every system with windows. A system adds one line.
pub const SYSTEMS: &[WindowSystem] = &[
    crate::game::map::WINDOWS,
    crate::game::account::WINDOWS,
    WindowSystem {
        keys: universe::KEYS,
        view: universe::view,
        action: universe::action,
    },
    WindowSystem {
        keys: ground::KEYS,
        view: ground::view,
        action: ground::action,
    },
    WindowSystem {
        keys: politics::KEYS,
        view: politics::view,
        action: politics::action,
    },
    WindowSystem {
        keys: trade::KEYS,
        view: trade::view,
        action: trade::action,
    },
    WindowSystem {
        keys: missions::KEYS,
        view: missions::view,
        action: missions::action,
    },
    WindowSystem {
        keys: guilds::KEYS,
        view: guilds::view,
        action: guilds::action,
    },
    WindowSystem {
        keys: intel::KEYS,
        view: intel::view,
        action: intel::action,
    },
    WindowSystem {
        keys: research::KEYS,
        view: research::view,
        action: research::action,
    },
    WindowSystem {
        keys: gates::KEYS,
        view: gates::view,
        action: gates::action,
    },
    WindowSystem {
        keys: houses::KEYS,
        view: houses::view,
        action: houses::action,
    },
    WindowSystem {
        keys: influence::KEYS,
        view: influence::view,
        action: influence::action,
    },
    WindowSystem {
        keys: fleets::KEYS,
        view: fleets::view,
        action: fleets::action,
    },
    WindowSystem {
        keys: battle::KEYS,
        view: battle::view,
        action: battle::action,
    },
    WindowSystem {
        keys: union::KEYS,
        view: union::view,
        action: union::action,
    },
    WindowSystem {
        keys: mother::KEYS,
        view: mother::view,
        action: mother::action,
    },
    WindowSystem {
        keys: captains::KEYS,
        view: captains::view,
        action: captains::action,
    },
    WindowSystem {
        keys: marque::KEYS,
        view: marque::view,
        action: marque::action,
    },
];

fn owns(system: &WindowSystem, window_key: &str) -> bool {
    system
        .keys
        .iter()
        .any(|owned| *owned == window_key || (owned.ends_with(':') && window_key.starts_with(owned)))
}

/// The view of the window `key` for `viewer`, if a system has it.
#[must_use]
pub fn view(viewer: Viewer<'_>, window_key: &str, argument: Option<&str>) -> Option<Value> {
    view_in(SYSTEMS, viewer, window_key, argument)
}

/// The command of an action, if a system has its window.
#[must_use]
pub fn perform(viewer: Viewer<'_>, action: Action<'_>) -> Option<Result<Command, String>> {
    perform_in(SYSTEMS, viewer, action)
}

fn view_in(systems: &[WindowSystem], viewer: Viewer<'_>, window_key: &str, argument: Option<&str>) -> Option<Value> {
    systems
        .iter()
        .filter(|system| owns(system, window_key))
        .find_map(|system| (system.view)(viewer, window_key, argument))
}

fn perform_in(systems: &[WindowSystem], viewer: Viewer<'_>, action: Action<'_>) -> Option<Result<Command, String>> {
    systems
        .iter()
        .filter(|system| owns(system, action.window))
        .find_map(|system| (system.action)(viewer, action))
}

#[cfg(test)]
mod tests {
    use super::*;
    use polis_core::{Act, System};
    use serde_json::json;

    #[expect(clippy::unnecessary_wraps, reason = "the signature of a ViewFn")]
    fn shown(_viewer: Viewer<'_>, window_key: &str, argument: Option<&str>) -> Option<Value> {
        Some(json!({ "key": window_key, "arg": argument }))
    }

    #[expect(clippy::unnecessary_wraps, reason = "the signature of an ActFn")]
    fn acted(_viewer: Viewer<'_>, action: Action<'_>) -> Option<Result<Command, String>> {
        Some(Ok(Command::Act(Act {
            system: System::Trade,
            verb: action.name.to_owned(),
        })))
    }

    const TEST: &[WindowSystem] = &[WindowSystem {
        keys: &["boerse", "world:"],
        view: shown,
        action: acted,
    }];

    #[test]
    fn a_window_belongs_to_its_key_or_prefix() {
        let system = TEST[0];
        assert!(owns(&system, "boerse"));
        assert!(owns(&system, "world:aur:bauen"));
        assert!(!owns(&system, "boersen"));
        assert!(!owns(&system, "world"));
    }

    #[test]
    fn view_and_act_go_to_the_owner_only() {
        let round = crate::game::Round::for_tests();
        let viewer = Viewer {
            round: &round,
            seat: PlayerId(1),
        };
        assert_eq!(
            view_in(TEST, viewer, "world:aur:bauen", Some("x")),
            Some(json!({ "key": "world:aur:bauen", "arg": "x" }))
        );
        assert_eq!(view_in(TEST, viewer, "tore", None), None);
        let action = Action {
            window: "tore",
            name: "go",
            argument: "",
        };
        assert!(perform_in(TEST, viewer, action).is_none());
        let action = Action {
            window: "boerse",
            name: "tauschen",
            argument: "",
        };
        assert!(matches!(perform_in(TEST, viewer, action), Some(Ok(Command::Act(_)))));
    }
}
