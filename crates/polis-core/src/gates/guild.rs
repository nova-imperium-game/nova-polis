//! The guilds of navigators (sections 16, 30, 40 and 89): who keeps the
//! gates, with what stock, and how much each realm is trusted.

use std::collections::{BTreeMap, BTreeSet};

use polis_config::{GameMs, Param, Settings};

use super::milli;
use crate::world::PlayerId;

/// The number of a guild.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct GuildId(pub u32);

/// The Raumfahrergilde, the guild that keeps the gates of the start.
pub const MAIN: GuildId = GuildId(1);

/// The guilds of a new round, the main guild first: a second guild competes
/// for Richtquarz (section 89).
pub const NAMES: &[&str] = &["Raumfahrergilde", "Freie Lotsen"];

/// The second guild, the Freie Lotsen.
pub const PILOTS: GuildId = GuildId(MAIN.0 + 1);

/// A guild of navigators.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Guild {
    /// The name.
    pub name: String,
    /// The players who belong to it.
    pub members: BTreeSet<PlayerId>,
    /// Dark matter in store (milli-units).
    pub matter: i64,
    /// Richtquarz in store (milli-units).
    pub quartz: i64,
    /// Adamant of the guild: tolls in, Richtquarz bought out.
    pub purse: i64,
    /// The standing of each realm that differs from the start.
    pub standing: BTreeMap<PlayerId, i64>,
}

/// The career of a navigator (section 40): deeds count, and it lapses
/// without one for `gates.career_lapse_ms`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Career {
    /// The deeds so far.
    pub deeds: i64,
    /// The last deed.
    pub last: GameMs,
}

/// The guilds of a new round: the main guild with its start stock, the
/// Freie Lotsen without stock.
#[must_use]
pub fn founding(settings: &Settings, moment: GameMs) -> BTreeMap<GuildId, Guild> {
    let value = |param| settings.value(param, moment);
    NAMES
        .iter()
        .zip(MAIN.0..)
        .map(|(name, number)| {
            let id = GuildId(number);
            let main = id == MAIN;
            (
                id,
                Guild {
                    name: (*name).to_owned(),
                    members: BTreeSet::new(),
                    matter: if main {
                        milli(value(Param::GatesGuildMatterStart))
                    } else {
                        0
                    },
                    quartz: if main {
                        milli(value(Param::GatesGuildQuartzStart))
                    } else {
                        0
                    },
                    purse: if main { value(Param::GatesGuildPurseStart) } else { 0 },
                    standing: BTreeMap::new(),
                },
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_main_guild_starts_with_stock() {
        let guilds = founding(&Settings::defaults(), GameMs(0));
        assert_eq!(guilds.len(), 2);
        let main = &guilds[&MAIN];
        assert_eq!(main.name, "Raumfahrergilde");
        assert_eq!((main.matter, main.quartz, main.purse), (40_000, 10_000, 1_000_000));
        let pilots = &guilds[&PILOTS];
        assert_eq!(pilots.name, "Freie Lotsen");
        assert_eq!((pilots.matter, pilots.quartz, pilots.purse), (0, 0, 0));
        assert_eq!(PILOTS, GuildId(2));
    }
}
