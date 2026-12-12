//! The log of scouting and espionage: the German sentence of each event for
//! the admin log and the feed (okf/features/intel.md).

use polis_core::PlayerId;
use polis_core::intel::{Guard, IntelEvent, Target};

use crate::game::Round;

fn target_text(round: &Round, target: Target) -> String {
    let name = |place| {
        round
            .world
            .universe
            .planets
            .get(&place)
            .map_or_else(|| format!("{place}"), |planet| planet.name.clone())
    };
    match target {
        Target::System(system) => format!("System {system} zu erkunden"),
        Target::World(place) => format!("{} auszuspähen", name(place)),
        Target::Chart(place) => format!("die Sternkarte auf {} zu stehlen", name(place)),
    }
}

/// The action and the sentence of an event of scouting.
#[must_use]
pub fn describe(round: &Round, event: &IntelEvent) -> (&'static str, String) {
    match event {
        IntelEvent::ProbeSent {
            player, target, cost, ..
        } => (
            "Aufklärung",
            format!(
                "{} schickt einen Spähschädel, um {} ({cost} Adamant)",
                round.name_of(*player),
                target_text(round, *target)
            ),
        ),
        IntelEvent::Guarded { player, guard, cost } => (
            "Abwehr",
            format!(
                "{} stellt die Abwehr auf {} ({cost} Adamant)",
                round.name_of(*player),
                match guard {
                    Guard::Off => "Aus",
                    Guard::Watch => "Wachen",
                    Guard::Deceive => "Täuschen",
                }
            ),
        ),
        IntelEvent::ChartGiven {
            player,
            receiver,
            systems,
        } => (
            "Sternkarte",
            format!(
                "{} gibt {} die Sternkarte ({systems} neue Systeme)",
                round.name_of(*player),
                round.name_of(*receiver)
            ),
        ),
        IntelEvent::TraceShared { player, trace, renown } => (
            "Spur",
            format!(
                "{} trägt die Spur „{trace}“ in die Spurenkarte ein (+{renown} Ansehen)",
                round.name_of(*player)
            ),
        ),
    }
}

/// The realm that acted.
#[must_use]
pub fn actor(event: &IntelEvent) -> PlayerId {
    match event {
        IntelEvent::ProbeSent { player, .. }
        | IntelEvent::Guarded { player, .. }
        | IntelEvent::ChartGiven { player, .. }
        | IntelEvent::TraceShared { player, .. } => *player,
    }
}
