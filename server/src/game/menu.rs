//! The menu by stage (okf/features/v3-progressive-disclosure.md): every entry
//! of `resources/js/shell/menu.ts` belongs to a stage. Below its stage it is
//! hidden; with the option „Alles zeigen“ it is greyed out and names what
//! opens it. Research, size and events open the stages, the focus of a player
//! never locks (catalogue L-01).

use polis_core::stages::{self, BETWEEN, COLONIES, CONTACT, COORDINATES, FLIGHT, LANDING, SHIELD, Shown};
use polis_core::{Param, PlayerId};
use serde_json::{Value, json};

use crate::game::Round;
use crate::game::notices;

/// The mark under which the option of an account is kept.
const OPTION: &str = "option:alles-zeigen";
/// The value of the mark when the option is on.
pub const ON: &str = "an";
/// The value of the mark when the option is off.
pub const OFF: &str = "aus";

/// The stage of every window of the menu [V]: the first start keeps the
/// Kommando, research and the account; the rest follows the table of the
/// first hours.
pub const ENTRIES: &[(&str, usize)] = &[
    ("cmd", LANDING),
    ("research", LANDING),
    ("konto", LANDING),
    ("welten", COORDINATES),
    ("lagebild", COORDINATES),
    ("lex", COORDINATES),
    ("rundgang", COORDINATES),
    ("news", COORDINATES),
    ("profil", COORDINATES),
    ("archiv", COORDINATES),
    ("reich", COORDINATES),
    ("werft", FLIGHT),
    ("flotten", FLIGHT),
    ("aufklaerung", FLIGHT),
    ("ziele", FLIGHT),
    ("herold", CONTACT),
    ("gilde", CONTACT),
    ("soziales", CONTACT),
    ("missionen", CONTACT),
    ("inventar", CONTACT),
    ("highscore", CONTACT),
    ("erfolge", CONTACT),
    ("boerse", COLONIES),
    ("handel", COLONIES),
    ("waren", COLONIES),
    ("handelshaus", COLONIES),
    ("hanse", COLONIES),
    ("tabellen", COLONIES),
    ("verwalt", COLONIES),
    ("hof", COLONIES),
    ("politik", COLONIES),
    ("rat", COLONIES),
    ("chronik", COLONIES),
    ("einfluss", COLONIES),
    ("spuren", COLONIES),
    ("tore", SHIELD),
    ("verband", SHIELD),
    ("kaperbriefe", SHIELD),
    ("landkrieg", SHIELD),
    ("mutter", BETWEEN),
    ("ord", BETWEEN),
];

/// The parts of the page outside the menu, by the stage that opens them.
const HEADER: &[(&str, usize)] = &[
    ("astro", COORDINATES),
    ("archive", COORDINATES),
    ("home", COORDINATES),
    ("band", COORDINATES),
    ("map", COORDINATES),
];

/// Whether the account has turned „Alles zeigen“ on.
///
/// # Errors
///
/// Fails when the store does.
pub async fn show_all(user: u64) -> laravel::Result<bool> {
    Ok(notices::marks(user).await?.get(OPTION).is_some_and(|mark| mark == ON))
}

/// Turns the option of the account on or off.
///
/// # Errors
///
/// Fails when the store does.
pub async fn set_show_all(user: u64, enabled: bool) -> laravel::Result<()> {
    notices::mark(user, OPTION, if enabled { ON } else { OFF }).await
}

/// The stage of `seat`: derived from the facts, raised to the floor of the round.
#[must_use]
pub fn stage(round: &Round, seat: PlayerId) -> usize {
    let moment = round.game_time();
    let derived = stages::stage_of(&round.world_now(), seat, &round.settings, moment);
    stages::with_floor(derived, round.settings.value(Param::StageFloor, moment))
}

/// The prop `menu` of the game page: the stage, the option and the state of
/// every entry with its reason.
#[must_use]
pub fn view(round: &Round, seat: PlayerId, show_all: bool) -> Value {
    let moment = round.game_time();
    let reached = stage(round, seat);
    let entries: Vec<Value> = ENTRIES
        .iter()
        .map(|(key, entry)| {
            let state = stages::shown(*entry, reached, show_all);
            let reason = (state != Shown::Open).then(|| stages::reason(*entry, &round.settings, moment));
            let word = match state {
                Shown::Open => "open",
                Shown::Locked => "locked",
                Shown::Hidden => "hidden",
            };
            json!({ "key": key, "stage": entry, "state": word, "reason": reason })
        })
        .collect();
    let header: serde_json::Map<String, Value> = HEADER
        .iter()
        .map(|(part, entry)| ((*part).to_owned(), json!(*entry <= reached)))
        .collect();
    json!({
        "stage": reached,
        "stage_name": stages::name(reached),
        "show_all": show_all,
        "entries": entries,
        "header": header,
    })
}
