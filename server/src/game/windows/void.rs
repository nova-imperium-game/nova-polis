//! The detail window `auswahl` for the places in the void: the black holes
//! and the Aschenkrone (okf/features/v3-study-ideas.md §2). They only tell
//! what they are; routes and expeditions come with later parts.

use polis_core::chart::{ChartObject, Kind};
use polis_core::void::{ASH_ART, CORE_ART, GULF_ART};
use serde_json::{Value, json};

use crate::game::windows::Viewer;

/// The window part of a mark `kern`, `schlund` or `aschenkrone`: its name and
/// one line of what it is.
#[must_use]
pub fn selection(_viewer: Viewer<'_>, object: &ChartObject) -> Option<Value> {
    let Kind::Mark(art) = &object.kind else {
        return None;
    };
    let line = match art.as_str() {
        CORE_ART => "Ein Schwarzes Loch im Kern der Galaxie, um das ihre Sterne kreisen.",
        GULF_ART => "Ein Schwarzes Loch zwischen den Galaxien. Wer hineinschaut, sieht nichts zurückkommen.",
        ASH_ART => "Der Rest einer Supernova am Rand der bekannten Welt. Hier hört man Stimmen.",
        _ => return None,
    };
    Some(json!({
        "title": object.name,
        "lines": [line],
        "actions": [],
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Round;
    use polis_core::PlayerId;

    fn mark(art: &str) -> ChartObject {
        ChartObject {
            kind: Kind::Mark(art.to_owned()),
            path: art.to_owned(),
            parent: None,
            pos_x: 0,
            pos_y: 0,
            radius: 1,
            extent: 1,
            orbit: 0,
            angle_step: 0,
            name: "Der Schlund".to_owned(),
            owned: false,
            known: true,
        }
    }

    #[test]
    fn the_places_in_the_void_tell_what_they_are() {
        let round = Round::for_tests();
        let viewer = Viewer {
            round: &round,
            seat: PlayerId(1),
        };
        for (art, word) in [
            (CORE_ART, "Kern"),
            (GULF_ART, "zwischen den Galaxien"),
            (ASH_ART, "Supernova"),
        ] {
            let part = selection(viewer, &mark(art)).unwrap();
            assert_eq!(part["title"], "Der Schlund");
            assert!(part["lines"][0].as_str().unwrap().contains(word), "{art}");
            assert_eq!(part["actions"], json!([]));
        }
        assert_eq!(selection(viewer, &mark("gurtel")), None);
        let mut system = mark(CORE_ART);
        system.kind = Kind::System;
        assert_eq!(selection(viewer, &system), None);
    }

    #[test]
    fn the_window_of_the_map_answers_for_a_place_in_the_void() {
        use polis_core::{Command, GameMs};
        let mut round = Round::for_tests();
        round.clock.frozen = Some(GameMs(0));
        round
            .world
            .apply(&round.settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .unwrap();
        round.world.research.realms.entry(PlayerId(1)).or_default().astronomy =
            polis_core::research::astronomy::cluster_level();
        let viewer = Viewer {
            round: &round,
            seat: PlayerId(1),
        };
        let shown = (crate::game::map::WINDOWS.view)(viewer, crate::game::map::SELECTION, Some("schlund:schlund:1-2"))
            .expect("the Schlund is on the map");
        assert_eq!(shown["name"], "Der Schlund");
        assert_eq!(shown["parts"][0]["title"], "Der Schlund");
        assert!(
            shown["parts"][0]["lines"][0]
                .as_str()
                .unwrap()
                .contains("zwischen den Galaxien")
        );
    }
}
