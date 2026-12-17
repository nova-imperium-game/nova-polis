//! The window „Soziales“ (okf/features/friends.md): the friends of the realm,
//! the offers it got and sent, and the realms it knows to name. Friends are
//! a group a Dyson swarm can feed (§12). Messages and the block list are not
//! built.

use std::collections::BTreeSet;

use polis_core::friends::Order;
use polis_core::{Command, PlayerId, World};
use serde_json::{Value, json};

use super::missions::{line_of, press, section};
use super::universe::Line;
use super::{Action, Viewer};

/// The window keys.
pub const KEYS: &[&str] = &["soziales"];

/// Name a realm as a friend (`data-a` = its seat).
pub const NAME: &str = "freund";
/// End a friendship or an offer (`data-a` = the seat).
pub const DROP: &str = "freund-weg";

fn named(text: String, note: &str, buttons: Vec<super::universe::Button>) -> Line {
    Line {
        buttons,
        ..line_of(text, note)
    }
}

/// The realms `seat` knows to name: those with a world in a system where it
/// has one, and the members of its guild.
fn known(world: &World, seat: PlayerId) -> BTreeSet<PlayerId> {
    let systems: BTreeSet<_> = world
        .universe
        .worlds_of(seat)
        .map(|(place, _)| place.system_ref())
        .collect();
    let neighbours = world
        .universe
        .planets
        .iter()
        .filter(|(place, _)| systems.contains(&place.system_ref()))
        .filter_map(|(_, planet)| planet.owner);
    let guild = polis_core::guilds::guild_of(world, seat)
        .and_then(|id| world.guilds.get(&id))
        .into_iter()
        .flat_map(|guild| guild.members.keys().copied());
    neighbours.chain(guild).filter(|other| *other != seat).collect()
}

/// What the window shows.
#[must_use]
pub fn view(viewer: Viewer<'_>, window_key: &str, _tab: Option<&str>) -> Option<Value> {
    if !KEYS.contains(&window_key) {
        return None;
    }
    let round = viewer.round;
    let world = round.world_now();
    let seat = viewer.seat;
    let friends = world.friends.friends_of(seat);
    let asking = world.friends.asking(seat);
    let asked = world.friends.asked(seat);
    let name = |other: PlayerId| round.name_of(other);
    let mut lines: Vec<Line> = friends
        .iter()
        .map(|other| {
            named(
                name(*other),
                "Freund",
                vec![press("Freundschaft beenden", DROP, other.0.to_string(), true)],
            )
        })
        .collect();
    if lines.is_empty() {
        lines.push(line_of("Noch keine Freunde.", ""));
    }
    let mut sections = vec![section(&format!("FREUNDE ({})", friends.len()), lines)];
    if !asking.is_empty() {
        let offers = asking
            .iter()
            .map(|other| {
                named(
                    format!("{} möchte dein Freund sein", name(*other)),
                    "",
                    vec![
                        press("Annehmen", NAME, other.0.to_string(), true),
                        press("Ablehnen", DROP, other.0.to_string(), true),
                    ],
                )
            })
            .collect();
        sections.push(section("ANFRAGEN", offers));
    }
    if !asked.is_empty() {
        let waiting = asked
            .iter()
            .map(|other| {
                named(
                    format!("Anfrage an {}", name(*other)),
                    "wartet auf Antwort",
                    vec![press("Zurückziehen", DROP, other.0.to_string(), true)],
                )
            })
            .collect();
        sections.push(section("GESENDET", waiting));
    }
    let strangers: Vec<Line> = known(&world, seat)
        .into_iter()
        .filter(|other| !friends.contains(other) && !asking.contains(other) && !asked.contains(other))
        .map(|other| {
            named(
                name(other),
                "",
                vec![press("Anfrage senden", NAME, other.0.to_string(), true)],
            )
        })
        .collect();
    if !strangers.is_empty() {
        sections.push(section("BEKANNTE REICHE", strangers));
    }
    sections.push(section(
        "WAS FREUNDE BRINGEN",
        vec![line_of(
            "Freund ist, wer sich gegenseitig genannt hat.",
            "Gibst du die Energie deines Dyson-Schwarms für Freunde frei, bekommen ihre Welten in deinem System sie. Bekannt sind dir Reiche in deinen Systemen und deine Gilde.",
        )],
    ));
    Some(json!({ "title": "Soziales", "sections": sections }))
}

/// The command an action stands for.
#[must_use]
pub fn action(viewer: Viewer<'_>, action: Action<'_>) -> Option<Result<Command, String>> {
    if !KEYS.contains(&action.window) || ![NAME, DROP].contains(&action.name) {
        return None;
    }
    let Ok(seat) = action.argument.parse() else {
        return Some(Err(format!("Unbekanntes Reich: {}", action.argument)));
    };
    let (player, other) = (viewer.seat, PlayerId(seat));
    Some(Ok(Command::Friends(if action.name == NAME {
        Order::Name { player, other }
    } else {
        Order::Drop { player, other }
    })))
}

/// The log line of an event of friends.
#[must_use]
pub fn describe(round: &crate::game::Round, happened: &polis_core::friends::Happened) -> (&'static str, String) {
    use polis_core::friends::Happened;
    let text = match *happened {
        Happened::Named { player, other, mutual } => format!(
            "{} nennt {} als Freund{}",
            round.name_of(player),
            round.name_of(other),
            if mutual { ", jetzt befreundet" } else { "" }
        ),
        Happened::Dropped { player, other } => format!(
            "{} beendet die Freundschaft mit {}",
            round.name_of(player),
            round.name_of(other)
        ),
    };
    ("Freunde", text)
}

#[cfg(test)]
mod tests {
    use polis_core::GameMs;

    use super::*;
    use crate::game::Round;

    fn round() -> Round {
        let mut round = Round::for_tests();
        round.clock.frozen = Some(GameMs(0));
        for name in ["Lea", "Nox", "Kaltmark"] {
            round
                .world
                .apply(&round.settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        let capital = round.world.players[&PlayerId(1)].capital.unwrap();
        let neighbour = round
            .world
            .universe
            .planets
            .keys()
            .copied()
            .find(|place| place.system_ref() == capital.system_ref() && *place != capital)
            .unwrap();
        round.world.universe.grant(neighbour, Some(PlayerId(2)));
        round
    }

    fn shown(round: &Round, seat: u32) -> String {
        let viewer = Viewer {
            round,
            seat: PlayerId(seat),
        };
        view(viewer, "soziales", None).unwrap().to_string()
    }

    fn press_on(round: &mut Round, seat: u32, name: &str, other: &str) {
        let viewer = Viewer {
            round,
            seat: PlayerId(seat),
        };
        let pressed = Action {
            window: "soziales",
            name,
            argument: other,
        };
        let command = action(viewer, pressed).unwrap().unwrap();
        let settings = round.settings.clone();
        round.world.apply(&settings, GameMs(0), &command).unwrap();
    }

    #[test]
    fn a_neighbour_is_asked_accepts_and_is_a_friend() {
        let mut round = round();
        let first = shown(&round, 1);
        assert!(first.contains("FREUNDE (0)") && first.contains("Noch keine Freunde."));
        assert!(first.contains("BEKANNTE REICHE") && first.contains("Nox"), "{first}");
        assert!(!first.contains("Kaltmark"), "a stranger far away is not known");
        let found = polis_core::guilds::Order::Found {
            player: PlayerId(1),
            name: "Eisenbund".to_owned(),
            sigil: "EIS".to_owned(),
            doctrine: polis_core::guilds::Doctrine::Hanse,
        };
        let join = polis_core::guilds::Order::Join {
            player: PlayerId(3),
            guild: polis_core::guilds::GuildId(1),
        };
        for seat in [PlayerId(1), PlayerId(2), PlayerId(3)] {
            polis_core::research::teach(&mut round.world, seat, polis_core::research::Tech::Communication3);
        }
        let settings = round.settings.clone();
        for order in [found, join] {
            round.world.apply(&settings, GameMs(0), &Command::Guild(order)).unwrap();
        }
        assert!(shown(&round, 1).contains("Kaltmark"), "a member of the guild is known");
        press_on(&mut round, 1, NAME, "2");
        assert!(shown(&round, 1).contains("Anfrage an Nox"));
        let offer = shown(&round, 2);
        assert!(offer.contains("Lea möchte dein Freund sein"), "{offer}");
        press_on(&mut round, 2, NAME, "1");
        let both = shown(&round, 1);
        assert!(
            both.contains("FREUNDE (1)") && both.contains("Freundschaft beenden"),
            "{both}"
        );
        let known = both.split("BEKANNTE REICHE").nth(1).unwrap();
        assert!(
            known.contains("Kaltmark") && !known.contains("Nox"),
            "a friend is no stranger"
        );
        press_on(&mut round, 2, DROP, "1");
        assert!(shown(&round, 1).contains("FREUNDE (0)"));
        let (_, text) = describe(
            &round,
            &polis_core::friends::Happened::Named {
                player: PlayerId(1),
                other: PlayerId(2),
                mutual: true,
            },
        );
        assert_eq!(text, "Lea nennt Nox als Freund, jetzt befreundet");
    }

    #[test]
    fn only_its_own_actions_with_a_seat_count() {
        let round = round();
        let viewer = Viewer {
            round: &round,
            seat: PlayerId(1),
        };
        let pressed = |window, name, argument| Action { window, name, argument };
        assert!(action(viewer, pressed("gilde", NAME, "2")).is_none());
        assert!(action(viewer, pressed("soziales", "open", "2")).is_none());
        assert!(action(viewer, pressed("soziales", NAME, "Nox")).unwrap().is_err());
        assert_eq!(
            action(viewer, pressed("soziales", DROP, "2")).unwrap(),
            Ok(Command::Friends(Order::Drop {
                player: PlayerId(1),
                other: PlayerId(2)
            }))
        );
        assert!(view(viewer, "gilde", None).is_none());
    }
}
