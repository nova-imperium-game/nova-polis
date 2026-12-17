//! Interventions of the game master (okf/features/game-master.md, #168): a
//! game master evens out faults of the system for a single realm. Every
//! intervention is a command like a player's, stored and replayed with the
//! others, so the world stays the sum of its commands. Nothing is
//! recomputed: a correction is booked on top, now (owner, 2026-12-16).

use std::collections::BTreeMap;

use polis_config::{GameMs, Param, Settings};

use crate::universe::{Good, Place};
use crate::world::{PlayerId, World};

/// Why and how the realm is told: every intervention carries both.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Note {
    /// Why the game master steps in; never empty.
    pub reason: String,
    /// Whether the realm gets a notice „Spielleitung“.
    pub notify: bool,
}

/// What a game master does to a realm.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Order {
    /// Books `delta` of `good` on top of the store of a world of the realm;
    /// a negative delta takes it away.
    Adjust {
        /// The realm.
        player: PlayerId,
        /// A world the realm holds.
        world: Place,
        /// What.
        good: Good,
        /// How much, plus or minus.
        delta: i64,
        /// Why, and whether the realm is told.
        note: Note,
    },
    /// Books `delta` ore on top of the home world of the first slice.
    AdjustOre {
        /// The realm.
        player: PlayerId,
        /// How much, plus or minus.
        delta: i64,
        /// Why, and whether the realm is told.
        note: Note,
    },
    /// A message of the game master to the realm; the reason is the text.
    Message {
        /// The realm.
        player: PlayerId,
        /// The text, and whether the realm is told (a silent message only
        /// stands in the log).
        note: Note,
    },
}

impl Order {
    /// The realm the order is about.
    #[must_use]
    pub fn player(&self) -> PlayerId {
        match self {
            Order::Adjust { player, .. } | Order::AdjustOre { player, .. } | Order::Message { player, .. } => *player,
        }
    }

    /// Why, and whether the realm is told.
    #[must_use]
    pub fn note(&self) -> &Note {
        match self {
            Order::Adjust { note, .. } | Order::AdjustOre { note, .. } | Order::Message { note, .. } => note,
        }
    }
}

/// What an intervention did.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Happened {
    /// A store of a world was corrected.
    Adjusted {
        /// The realm.
        player: PlayerId,
        /// The world.
        world: Place,
        /// What.
        good: Good,
        /// How much, plus or minus.
        delta: i64,
        /// The store after the correction.
        stock: i64,
        /// Why, and whether the realm was told.
        note: Note,
    },
    /// The ore of the home world was corrected.
    OreAdjusted {
        /// The realm.
        player: PlayerId,
        /// How much, plus or minus.
        delta: i64,
        /// The ore after the correction.
        stock: i64,
        /// Why, and whether the realm was told.
        note: Note,
    },
    /// A message went to the realm.
    Messaged {
        /// The realm.
        player: PlayerId,
        /// The text, and whether the realm was told.
        note: Note,
    },
}

impl Happened {
    /// The realm it happened to.
    #[must_use]
    pub fn player(&self) -> PlayerId {
        match self {
            Happened::Adjusted { player, .. }
            | Happened::OreAdjusted { player, .. }
            | Happened::Messaged { player, .. } => *player,
        }
    }

    /// Why, and whether the realm was told.
    #[must_use]
    pub fn note(&self) -> &Note {
        match self {
            Happened::Adjusted { note, .. } | Happened::OreAdjusted { note, .. } | Happened::Messaged { note, .. } => {
                note
            }
        }
    }
}

/// A notice of the game master a realm keeps.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Notice {
    /// The number of the event, unique in the round.
    pub number: u64,
    /// When.
    pub moment: GameMs,
    /// What happened.
    pub happened: Happened,
}

/// The notices of the game master by realm, the newest last.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Desk {
    /// The notices each realm keeps (`gm.notes_kept`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub notices: BTreeMap<PlayerId, Vec<Notice>>,
}

impl Desk {
    /// Whether no realm keeps a notice.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.notices.is_empty()
    }

    /// The notices of `player`, the newest last.
    #[must_use]
    pub fn notices_of(&self, player: PlayerId) -> &[Notice] {
        self.notices.get(&player).map_or(&[], Vec::as_slice)
    }
}

/// Why the rules refused an intervention.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    /// The realm does not exist.
    #[error("Dieses Reich gibt es nicht")]
    Unknown,
    /// No reason was given.
    #[error("Ein Grund ist Pflicht")]
    NoReason,
    /// The reason is longer than `gm.reason_max_chars`.
    #[error("Der Grund ist länger als {0} Zeichen")]
    LongReason(i64),
    /// A correction of nothing.
    #[error("Eine Buchung von 0 ändert nichts")]
    Nothing,
    /// The world is not one of the realm's.
    #[error("Diese Welt gehört nicht zu diesem Reich")]
    NotTheirs,
    /// The store would go below zero.
    #[error("Im Lager sind nur {0}; weniger als null geht nicht")]
    BelowZero(i64),
}

fn check(world: &World, settings: &Settings, moment: GameMs, order: &Order) -> Result<(), Refusal> {
    if !world.players.contains_key(&order.player()) {
        return Err(Refusal::Unknown);
    }
    let reason = order.note().reason.trim();
    if reason.is_empty() {
        return Err(Refusal::NoReason);
    }
    let longest = settings.value(Param::GmReasonMaxChars, moment);
    if i64::try_from(reason.chars().count()).unwrap_or(i64::MAX) > longest {
        return Err(Refusal::LongReason(longest));
    }
    Ok(())
}

/// Carries out `order` at `moment`.
///
/// # Errors
///
/// For an unknown realm, a missing or too long reason, a correction of
/// zero, a world of another realm and a store that would go below zero.
pub fn apply(world: &mut World, settings: &Settings, moment: GameMs, order: &Order) -> Result<Happened, Refusal> {
    check(world, settings, moment, order)?;
    let note = Note {
        reason: order.note().reason.trim().to_owned(),
        notify: order.note().notify,
    };
    match order {
        Order::Adjust {
            player,
            world: place,
            good,
            delta,
            ..
        } => {
            if *delta == 0 {
                return Err(Refusal::Nothing);
            }
            let planet = world
                .universe
                .planets
                .get_mut(place)
                .filter(|planet| planet.owner == Some(*player))
                .ok_or(Refusal::NotTheirs)?;
            let held = planet.stock_of(*good);
            let stock = held.saturating_add(*delta);
            if stock < 0 {
                return Err(Refusal::BelowZero(held));
            }
            planet.stock.insert(*good, stock);
            Ok(Happened::Adjusted {
                player: *player,
                world: *place,
                good: *good,
                delta: *delta,
                stock,
                note,
            })
        }
        Order::AdjustOre { player, delta, .. } => {
            if *delta == 0 {
                return Err(Refusal::Nothing);
            }
            let home = &mut world.players.get_mut(player).ok_or(Refusal::Unknown)?.home;
            let stock = home.ore.saturating_add(*delta);
            if stock < 0 {
                return Err(Refusal::BelowZero(home.ore));
            }
            home.ore = stock;
            Ok(Happened::OreAdjusted {
                player: *player,
                delta: *delta,
                stock,
                note,
            })
        }
        Order::Message { player, .. } => Ok(Happened::Messaged { player: *player, note }),
    }
}

/// Keeps the notice of `happened` for its realm when the realm is told,
/// dropping the oldest beyond `gm.notes_kept`.
pub fn keep(world: &mut World, settings: &Settings, moment: GameMs, number: u64, happened: &Happened) {
    if !happened.note().notify {
        return;
    }
    let kept = usize::try_from(settings.value(Param::GmNotesKept, moment)).unwrap_or(usize::MAX);
    let notices = world.gm.notices.entry(happened.player()).or_default();
    notices.push(Notice {
        number,
        moment,
        happened: happened.clone(),
    });
    let surplus = notices.len().saturating_sub(kept);
    notices.drain(..surplus);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Command, EventKind};

    fn seated() -> (World, Settings, PlayerId, Place) {
        let mut world = World::default();
        let settings = Settings::defaults();
        world
            .apply(&settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .expect("a seat");
        let seat = PlayerId(1);
        let capital = world.players[&seat].capital.expect("a capital");
        (world, settings, seat, capital)
    }

    fn note(reason: &str, notify: bool) -> Note {
        Note {
            reason: reason.to_owned(),
            notify,
        }
    }

    #[test]
    fn a_credit_is_booked_on_top_and_told() {
        let (mut world, settings, seat, capital) = seated();
        let before = world.universe.planets[&capital].stock_of(Good::Adamant);
        let order = Order::Adjust {
            player: seat,
            world: capital,
            good: Good::Adamant,
            delta: 300,
            note: note(" Fehler im Handel ", true),
        };
        let events = world
            .apply(&settings, GameMs(0), &Command::Gm(order))
            .expect("credited");
        assert_eq!(world.universe.planets[&capital].stock_of(Good::Adamant), before + 300);
        let EventKind::Gm(Happened::Adjusted { stock, note, .. }) = &events[0].kind else {
            panic!("an adjustment: {events:?}");
        };
        assert_eq!(*stock, before + 300);
        assert_eq!(note.reason, "Fehler im Handel");
        assert_eq!(world.gm.notices_of(seat).len(), 1);
        assert!(!world.gm.is_empty());
        assert!(Desk::default().is_empty());
        assert_eq!(world.gm.notices_of(seat)[0].number, events[0].seq);
    }

    #[test]
    fn a_silent_deduction_leaves_no_notice_and_stops_at_zero() {
        let (mut world, settings, seat, capital) = seated();
        let held = world.universe.planets[&capital].stock_of(Good::Adamant);
        let too_much = Order::Adjust {
            player: seat,
            world: capital,
            good: Good::Adamant,
            delta: -(held + 1),
            note: note("Ausgenutzter Fehler", false),
        };
        assert_eq!(
            apply(&mut world, &settings, GameMs(0), &too_much),
            Err(Refusal::BelowZero(held))
        );
        let everything = Order::Adjust {
            player: seat,
            world: capital,
            good: Good::Adamant,
            delta: -held,
            note: note("Ausgenutzter Fehler", false),
        };
        world
            .apply(&settings, GameMs(0), &Command::Gm(everything))
            .expect("deducted");
        assert_eq!(world.universe.planets[&capital].stock_of(Good::Adamant), 0);
        assert_eq!(world.gm, Desk::default());
    }

    #[test]
    fn interventions_need_a_realm_a_reason_and_its_own_world() {
        let (mut world, settings, seat, capital) = seated();
        let message = |player, reason: &str| Order::Message {
            player,
            note: note(reason, true),
        };
        assert_eq!(
            apply(&mut world, &settings, GameMs(0), &message(PlayerId(9), "x")),
            Err(Refusal::Unknown)
        );
        assert_eq!(
            apply(&mut world, &settings, GameMs(0), &message(seat, "  ")),
            Err(Refusal::NoReason)
        );
        let longest = settings.value(Param::GmReasonMaxChars, GameMs(0));
        let fits = "x".repeat(usize::try_from(longest).expect("small"));
        assert!(apply(&mut world, &settings, GameMs(0), &message(seat, &fits)).is_ok());
        let long = "x".repeat(usize::try_from(longest).expect("small") + 1);
        assert_eq!(
            apply(&mut world, &settings, GameMs(0), &message(seat, &long)),
            Err(Refusal::LongReason(longest))
        );
        let zero = Order::Adjust {
            player: seat,
            world: capital,
            good: Good::Adamant,
            delta: 0,
            note: note("x", true),
        };
        assert_eq!(apply(&mut world, &settings, GameMs(0), &zero), Err(Refusal::Nothing));
        let foreign = world
            .universe
            .planets
            .iter()
            .find(|(_, planet)| planet.owner.is_none())
            .map(|(place, _)| *place)
            .expect("a free world");
        let elsewhere = Order::Adjust {
            player: seat,
            world: foreign,
            good: Good::Adamant,
            delta: 1,
            note: note("x", true),
        };
        assert_eq!(
            apply(&mut world, &settings, GameMs(0), &elsewhere),
            Err(Refusal::NotTheirs)
        );
        let said = apply(&mut world, &settings, GameMs(0), &message(seat, "Hallo")).expect("sent");
        assert_eq!(said.player(), seat);
        assert_eq!(said.note().reason, "Hallo");
    }

    #[test]
    fn the_ore_of_the_home_world_is_corrected() {
        let (mut world, settings, seat, _) = seated();
        let before = world.players[&seat].home.ore;
        let back = Order::AdjustOre {
            player: seat,
            delta: 40,
            note: note("Mine doppelt bezahlt", true),
        };
        assert_eq!(back.player(), seat);
        let done = apply(&mut world, &settings, GameMs(0), &back).expect("credited");
        assert_eq!(
            done,
            Happened::OreAdjusted {
                player: seat,
                delta: 40,
                stock: before + 40,
                note: note("Mine doppelt bezahlt", true)
            }
        );
        let away = Order::AdjustOre {
            player: seat,
            delta: -(before + 41),
            note: note("x", true),
        };
        assert_eq!(
            apply(&mut world, &settings, GameMs(0), &away),
            Err(Refusal::BelowZero(before + 40))
        );
        let empty = Order::AdjustOre {
            player: seat,
            delta: -(before + 40),
            note: note("x", true),
        };
        assert!(
            apply(&mut world, &settings, GameMs(0), &empty).is_ok(),
            "down to zero is allowed"
        );
        assert_eq!(world.players[&seat].home.ore, 0);
        let zero = Order::AdjustOre {
            player: seat,
            delta: 0,
            note: note("x", true),
        };
        assert_eq!(apply(&mut world, &settings, GameMs(0), &zero), Err(Refusal::Nothing));
    }

    #[test]
    fn a_realm_keeps_only_the_newest_notices() {
        let (mut world, mut settings, seat, _) = seated();
        settings
            .change(Param::GmNotesKept, 2, GameMs(0), true)
            .expect("a live number");
        for text in ["eins", "zwei", "drei"] {
            let order = Order::Message {
                player: seat,
                note: note(text, true),
            };
            world.apply(&settings, GameMs(0), &Command::Gm(order)).expect("sent");
        }
        let kept: Vec<&str> = world
            .gm
            .notices_of(seat)
            .iter()
            .map(|notice| notice.happened.note().reason.as_str())
            .collect();
        assert_eq!(kept, ["zwei", "drei"]);
        assert_eq!(world.gm.notices_of(PlayerId(9)).len(), 0);
    }
}
