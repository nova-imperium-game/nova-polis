//! The game clock beside the wall clock, as in nova-imperium (game-clock.md):
//! the operator pauses and resumes it everywhere and fast-forwards it on demo
//! and test instances only. It never runs backwards.

use polis_config::GameMs;

/// The state of the game clock, kept in the store because every node reads it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct GameClock {
    /// The game time the clock stands at while paused.
    pub frozen: Option<GameMs>,
    /// How far the game clock is ahead of the wall clock while it runs (ms).
    pub skew: i64,
}

/// Why the clock refused a command.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ClockError {
    /// `pause` on a paused clock.
    #[error("Die Spieluhr steht bereits")]
    AlreadyPaused,
    /// `resume` on a running clock.
    #[error("Die Spieluhr läuft bereits")]
    NotPaused,
    /// `advance` by zero, a negative time or more than allowed.
    #[error("Vorspulen geht nur um mehr als null und höchstens {longest} ms")]
    BadAdvance {
        /// The longest allowed jump.
        longest: i64,
    },
    /// `advance` on a production instance.
    #[error("Vorspulen geht nur auf Demo- und Testinstanzen")]
    NotAllowedHere,
}

impl GameClock {
    /// The game time at the wall time `wall` (ms since the start of the round).
    #[must_use]
    pub fn game_time(self, wall: i64) -> GameMs {
        self.frozen.unwrap_or(GameMs(wall + self.skew))
    }

    /// Stops the game time at its current value.
    ///
    /// # Errors
    ///
    /// Refuses a clock that is already paused.
    pub fn pause(self, wall: i64) -> Result<Self, ClockError> {
        if self.frozen.is_some() {
            return Err(ClockError::AlreadyPaused);
        }
        Ok(Self {
            frozen: Some(self.game_time(wall)),
            skew: self.skew,
        })
    }

    /// Lets the game time run on from where it stood.
    ///
    /// # Errors
    ///
    /// Refuses a running clock.
    pub fn resume(self, wall: i64) -> Result<Self, ClockError> {
        let Some(GameMs(stood)) = self.frozen else {
            return Err(ClockError::NotPaused);
        };
        Ok(Self {
            frozen: None,
            skew: stood - wall,
        })
    }

    /// Moves the game time forward by `step` ms.
    ///
    /// # Errors
    ///
    /// Refuses a production instance, zero, a negative time and more than `longest`.
    pub fn advance(self, step: i64, longest: i64, allowed: bool) -> Result<Self, ClockError> {
        if !allowed {
            return Err(ClockError::NotAllowedHere);
        }
        if step <= 0 || step > longest {
            return Err(ClockError::BadAdvance { longest });
        }
        Ok(match self.frozen {
            Some(GameMs(stood)) => Self {
                frozen: Some(GameMs(stood + step)),
                skew: self.skew,
            },
            None => Self {
                frozen: None,
                skew: self.skew + step,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_running_clock_follows_the_wall() {
        let clock = GameClock { frozen: None, skew: 5 };
        assert_eq!(clock.game_time(100), GameMs(105));
    }

    #[test]
    fn pause_and_resume_keep_the_time() {
        let paused = GameClock::default().pause(100).unwrap();
        assert_eq!(paused.game_time(900), GameMs(100));
        assert_eq!(paused.pause(900), Err(ClockError::AlreadyPaused));
        let running = paused.resume(900).unwrap();
        assert_eq!(running.game_time(900), GameMs(100));
        assert_eq!(running.game_time(950), GameMs(150));
        assert_eq!(running.resume(950), Err(ClockError::NotPaused));
    }

    #[test]
    fn advance_moves_forward_only_where_allowed() {
        let clock = GameClock::default();
        assert_eq!(clock.advance(10, 100, false), Err(ClockError::NotAllowedHere));
        assert_eq!(
            clock.advance(0, 100, true),
            Err(ClockError::BadAdvance { longest: 100 })
        );
        assert_eq!(
            clock.advance(-1, 100, true),
            Err(ClockError::BadAdvance { longest: 100 })
        );
        assert_eq!(
            clock.advance(101, 100, true),
            Err(ClockError::BadAdvance { longest: 100 })
        );
        assert_eq!(clock.advance(100, 100, true).unwrap().game_time(0), GameMs(100));
        let paused = clock.pause(0).unwrap().advance(7, 100, true).unwrap();
        assert_eq!(paused.game_time(500), GameMs(7));
        assert_eq!(paused.skew, 0);
    }
}
