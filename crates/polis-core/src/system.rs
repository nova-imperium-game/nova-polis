//! The systems of the game, from the interplay matrix of the study
//! (okf/features/v3-interplay-matrix.md) and the later sections. A system
//! that is not built refuses every command, so a red test names it.

/// One system of the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum System {
    /// Markets, routes, convoys, tolls (v3-economy-hansa.md).
    Trade,
    /// Pirates on risky routes.
    Pirates,
    /// Influence as a currency of politics.
    Influence,
    /// Relations between realms and houses.
    Relations,
    /// Mood of worlds, demands, uprisings, laws.
    MoodPolitics,
    /// Supply of worlds and fleets.
    Supply,
    /// Energy.
    Energy,
    /// Fleets, squadrons, commanders, battles (v3-fleets-commanders.md).
    Fleets,
    /// Missions and talks, inventory (ideas sections 4 and 55).
    Missions,
    /// Guilds of players: doctrine, rules, fee, calls (sections 68 to 70).
    Guilds,
    /// The council of advisors and the court (v3-advisors-court.md).
    Court,
    /// Succession and heirs.
    Succession,
    /// Ordal, the one world of Richtquarz, and its uprising.
    Ordal,
    /// Jump gates, wear, intergalactic bridges.
    Gates,
    /// Research and the stages of the first hours (v3-first-hours.md).
    Research,
    /// Scouting, espionage, star charts and traces (intel.md).
    Intel,
    /// Armies, the hex field and the battles on the ground (ground-war.md).
    GroundWar,
}

impl System {
    /// Every system, in a fixed order.
    pub const ALL: &[System] = &[
        System::Trade,
        System::Pirates,
        System::Influence,
        System::Relations,
        System::MoodPolitics,
        System::Supply,
        System::Energy,
        System::Fleets,
        System::Missions,
        System::Guilds,
        System::Court,
        System::Succession,
        System::Ordal,
        System::Gates,
        System::Research,
        System::Intel,
        System::GroundWar,
    ];

    /// Whether the rules of the system exist yet.
    #[must_use]
    pub fn built(self) -> bool {
        matches!(
            self,
            System::Trade
                | System::Pirates
                | System::Influence
                | System::Relations
                | System::MoodPolitics
                | System::Supply
                | System::Fleets
                | System::Missions
                | System::Guilds
                | System::Court
                | System::Succession
                | System::Ordal
                | System::Gates
                | System::Research
                | System::Intel
                | System::GroundWar
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_built_systems() {
        let built: Vec<System> = System::ALL.iter().copied().filter(|system| system.built()).collect();
        assert_eq!(
            built,
            [
                System::Trade,
                System::Pirates,
                System::Influence,
                System::Relations,
                System::MoodPolitics,
                System::Supply,
                System::Fleets,
                System::Missions,
                System::Guilds,
                System::Court,
                System::Succession,
                System::Ordal,
                System::Gates,
                System::Research,
                System::Intel,
                System::GroundWar
            ]
        );
    }

    #[test]
    fn every_system_is_listed_once() {
        let mut sorted = System::ALL.to_vec();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), System::ALL.len());
    }
}
