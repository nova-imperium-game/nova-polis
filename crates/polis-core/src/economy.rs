//! The home world of a player: its ore, its mines and what they yield per
//! tick of the game clock. Every number comes from the settings
//! (`economy.*` in crates/polis-config/params/); a tick uses the numbers valid at its start.

use polis_config::{GameMs, Param, Settings};

/// A building a player can put on the home world.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Building {
    /// Yields ore every tick.
    Mine,
}

impl Building {
    /// The German name shown to players and in the admin log.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Building::Mine => "Mine",
        }
    }
}

/// The home world of a player.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct HomeWorld {
    /// The ore in store.
    pub ore: i64,
    /// The mines built.
    pub mines: i64,
}

impl HomeWorld {
    /// A new home world with the starting ore of `moment`.
    #[must_use]
    pub fn founded(settings: &Settings, moment: GameMs) -> Self {
        Self {
            ore: settings.value(Param::EconomyStartOre, moment),
            mines: 0,
        }
    }

    /// The ore one tick that starts at `moment` yields.
    #[must_use]
    pub fn output(&self, settings: &Settings, moment: GameMs) -> i64 {
        let base = settings.value(Param::EconomyBaseOutput, moment);
        let per_mine = settings.value(Param::EconomyMineOutput, moment);
        base.saturating_add(per_mine.saturating_mul(self.mines))
    }

    /// The ore the next building of `building` costs at `moment`.
    #[must_use]
    pub fn cost(&self, building: Building, settings: &Settings, moment: GameMs) -> i64 {
        match building {
            Building::Mine => {
                let first = settings.value(Param::EconomyMineCost, moment);
                let growth = settings.value(Param::EconomyMineCostGrowth, moment);
                first.saturating_add(growth.saturating_mul(self.mines))
            }
        }
    }

    /// The ore the mines built so far cost in all, at the prices of `moment`
    /// (the score, `crate::score`).
    #[must_use]
    pub fn invested(&self, settings: &Settings, moment: GameMs) -> i64 {
        let first = settings.value(Param::EconomyMineCost, moment);
        let growth = settings.value(Param::EconomyMineCostGrowth, moment);
        (0..self.mines).fold(0_i64, |total, step| {
            total.saturating_add(first.saturating_add(growth.saturating_mul(step)))
        })
    }

    /// Whether a slot for `building` is free at `moment`.
    #[must_use]
    pub fn has_slot(&self, building: Building, settings: &Settings, moment: GameMs) -> bool {
        match building {
            Building::Mine => self.mines < settings.value(Param::EconomyMineSlots, moment),
        }
    }

    /// The level of `building` on this world.
    #[must_use]
    pub fn level(&self, building: Building) -> i64 {
        match building {
            Building::Mine => self.mines,
        }
    }

    pub(crate) fn raise(&mut self, building: Building) {
        match building {
            Building::Mine => self.mines += 1,
        }
    }
}

/// How many whole ticks of `tick` ms that start at `start` end by `until`
/// and start before `change` (the next change of any number).
#[must_use]
pub fn ticks_between(start: GameMs, until: GameMs, change: Option<GameMs>, tick: i64) -> i64 {
    if tick <= 0 || until <= start {
        return 0;
    }
    let ending = (until.0 - start.0) / tick;
    match change {
        Some(next) if next > start => ending.min((next.0 - start.0 + tick - 1) / tick),
        _ => ending,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_world_has_the_starting_ore() {
        let mut settings = Settings::defaults();
        assert_eq!(
            HomeWorld::founded(&settings, GameMs(0)),
            HomeWorld { ore: 200, mines: 0 }
        );
        settings.change(Param::EconomyStartOre, 7, GameMs(5), true).unwrap();
        assert_eq!(HomeWorld::founded(&settings, GameMs(5)).ore, 7);
    }

    #[test]
    fn mines_raise_the_output_and_the_cost() {
        let settings = Settings::defaults();
        let mut home = HomeWorld::default();
        assert_eq!(home.output(&settings, GameMs(0)), 2);
        assert_eq!(home.cost(Building::Mine, &settings, GameMs(0)), 100);
        home.raise(Building::Mine);
        home.raise(Building::Mine);
        assert_eq!(home.level(Building::Mine), 2);
        assert_eq!(home.output(&settings, GameMs(0)), 8);
        assert_eq!(home.cost(Building::Mine, &settings, GameMs(0)), 200);
        assert_eq!(Building::Mine.label(), "Mine");
    }

    #[test]
    fn the_ore_paid_for_the_mines_adds_up() {
        let settings = Settings::defaults();
        let mut home = HomeWorld::default();
        assert_eq!(home.invested(&settings, GameMs(0)), 0);
        for _ in 0..3 {
            home.raise(Building::Mine);
        }
        // 100 + 150 + 200
        assert_eq!(home.invested(&settings, GameMs(0)), 450);
    }

    #[test]
    fn the_slots_are_counted() {
        let mut settings = Settings::defaults();
        settings.change(Param::EconomyMineSlots, 2, GameMs(0), true).unwrap();
        let mut home = HomeWorld::default();
        assert!(home.has_slot(Building::Mine, &settings, GameMs(0)));
        home.raise(Building::Mine);
        assert!(home.has_slot(Building::Mine, &settings, GameMs(0)));
        home.raise(Building::Mine);
        assert!(!home.has_slot(Building::Mine, &settings, GameMs(0)));
    }

    #[test]
    fn whole_ticks_are_counted_up_to_a_change() {
        assert_eq!(ticks_between(GameMs(0), GameMs(999), None, 1000), 0);
        assert_eq!(ticks_between(GameMs(0), GameMs(1000), None, 1000), 1);
        assert_eq!(ticks_between(GameMs(0), GameMs(3500), None, 1000), 3);
        assert_eq!(ticks_between(GameMs(100), GameMs(3100), None, 1000), 3);
        assert_eq!(ticks_between(GameMs(0), GameMs(3500), Some(GameMs(2000)), 1000), 2);
        assert_eq!(ticks_between(GameMs(0), GameMs(3500), Some(GameMs(2001)), 1000), 3);
        assert_eq!(ticks_between(GameMs(0), GameMs(3500), Some(GameMs(1)), 1000), 1);
        assert_eq!(ticks_between(GameMs(0), GameMs(3500), Some(GameMs(0)), 1000), 3);
        assert_eq!(ticks_between(GameMs(100), GameMs(3600), Some(GameMs(2100)), 1000), 2);
        assert_eq!(ticks_between(GameMs(5), GameMs(5), None, 1000), 0);
        assert_eq!(ticks_between(GameMs(5), GameMs(4), None, 1000), 0);
        assert_eq!(ticks_between(GameMs(0), GameMs(10), None, 0), 0);
    }
}
