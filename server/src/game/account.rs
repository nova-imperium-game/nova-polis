//! The window „Einstellungen und Konto“ (`konto`). Sound is kept by each
//! device itself; the window gets the levels it chooses from (`sound.*`), so
//! a change in the admin panel reaches it with the next load.

use polis_core::{Command, Param};
use serde_json::{Value, json};

use crate::game::windows::{Action, Viewer, WindowSystem};

/// The key of the window.
pub const ACCOUNT: &str = "konto";

#[expect(clippy::unnecessary_wraps, reason = "the signature of a ViewFn")]
fn view(viewer: Viewer<'_>, _window: &str, _argument: Option<&str>) -> Option<Value> {
    let numbers: serde_json::Map<String, Value> = Param::ALL
        .iter()
        .filter(|param| param.spec().system == "sound")
        .map(|param| (param.spec().code.to_owned(), json!(viewer.round.value(*param))))
        .collect();
    Some(json!({ "numbers": numbers }))
}

/// Every setting of the window stays on the device; nothing goes to the rules.
fn no_action(_viewer: Viewer<'_>, _action: Action<'_>) -> Option<Result<Command, String>> {
    None
}

/// The window of the account.
pub const WINDOWS: WindowSystem = WindowSystem {
    keys: &[ACCOUNT],
    view,
    action: no_action,
};
