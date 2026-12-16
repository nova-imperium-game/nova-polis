//! The orders of a battle per round (okf/features/fleets-battle.md, „Orders
//! per round“): one sheet per player and battle, valid from the round after
//! it was given until a new sheet comes. Every choice has a price.

use polis_config::Param;

use super::battle::{Focus, Group};
use super::design::Rules;
use crate::universe::PER_MILLE;

/// Where the own ships stand in the line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Position {
    /// No advantage, no price.
    #[default]
    Line,
    /// More damage, more hits taken.
    Forward,
    /// Fewer hits taken, less damage.
    Back,
}

impl Position {
    /// Every position, in the order of the window.
    pub const ALL: &[Position] = &[Position::Line, Position::Forward, Position::Back];

    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Position::Line => "In der Linie",
            Position::Forward => "Vorgeschoben",
            Position::Back => "Zurückgenommen",
        }
    }

    /// The code used in actions.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Position::Line => "linie",
            Position::Forward => "vor",
            Position::Back => "hinten",
        }
    }

    /// The position of a code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Position> {
        Position::ALL.iter().copied().find(|position| position.code() == code)
    }

    /// The change of the damage dealt in per mille.
    #[must_use]
    pub fn damage(self, rules: Rules<'_>) -> i64 {
        match self {
            Position::Line => 0,
            Position::Forward => rules.value(Param::FleetsOrderForwardDamage),
            Position::Back => -rules.value(Param::FleetsOrderBackDamage),
        }
    }

    /// The change of the hits taken in per mille.
    #[must_use]
    pub fn exposure(self, rules: Rules<'_>) -> i64 {
        match self {
            Position::Line => 0,
            Position::Forward => rules.value(Param::FleetsOrderForwardExposure),
            Position::Back => -rules.value(Param::FleetsOrderBackCover),
        }
    }
}

/// Where the energy of the ships goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Energy {
    /// Weapons and shields as built.
    #[default]
    Balanced,
    /// More damage, weaker shields.
    Weapons,
    /// Stronger shields, less damage.
    Shields,
}

impl Energy {
    /// Every choice, in the order of the window.
    pub const ALL: &[Energy] = &[Energy::Balanced, Energy::Weapons, Energy::Shields];

    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Energy::Balanced => "Ausgeglichen",
            Energy::Weapons => "Auf die Waffen",
            Energy::Shields => "Auf die Schilde",
        }
    }

    /// The code used in actions.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Energy::Balanced => "aus",
            Energy::Weapons => "waffen",
            Energy::Shields => "schild",
        }
    }

    /// The choice of a code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Energy> {
        Energy::ALL.iter().copied().find(|energy| energy.code() == code)
    }

    /// The change of the damage dealt in per mille.
    #[must_use]
    pub fn damage(self, rules: Rules<'_>) -> i64 {
        match self {
            Energy::Balanced => 0,
            Energy::Weapons => rules.value(Param::FleetsOrderWeaponsDamage),
            Energy::Shields => -rules.value(Param::FleetsOrderShieldsDamage),
        }
    }

    /// The shields in per mille of the built ones.
    #[must_use]
    pub fn shield(self, rules: Rules<'_>) -> i64 {
        match self {
            Energy::Balanced => PER_MILLE,
            Energy::Weapons => rules.value(Param::FleetsOrderWeaponsShield),
            Energy::Shields => rules.value(Param::FleetsOrderShieldsShield),
        }
    }
}

/// The orders of one player in one battle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Sheet {
    /// The first round it holds for.
    #[serde(default)]
    pub from: i64,
    /// Where the ships stand.
    #[serde(default)]
    pub position: Position,
    /// The priority of the fire.
    #[serde(default)]
    pub focus: Focus,
    /// Where the energy goes.
    #[serde(default)]
    pub energy: Energy,
    /// „Auf Gedeih und Verderb“: no retreat, whatever the doctrine says.
    #[serde(default)]
    pub hold: bool,
}

impl Sheet {
    /// Changes a group of the player's ships as the sheet says.
    pub fn shape(&self, group: &mut Group, rules: Rules<'_>) {
        let damage = PER_MILLE
            .saturating_add(self.position.damage(rules))
            .saturating_add(self.energy.damage(rules))
            .max(0);
        group.attack = group.attack.saturating_mul(damage) / PER_MILLE;
        let taken = PER_MILLE.saturating_add(self.position.exposure(rules)).max(1);
        let shield = group.shield.saturating_mul(self.energy.shield(rules)) / PER_MILLE;
        group.shield = shield.saturating_mul(PER_MILLE) / taken;
        group.structure = (group.structure.saturating_mul(PER_MILLE) / taken).max(1);
    }
}

#[cfg(test)]
mod tests {
    use polis_config::{GameMs, Settings};

    use super::*;
    use crate::fleets::battle::Class;

    fn group() -> Group {
        Group {
            key: "1:fr".to_owned(),
            class: Class::Small,
            count: 1,
            attack: 1000,
            shield: 1000,
            structure: 1000,
        }
    }

    fn shaped(sheet: Sheet) -> (i64, i64, i64) {
        let settings = Settings::defaults();
        let rules = Rules {
            settings: &settings,
            moment: GameMs(0),
        };
        let mut shaped = group();
        sheet.shape(&mut shaped, rules);
        (shaped.attack, shaped.shield, shaped.structure)
    }

    #[test]
    fn the_line_with_balanced_energy_changes_nothing() {
        assert_eq!(shaped(Sheet::default()), (1000, 1000, 1000));
    }

    #[test]
    fn every_choice_has_its_price() {
        let forward = Sheet {
            position: Position::Forward,
            ..Sheet::default()
        };
        assert_eq!(shaped(forward), (1200, 769, 769));
        let back = Sheet {
            position: Position::Back,
            ..Sheet::default()
        };
        assert_eq!(shaped(back), (800, 1666, 1666));
        let weapons = Sheet {
            energy: Energy::Weapons,
            ..Sheet::default()
        };
        assert_eq!(shaped(weapons), (1300, 500, 1000));
        let shields = Sheet {
            energy: Energy::Shields,
            ..Sheet::default()
        };
        assert_eq!(shaped(shields), (750, 2500, 1000));
        let both = Sheet {
            position: Position::Forward,
            energy: Energy::Weapons,
            ..Sheet::default()
        };
        assert_eq!(shaped(both), (1500, 384, 769));
    }

    #[test]
    fn codes_and_names() {
        for position in Position::ALL {
            assert_eq!(Position::from_code(position.code()), Some(*position));
        }
        for energy in Energy::ALL {
            assert_eq!(Energy::from_code(energy.code()), Some(*energy));
        }
        assert_eq!((Position::from_code("x"), Energy::from_code("x")), (None, None));
        let names: Vec<&str> = Position::ALL
            .iter()
            .map(|position| position.label())
            .chain(Energy::ALL.iter().map(|energy| energy.label()))
            .collect();
        assert_eq!(
            names,
            [
                "In der Linie",
                "Vorgeschoben",
                "Zurückgenommen",
                "Ausgeglichen",
                "Auf die Waffen",
                "Auf die Schilde"
            ]
        );
    }
}
