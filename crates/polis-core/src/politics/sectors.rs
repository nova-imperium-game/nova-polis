//! Sectors (§48, §54): the player cuts own worlds into sectors, a governor
//! carries their administration by his traits, a focus sets what they make,
//! and with a free hand the governor answers their reports himself.

use polis_config::{GameMs, Param, Settings};

use super::court::Advisor;
use super::{Form, Polity, Trait};
use crate::universe::{PER_MILLE, Place};

/// What a sector makes first (the study's `FGFOC`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Focus {
    /// „Förderung“: raw resources for the realm.
    #[default]
    Mining,
    /// „Werft“: ships and supply.
    Shipyard,
    /// „Forschung“: academies and archives.
    Research,
    /// „Handel“: markets and routes.
    Trade,
    /// „Festung“: a border sector with shield and lance.
    Fortress,
}

impl Focus {
    /// Every focus.
    pub const ALL: &[Focus] = &[
        Focus::Mining,
        Focus::Shipyard,
        Focus::Research,
        Focus::Trade,
        Focus::Fortress,
    ];

    /// The stable code.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Focus::Mining => "erz",
            Focus::Shipyard => "werft",
            Focus::Research => "lehre",
            Focus::Trade => "handel",
            Focus::Fortress => "wall",
        }
    }

    /// The focus of a code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|focus| focus.code() == code)
    }

    /// The name, what it means, the gain and the price.
    #[must_use]
    pub fn texts(self) -> &'static [&'static str] {
        match self {
            Focus::Mining => &[
                "Förderung",
                "Rohstoffe für das Reich",
                "+25 % Rohstoffe",
                "Wenig Schutz: lockt Plünderer",
            ],
            Focus::Shipyard => &[
                "Werft",
                "Schiffe und Nachschub",
                "+25 % Schiffbau",
                "Frisst Promethium aus den Nachbarsektoren",
            ],
            Focus::Research => &[
                "Forschung",
                "Akademien und Archive",
                "+20 % Forschung",
                "Kaum Ertrag, Welten sind unruhiger",
            ],
            Focus::Trade => &[
                "Handel",
                "Märkte und Routen der Raumfahrergilde",
                "+20 % Börse, Zölle",
                "Abhängig von offenen Routen",
            ],
            Focus::Fortress => &[
                "Festung",
                "Grenzsektor mit Schild und Lanze",
                "+40 % Verteidigung",
                "Kostet Unterhalt, bringt nichts ein",
            ],
        }
    }
}

/// A sector of a realm.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Sector {
    /// The name.
    pub name: String,
    /// The worlds.
    pub worlds: Vec<Place>,
    /// The governor; a sector without one runs at half.
    pub governor: Option<Advisor>,
    /// The focus.
    #[serde(default)]
    pub focus: Focus,
    /// Whether the governor answers the reports himself.
    #[serde(default)]
    pub free_hand: bool,
}

/// The load and what the governor carries, in half points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Load {
    /// The load of the worlds.
    pub load: i64,
    /// What the governor carries.
    pub carried: i64,
}

impl Load {
    /// The half points beyond what is carried.
    #[must_use]
    pub fn over(&self) -> i64 {
        (self.load - self.carried).max(0)
    }
}

/// The load of one world under `form`, unruly or not (§48).
#[must_use]
pub fn world_load(form: Form, unruly: bool, settings: &Settings, moment: GameMs) -> i64 {
    let value = |param| settings.value(param, moment);
    let base = match form {
        Form::People => value(Param::PoliticsLoadPeople),
        Form::Tyranny => value(Param::PoliticsLoadTyranny),
        Form::Estates | Form::Governor | Form::Republic => value(Param::PoliticsLoadWorld),
    };
    base + if unruly { value(Param::PoliticsLoadUnruly) } else { 0 }
}

/// What a governor with `traits` carries (§48).
#[must_use]
pub fn carried(traits: &[Trait], settings: &Settings, moment: GameMs) -> i64 {
    let value = |param| settings.value(param, moment);
    value(Param::PoliticsCarryPerson)
        + if traits.contains(&Trait::Thorough) {
            value(Param::PoliticsCarryTalent)
        } else {
            0
        }
}

impl Sector {
    /// The load of the sector, given the politics of each world.
    #[must_use]
    pub fn load(&self, polity: impl Fn(Place) -> (Polity, bool), settings: &Settings, moment: GameMs) -> Load {
        let load = self
            .worlds
            .iter()
            .map(|place| {
                let (polity, unruly) = polity(*place);
                world_load(polity.form, unruly, settings, moment)
            })
            .sum();
        let carried = self
            .governor
            .as_ref()
            .map_or(0, |governor| carried(&governor.traits, settings, moment));
        Load { load, carried }
    }

    /// The share of its output the sector keeps, in ‰: half without a
    /// governor, less for every half point of overload.
    #[must_use]
    pub fn output_share(&self, load: Load, settings: &Settings, moment: GameMs) -> i64 {
        let value = |param| settings.value(param, moment);
        if self.governor.is_none() {
            return PER_MILLE - value(Param::PoliticsNoGovernorMalus);
        }
        (PER_MILLE - load.over().saturating_mul(value(Param::PoliticsOverloadMalus))).max(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::politics::court::Office;

    fn place(position: u32) -> Place {
        Place {
            galaxy: 1,
            system: 2,
            position,
        }
    }

    #[test]
    fn the_load_and_what_a_governor_carries() {
        let settings = Settings::defaults();
        let mut governor = Advisor::drawn(Office::Treasurer, 1, 60, GameMs(0));
        governor.traits = vec![Trait::Proud];
        let mut sector = Sector {
            name: "Rand".to_owned(),
            worlds: vec![place(1), place(2), place(3)],
            governor: Some(governor),
            focus: Focus::Mining,
            free_hand: false,
        };
        let polity = |at: Place| {
            let form = if at.position == 1 {
                Form::Tyranny
            } else {
                Form::Governor
            };
            (
                Polity {
                    form,
                    ..Polity::default()
                },
                at.position == 3,
            )
        };
        let load = sector.load(polity, &settings, GameMs(0));
        assert_eq!(
            load,
            Load {
                load: 3 + 2 + 3,
                carried: 4
            }
        );
        assert_eq!(load.over(), 4);
        assert_eq!(sector.output_share(load, &settings, GameMs(0)), 700);
        if let Some(person) = sector.governor.as_mut() {
            person.traits.push(Trait::Thorough);
        }
        assert_eq!(sector.load(polity, &settings, GameMs(0)).over(), 2);
        sector.governor = None;
        assert_eq!(sector.output_share(load, &settings, GameMs(0)), 500);
        assert!(
            Focus::ALL
                .iter()
                .all(|focus| Focus::from_code(focus.code()) == Some(*focus))
        );
    }

    #[test]
    fn every_focus_has_four_distinct_texts() {
        let mut names = Vec::new();
        for focus in Focus::ALL {
            let texts = focus.texts();
            assert_eq!(texts.len(), 4);
            assert!(texts.iter().all(|text| !text.is_empty() && *text != "xyzzy"));
            names.push(texts[0]);
        }
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), Focus::ALL.len());
    }
}
