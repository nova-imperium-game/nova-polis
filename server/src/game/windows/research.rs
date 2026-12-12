//! The windows of research and Astronomie, the Kommandozentrale, the tour
//! and the notices of the universe (okf/features/research-astronomy.md).

use polis_core::research::Happened;

use crate::game::Round;

/// The log line of an event of research.
#[must_use]
pub fn describe(round: &Round, happened: &Happened) -> (&'static str, String) {
    let actor = round.name_of(happened.player());
    match happened {
        Happened::Started { project, price, .. } => (
            "Forschung",
            format!(
                "{actor} beginnt {} für {} Adamant und {} Psikristall",
                project.label(),
                price.adamant,
                price.psikristall
            ),
        ),
        Happened::GoalSet { tech, .. } => (
            "Forschung",
            tech.map_or_else(
                || format!("{actor} löscht das Forschungsziel"),
                |tech| format!("{actor} setzt das Forschungsziel {}", tech.name()),
            ),
        ),
        Happened::SwarmRaising {
            system, level, price, ..
        } => (
            "Monument",
            format!(
                "{actor} baut den Dyson-Schwarm bei {system} auf Stufe {level} für {} Adamant und {} Psikristall",
                price.adamant, price.psikristall
            ),
        ),
        Happened::Shared { group, released, .. } => (
            "Monument",
            format!(
                "{actor} {} die Energie des Dyson-Schwarms für {}",
                if *released { "gibt" } else { "sperrt" },
                match group {
                    polis_core::research::Group::Guild => "die Gilde",
                    polis_core::research::Group::Friends => "die Freunde",
                }
            ),
        ),
    }
}
