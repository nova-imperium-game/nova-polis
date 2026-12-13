//! The power from outside in the window `auswahl` of the map (§43,
//! okf/features/power-from-outside.md): where it comes from, what makes it
//! stronger, how strong it is, when it reaches the realm, what to do.

use polis_core::chart::{ChartObject, Kind};
use polis_core::outside;
use serde_json::{Value, json};

use super::Viewer;
use crate::game::notices;

/// The window of the missions, the way to fight it.
const MISSIONS: &str = "missionen";

/// What the window `auswahl` says about the power from outside.
#[must_use]
pub fn selection(viewer: Viewer<'_>, object: &ChartObject) -> Option<Value> {
    if object.kind != Kind::Mark(outside::ART.to_owned()) || object.path != outside::PATH {
        return None;
    }
    let round = viewer.round;
    let moment = round.game_time();
    let strength = outside::strength(&round.world, &round.settings, moment)?;
    let arrival = outside::reaches(&round.world, &round.settings, moment, viewer.seat).map_or_else(
        || "Wann sie dein Reich erreicht, weißt du ohne Hauptwelt nicht.".to_owned(),
        |reached| {
            format!(
                "Sie erreicht deine Hauptwelt {}.",
                notices::in_label(reached.0 - moment.0)
            )
        },
    );
    Some(json!({
        "title": "Der Sturm von außen",
        "lines": [
            "Sie kommt von jenseits der Grenze des Bekannten und rollt auf die Galaxien zu.",
            "Jede Welt, die fällt, macht sie stärker.",
            format!("Stärke: {strength} % eines großen Reiches"),
            arrival,
            "Allein hält ihr niemand stand: Bündnisse, die Expedition zum Auge oder der Kampf um Beute und Ruhm.",
        ],
        "actions": [{ "n": "open", "a": MISSIONS, "label": "Missionen öffnen" }],
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Round;
    use polis_core::outside::Storm;
    use polis_core::{Command, GameMs, PlayerId};

    #[test]
    fn the_power_says_where_it_comes_from_and_when_it_arrives() {
        let mut round = Round::for_tests();
        round.clock.frozen = Some(GameMs(0));
        round
            .world
            .apply(&round.settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        let viewer = |round: &Round, seat: u32| -> Option<String> {
            let chart = crate::game::map::chart_of(round, Some(PlayerId(seat)));
            let mark = chart.objects.iter().find(|object| object.path == outside::PATH)?;
            let viewer = Viewer {
                round,
                seat: PlayerId(seat),
            };
            selection(viewer, mark).map(|part| part.to_string())
        };
        assert_eq!(viewer(&round, 1), None, "not there yet");
        round.world.storm = Some(Storm {
            appeared: GameMs(0),
            fallen: 1,
        });
        let part = viewer(&round, 1).unwrap();
        for wanted in [
            "jenseits der Grenze des Bekannten",
            "Jede Welt, die fällt",
            "Stärke: 145 %",
            "Hauptwelt in ",
            "Missionen öffnen",
            "missionen",
        ] {
            assert!(part.contains(wanted), "{wanted} in {part}");
        }
        assert!(viewer(&round, 2).unwrap().contains("ohne Hauptwelt"));
        let chart = crate::game::map::chart_of(&round, Some(PlayerId(1)));
        let galaxy = chart.objects.iter().find(|object| object.kind == Kind::Galaxy).unwrap();
        let viewer = Viewer {
            round: &round,
            seat: PlayerId(1),
        };
        assert!(selection(viewer, galaxy).is_none());
        let mut other = galaxy.clone();
        other.kind = Kind::Mark(outside::ART.to_owned());
        assert!(selection(viewer, &other).is_none(), "another thing");
    }
}
