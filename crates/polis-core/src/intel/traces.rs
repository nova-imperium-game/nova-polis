//! The trace map (Spurenkarte): late in the round a signal appears that no
//! drive reaches. Traces of what it is lie at drawn systems and are found by
//! exploring there; conclusions follow from traces. A player shares a trace
//! into the map, so everyone sees it, and everyone knows who had it
//! (okf/features/intel.md, study section „Spurenkarte“).

use std::collections::{BTreeMap, BTreeSet};

use crate::universe::SystemRef;
use crate::world::PlayerId;

/// One field of the trace map: a trace, or a conclusion from others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceSpec {
    /// The stable id, as in the study (`sonde`).
    pub id: &'static str,
    /// Whether it lies at a system and is found by exploring there. The
    /// first signal is neither: every realm receives it.
    pub placed: bool,
    /// The fields a conclusion needs; empty for a trace.
    pub needs: &'static [&'static str],
}

/// The first signal: every realm has it once it appeared.
pub const FIRST_SIGNAL: &str = "signal1";

/// The fields of the trace map, in the order of the study.
pub const TRACES: &[TraceSpec] = &[
    TraceSpec {
        id: FIRST_SIGNAL,
        placed: false,
        needs: &[],
    },
    TraceSpec {
        id: "sonde",
        placed: true,
        needs: &[],
    },
    TraceSpec {
        id: "ring",
        placed: true,
        needs: &[],
    },
    TraceSpec {
        id: "glut",
        placed: true,
        needs: &[],
    },
    TraceSpec {
        id: "schlund",
        placed: true,
        needs: &[],
    },
    TraceSpec {
        id: "asche",
        placed: true,
        needs: &[],
    },
    TraceSpec {
        id: "nyx",
        placed: true,
        needs: &[],
    },
    TraceSpec {
        id: "volk",
        placed: true,
        needs: &[],
    },
    TraceSpec {
        id: "signal2",
        placed: false,
        needs: &[FIRST_SIGNAL, "asche"],
    },
    TraceSpec {
        id: "luege",
        placed: false,
        needs: &["signal2", "schlund", "sonde"],
    },
    TraceSpec {
        id: "macht",
        placed: false,
        needs: &["luege", "volk", "glut"],
    },
    TraceSpec {
        id: "sphaere",
        placed: false,
        needs: &["ring", "luege"],
    },
    TraceSpec {
        id: "auge",
        placed: false,
        needs: &["sphaere", "macht", "nyx"],
    },
];

/// The spec of a field.
#[must_use]
pub fn spec(id: &str) -> Option<&'static TraceSpec> {
    TRACES.iter().find(|trace| trace.id == id)
}

/// What a player knows of one field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum TraceState {
    /// Shared into the map, or a conclusion from shared fields: all see it.
    Open,
    /// Only this player knows it.
    Mine,
    /// Someone else found it and holds it back.
    Held(PlayerId),
    /// Nobody this player knows of has it.
    Missing,
}

impl TraceState {
    /// Whether the player knows the content.
    #[must_use]
    pub fn known(self) -> bool {
        matches!(self, Self::Open | Self::Mine)
    }
}

/// The state of the trace map of a round.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Traces {
    /// When the first signal appeared; none before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appeared: Option<crate::GameMs>,
    /// Where each placed trace lies.
    #[serde(default)]
    pub places: BTreeMap<String, SystemRef>,
    /// Who found each trace, in the order they found it.
    #[serde(default)]
    pub found: BTreeMap<String, Vec<PlayerId>>,
    /// Who shared each trace into the map first.
    #[serde(default)]
    pub shared: BTreeMap<String, PlayerId>,
}

impl Traces {
    /// Whether `player` found the trace `id` (the first signal counts once
    /// it appeared).
    #[must_use]
    pub fn found_by(&self, player: PlayerId, id: &str) -> bool {
        (id == FIRST_SIGNAL && self.appeared.is_some())
            || self.found.get(id).is_some_and(|finders| finders.contains(&player))
    }

    /// What `player` knows of the field `id`.
    #[must_use]
    pub fn state(&self, player: PlayerId, id: &str) -> TraceState {
        let Some(field) = spec(id) else {
            return TraceState::Missing;
        };
        if !field.needs.is_empty() {
            let states: Vec<TraceState> = field.needs.iter().map(|need| self.state(player, need)).collect();
            return if states.iter().all(|state| *state == TraceState::Open) {
                TraceState::Open
            } else if states.iter().all(|state| state.known()) {
                TraceState::Mine
            } else {
                TraceState::Missing
            };
        }
        if self.shared.contains_key(id) {
            return TraceState::Open;
        }
        if self.found_by(player, id) {
            return TraceState::Mine;
        }
        self.found
            .get(id)
            .and_then(|finders| finders.first())
            .map_or(TraceState::Missing, |finder| TraceState::Held(*finder))
    }

    /// How many fields `player` knows.
    #[must_use]
    pub fn known_count(&self, player: PlayerId) -> usize {
        TRACES
            .iter()
            .filter(|field| self.state(player, field.id).known())
            .count()
    }

    /// The traces lying in `system`.
    #[must_use]
    pub fn lying_in(&self, system: SystemRef) -> Vec<String> {
        self.places
            .iter()
            .filter(|(_, place)| **place == system)
            .map(|(id, _)| id.clone())
            .collect()
    }

    /// Lets `player` find what lies in `system`; returns the new finds.
    pub fn explore(&mut self, player: PlayerId, system: SystemRef) -> Vec<String> {
        let mut finds = Vec::new();
        for id in self.lying_in(system) {
            let finders = self.found.entry(id.clone()).or_default();
            if !finders.contains(&player) {
                finders.push(player);
                finds.push(id);
            }
        }
        finds
    }

    /// The systems the traces lie in, drawn from `systems` with `random`.
    pub fn place(&mut self, systems: &[SystemRef], random: &mut crate::rng::Rng) {
        let mut taken = BTreeSet::new();
        for field in TRACES.iter().filter(|field| field.placed) {
            let free: Vec<SystemRef> = systems
                .iter()
                .copied()
                .filter(|system| !taken.contains(system))
                .collect();
            let pool = if free.is_empty() { systems.to_vec() } else { free };
            let pick = usize::try_from(random.below(u64::try_from(pool.len()).unwrap_or(0))).unwrap_or(0);
            if let Some(system) = pool.get(pick) {
                taken.insert(*system);
                self.places.insert(field.id.to_owned(), *system);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEA: PlayerId = PlayerId(1);
    const NYX: PlayerId = PlayerId(2);

    fn appeared() -> Traces {
        Traces {
            appeared: Some(crate::GameMs(5)),
            ..Traces::default()
        }
    }

    #[test]
    fn thirteen_fields_whose_needs_exist() {
        assert_eq!(TRACES.len(), 13);
        for field in TRACES {
            for need in field.needs {
                assert!(spec(need).is_some(), "{need}");
            }
            assert!(!field.placed || field.needs.is_empty());
        }
        assert_eq!(TRACES.iter().filter(|field| field.placed).count(), 7);
    }

    #[test]
    fn the_first_signal_reaches_everyone_once_it_appeared() {
        let mut traces = Traces::default();
        assert_eq!(traces.state(LEA, FIRST_SIGNAL), TraceState::Missing);
        traces.appeared = Some(crate::GameMs(1));
        assert_eq!(traces.state(LEA, FIRST_SIGNAL), TraceState::Mine);
        assert_eq!(traces.known_count(LEA), 1);
        assert_eq!(traces.state(LEA, "gibt-es-nicht"), TraceState::Missing);
    }

    #[test]
    fn found_shared_and_held_back() {
        let mut traces = appeared();
        let here = SystemRef { galaxy: 1, system: 5 };
        traces.places.insert("sonde".to_owned(), here);
        traces
            .places
            .insert("nyx".to_owned(), SystemRef { galaxy: 2, system: 1 });
        assert_eq!(traces.explore(LEA, here), vec!["sonde".to_owned()]);
        assert!(traces.explore(LEA, here).is_empty(), "found once");
        assert_eq!(traces.state(LEA, "sonde"), TraceState::Mine);
        assert_eq!(traces.state(NYX, "sonde"), TraceState::Held(LEA));
        traces.explore(NYX, SystemRef { galaxy: 2, system: 1 });
        assert_eq!(traces.state(LEA, "nyx"), TraceState::Held(NYX));
        traces.shared.insert("sonde".to_owned(), LEA);
        assert_eq!(traces.state(NYX, "sonde"), TraceState::Open);
        assert_eq!(traces.known_count(NYX), 3);
    }

    #[test]
    fn a_conclusion_follows_from_its_fields() {
        let mut traces = appeared();
        traces.found.insert("asche".to_owned(), vec![LEA]);
        assert_eq!(traces.state(LEA, "signal2"), TraceState::Mine);
        assert_eq!(traces.state(NYX, "signal2"), TraceState::Missing);
        traces.shared.insert(FIRST_SIGNAL.to_owned(), LEA);
        traces.shared.insert("asche".to_owned(), LEA);
        assert_eq!(traces.state(NYX, "signal2"), TraceState::Open);
    }

    #[test]
    fn traces_lie_in_different_systems() {
        let systems: Vec<SystemRef> = (1..=20).map(|system| SystemRef { galaxy: 1, system }).collect();
        let mut traces = Traces::default();
        traces.place(&systems, &mut crate::rng::Rng::new(3));
        let places: BTreeSet<SystemRef> = traces.places.values().copied().collect();
        assert_eq!(places.len(), 7);
        let mut few = Traces::default();
        few.place(&systems[..2], &mut crate::rng::Rng::new(3));
        assert_eq!(few.places.len(), 7, "more traces than systems share them");
        let mut none = Traces::default();
        none.place(&[], &mut crate::rng::Rng::new(3));
        assert!(none.places.is_empty());
    }
}
