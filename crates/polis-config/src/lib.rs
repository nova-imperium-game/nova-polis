//! Every tunable number of Nova Polis.
//!
//! The numbers are data (`params/`), never literals in the rules. The admin
//! may change a `live` number during a running round; a change applies from
//! the game time it is made at and is never retroactive, so a replay of the
//! event log gives the same world (okf/architecture/config.md).

use std::fmt;

/// A moment of game time in milliseconds since the start of the round.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct GameMs(pub i64);

/// What the registry knows about one parameter.
#[derive(Debug, PartialEq, Eq)]
pub struct Spec {
    /// The stable code, such as `clock.tick_ms`.
    pub code: &'static str,
    /// The label of the admin panel (German).
    pub label: &'static str,
    /// The system the number belongs to.
    pub system: &'static str,
    /// The unit: `ms`, `d`, `count`, `permille`, …
    pub unit: &'static str,
    /// The smallest allowed value.
    pub lowest: i64,
    /// The largest allowed value.
    pub highest: i64,
    /// The value of a fresh round.
    pub default: i64,
    /// Whether the number may change during a running round.
    pub live: bool,
}

include!(concat!(env!("OUT_DIR"), "/params.rs"));

impl Param {
    /// The spec of this parameter.
    #[must_use]
    pub fn spec(self) -> &'static Spec {
        &SPECS[self as usize]
    }

    /// The parameter with this key.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|param| param.spec().code == code)
    }
}

impl fmt::Display for Param {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.spec().code)
    }
}

/// One change of a number, as it is stored and audited.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Change {
    /// The number that changed.
    pub param: Param,
    /// The value before the change.
    pub before: i64,
    /// The new value.
    pub value: i64,
    /// The game time the new value applies from.
    pub from: GameMs,
    /// The version of the settings after this change (1, 2, …).
    pub version: u64,
}

/// Why a change was refused.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum SettingError {
    /// The value is outside the range of the spec.
    #[error("{param}: {value} liegt außerhalb von {lowest} bis {highest}")]
    OutOfRange {
        /// The parameter.
        param: Param,
        /// The refused value.
        value: i64,
        /// The smallest allowed value.
        lowest: i64,
        /// The largest allowed value.
        highest: i64,
    },
    /// The number may only change between rounds.
    #[error("{0} kann nur zwischen zwei Runden geändert werden")]
    NotLive(Param),
    /// The change would apply before an earlier change of the same number.
    #[error("{0}: eine Änderung gilt nie rückwirkend")]
    Backwards(Param),
}

/// The numbers of a round: the defaults plus every change, in order.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Settings {
    changes: Vec<Change>,
}

impl Settings {
    /// The settings of a fresh round: every number at its default.
    #[must_use]
    pub fn defaults() -> Self {
        Self::default()
    }

    /// The value of `param` at the game time `moment`.
    #[must_use]
    pub fn value(&self, param: Param, moment: GameMs) -> i64 {
        self.changes
            .iter()
            .rev()
            .find(|change| change.param == param && change.from <= moment)
            .map_or(param.spec().default, |change| change.value)
    }

    /// The version of the settings: the number of changes so far.
    #[must_use]
    pub fn version(&self) -> u64 {
        self.changes.last().map_or(0, |change| change.version)
    }

    /// The earliest game time after `moment` at which any number changes.
    #[must_use]
    pub fn next_change_after(&self, moment: GameMs) -> Option<GameMs> {
        self.changes
            .iter()
            .map(|change| change.from)
            .filter(|from| *from > moment)
            .min()
    }

    /// The settings as they were at `version`: every change up to it. A replay
    /// of a stored command uses the settings it was computed with, so a change
    /// made later at the same game time (a paused clock) does not alter it.
    #[must_use]
    pub fn until_version(&self, version: u64) -> Self {
        Self {
            changes: self
                .changes
                .iter()
                .filter(|change| change.version <= version)
                .cloned()
                .collect(),
        }
    }

    /// Every change so far, oldest first.
    #[must_use]
    pub fn changes(&self) -> &[Change] {
        &self.changes
    }

    /// The settings a next round starts with: every number as it stands at
    /// `moment` of this round, as one change at the start each where it
    /// differs from the default, so the admin's numbers carry over.
    #[must_use]
    pub fn carried(&self, moment: GameMs) -> Self {
        let mut next = Self::defaults();
        for param in Param::ALL {
            // The stage floor is a jump of the owner in one round; a new round
            // starts at the landing again.
            if *param == Param::StageFloor {
                continue;
            }
            let value = self.value(*param, moment);
            if value != param.spec().default {
                let version = next.version() + 1;
                next.changes.push(Change {
                    param: *param,
                    before: param.spec().default,
                    value,
                    from: GameMs::default(),
                    version,
                });
            }
        }
        next
    }

    /// Sets `param` to `value` from the game time `from`.
    ///
    /// # Errors
    ///
    /// Refuses a value outside the range, a number that is not `live` while
    /// the round runs, and a change before the last change of the same number.
    pub fn change(
        &mut self,
        param: Param,
        value: i64,
        from: GameMs,
        round_running: bool,
    ) -> Result<Change, SettingError> {
        let spec = param.spec();
        if value < spec.lowest || value > spec.highest {
            return Err(SettingError::OutOfRange {
                param,
                value,
                lowest: spec.lowest,
                highest: spec.highest,
            });
        }
        if round_running && !spec.live {
            return Err(SettingError::NotLive(param));
        }
        if self
            .changes
            .iter()
            .any(|change| change.param == param && change.from > from)
        {
            return Err(SettingError::Backwards(param));
        }
        let change = Change {
            param,
            before: self.value(param, from),
            value,
            from,
            version: self.version() + 1,
        };
        self.changes.push(change.clone());
        Ok(change)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn no_params_toml_is_left() {
        let left = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("params.toml");
        assert!(
            !left.exists(),
            "params.toml is split into params/<group>.toml (#173): move its sections there"
        );
    }

    #[test]
    fn a_new_round_starts_at_the_landing_whatever_the_floor_was() {
        let mut settings = Settings::defaults();
        settings.change(Param::StageFloor, 4, GameMs(0), true).unwrap();
        assert_eq!(settings.value(Param::StageFloor, GameMs(1)), 4);
        let next = settings.carried(GameMs(1));
        assert_eq!(
            next.value(Param::StageFloor, GameMs(1)),
            Param::StageFloor.spec().default
        );
    }

    use super::*;

    #[test]
    fn the_settings_of_an_earlier_version_leave_out_later_changes() {
        let mut settings = Settings::defaults();
        let first = settings.change(Param::EconomyMineCost, 7, GameMs(5), true).unwrap();
        settings.change(Param::EconomyMineCost, 9, GameMs(5), true).unwrap();
        let earlier = settings.until_version(first.version);
        assert_eq!(earlier.version(), 1);
        assert_eq!(earlier.value(Param::EconomyMineCost, GameMs(5)), 7);
        assert_eq!(settings.until_version(0), Settings::defaults());
        assert_eq!(settings.until_version(settings.version()), settings);
    }

    #[test]
    fn every_key_round_trips() {
        for param in Param::ALL {
            assert_eq!(Param::from_code(param.spec().code), Some(*param));
            assert_eq!(param.to_string(), param.spec().code);
        }
        assert_eq!(Param::from_code("no.such_key"), None);
    }

    #[test]
    fn specs_are_ordered_like_all() {
        assert_eq!(SPECS.len(), Param::ALL.len());
        for (index, param) in Param::ALL.iter().enumerate() {
            assert_eq!(*param as usize, index);
        }
    }

    #[test]
    fn a_fresh_round_has_the_defaults() {
        let settings = Settings::defaults();
        assert_eq!(settings.value(Param::RoundLengthDays, GameMs(0)), 30);
        assert_eq!(settings.version(), 0);
        assert_eq!(settings.changes(), &[]);
    }

    #[test]
    fn a_change_applies_from_its_time_on() {
        let mut settings = Settings::defaults();
        let change = settings.change(Param::ClockTickMs, 500, GameMs(10), true).unwrap();
        assert_eq!(
            change,
            Change {
                param: Param::ClockTickMs,
                before: 1000,
                value: 500,
                from: GameMs(10),
                version: 1
            }
        );
        assert_eq!(settings.value(Param::ClockTickMs, GameMs(9)), 1000);
        assert_eq!(settings.value(Param::ClockTickMs, GameMs(10)), 500);
        let second = settings.change(Param::ClockTickMs, 200, GameMs(10), true).unwrap();
        assert_eq!(second.before, 500);
        assert_eq!(second.version, 2);
        assert_eq!(settings.value(Param::ClockTickMs, GameMs(10)), 200);
        assert_eq!(settings.version(), 2);
        assert_eq!(settings.changes(), &[change, second]);
    }

    #[test]
    fn the_range_is_inclusive() {
        let mut settings = Settings::defaults();
        assert!(settings.change(Param::ClockTickMs, 100, GameMs(0), true).is_ok());
        assert!(settings.change(Param::ClockTickMs, 60000, GameMs(0), true).is_ok());
        assert_eq!(
            settings.change(Param::ClockTickMs, 99, GameMs(0), true),
            Err(SettingError::OutOfRange {
                param: Param::ClockTickMs,
                value: 99,
                lowest: 100,
                highest: 60000
            })
        );
        assert!(settings.change(Param::ClockTickMs, 60001, GameMs(0), true).is_err());
    }

    #[test]
    fn a_fixed_number_waits_for_the_next_round() {
        let mut settings = Settings::defaults();
        assert_eq!(
            settings.change(Param::OrdalWorlds, 1, GameMs(0), true),
            Err(SettingError::NotLive(Param::OrdalWorlds))
        );
        assert!(settings.change(Param::OrdalWorlds, 1, GameMs(0), false).is_ok());
    }

    #[test]
    fn a_change_is_never_backwards() {
        let mut settings = Settings::defaults();
        settings.change(Param::RoundLengthDays, 20, GameMs(50), true).unwrap();
        assert_eq!(
            settings.change(Param::RoundLengthDays, 10, GameMs(49), true),
            Err(SettingError::Backwards(Param::RoundLengthDays))
        );
        assert!(settings.change(Param::RoundMaxPlayers, 10, GameMs(49), true).is_ok());
        assert_eq!(settings.value(Param::RoundLengthDays, GameMs(50)), 20);
    }

    #[test]
    fn the_next_change_is_the_earliest_one_later() {
        let mut settings = Settings::defaults();
        assert_eq!(settings.next_change_after(GameMs(0)), None);
        settings.change(Param::ClockTickMs, 500, GameMs(30), true).unwrap();
        settings.change(Param::EconomyMineCost, 10, GameMs(20), true).unwrap();
        settings.change(Param::EconomyMineCost, 20, GameMs(40), true).unwrap();
        assert_eq!(settings.next_change_after(GameMs(0)), Some(GameMs(20)));
        assert_eq!(settings.next_change_after(GameMs(20)), Some(GameMs(30)));
        assert_eq!(settings.next_change_after(GameMs(29)), Some(GameMs(30)));
        assert_eq!(settings.next_change_after(GameMs(30)), Some(GameMs(40)));
        assert_eq!(settings.next_change_after(GameMs(40)), None);
    }

    #[test]
    fn a_next_round_starts_with_the_numbers_as_they_stand() {
        let mut settings = Settings::defaults();
        assert_eq!(settings.carried(GameMs(50)), Settings::defaults());
        settings.change(Param::ClockTickMs, 500, GameMs(30), true).unwrap();
        settings.change(Param::EconomyMineCost, 10, GameMs(20), true).unwrap();
        settings.change(Param::EconomyMineCost, 20, GameMs(40), true).unwrap();
        settings.change(Param::OrdalWorlds, 1, GameMs(60), false).unwrap();
        let next = settings.carried(GameMs(50));
        assert_eq!(next.value(Param::ClockTickMs, GameMs(0)), 500);
        assert_eq!(next.value(Param::EconomyMineCost, GameMs(0)), 20);
        assert_eq!(next.value(Param::OrdalWorlds, GameMs(0)), 1);
        assert_eq!(next.version(), 2, "only the numbers that differ");
        assert_eq!(next.changes()[0].before, Param::ClockTickMs.spec().default);
        assert_eq!(next.next_change_after(GameMs(0)), None);
    }

    #[test]
    fn the_errors_speak_german() {
        assert_eq!(
            SettingError::NotLive(Param::OrdalWorlds).to_string(),
            "ordal.worlds kann nur zwischen zwei Runden geändert werden"
        );
    }
}
