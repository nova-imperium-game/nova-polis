//! Friends between realms (window „Soziales“, okf/features/friends.md): a
//! realm names another; once both have named each other they are friends.
//! Friends are a group the owner of a Dyson swarm can release its energy to
//! (§12). Messages and the block list are not built [U].

use std::collections::{BTreeMap, BTreeSet};

use crate::world::{PlayerId, World};

/// Who has named whom.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Friends {
    /// The realms each realm has named, mutual or not yet.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub named: BTreeMap<PlayerId, BTreeSet<PlayerId>>,
}

impl Friends {
    fn names(&self, player: PlayerId, other: PlayerId) -> bool {
        self.named.get(&player).is_some_and(|names| names.contains(&other))
    }

    /// Whether `player` and `other` have named each other.
    #[must_use]
    pub fn befriended(&self, player: PlayerId, other: PlayerId) -> bool {
        self.names(player, other) && self.names(other, player)
    }

    /// The friends of `player`.
    #[must_use]
    pub fn friends_of(&self, player: PlayerId) -> Vec<PlayerId> {
        self.named
            .get(&player)
            .into_iter()
            .flatten()
            .copied()
            .filter(|other| self.names(*other, player))
            .collect()
    }

    /// The realms `player` has named that have not named it back.
    #[must_use]
    pub fn asked(&self, player: PlayerId) -> Vec<PlayerId> {
        self.named
            .get(&player)
            .into_iter()
            .flatten()
            .copied()
            .filter(|other| !self.names(*other, player))
            .collect()
    }

    /// The realms that have named `player` and wait for its answer.
    #[must_use]
    pub fn asking(&self, player: PlayerId) -> Vec<PlayerId> {
        self.named
            .iter()
            .filter(|(other, names)| names.contains(&player) && !self.names(player, **other))
            .map(|(other, _)| *other)
            .collect()
    }
}

/// What a realm does about a friend.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Order {
    /// Name `other` as a friend: an offer, or the answer to one.
    Name {
        /// Who.
        player: PlayerId,
        /// Whom.
        other: PlayerId,
    },
    /// End the friendship or the offer, on both sides.
    Drop {
        /// Who.
        player: PlayerId,
        /// Whom.
        other: PlayerId,
    },
}

/// What an order did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Happened {
    /// `player` named `other`; `mutual` once both have.
    Named {
        /// Who.
        player: PlayerId,
        /// Whom.
        other: PlayerId,
        /// Whether they are friends now.
        mutual: bool,
    },
    /// The friendship or the offer ended.
    Dropped {
        /// Who.
        player: PlayerId,
        /// Whom.
        other: PlayerId,
    },
}

/// Why an order was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    /// The realm does not exist.
    #[error("Dieses Reich gibt es nicht")]
    Unknown,
    /// A realm cannot be its own friend.
    #[error("Du kannst nicht dein eigener Freund sein")]
    Itself,
    /// Named already.
    #[error("Schon genannt")]
    Already,
    /// Nothing to end.
    #[error("Ihr seid keine Freunde")]
    Strangers,
}

/// Carries out `order`.
///
/// # Errors
///
/// When a realm is unknown, names itself, names twice or ends what is not.
pub fn apply(world: &mut World, order: Order) -> Result<Happened, Refusal> {
    let (Order::Name { player, other } | Order::Drop { player, other }) = order;
    if !world.players.contains_key(&player) || !world.players.contains_key(&other) {
        return Err(Refusal::Unknown);
    }
    if player == other {
        return Err(Refusal::Itself);
    }
    let friends = &mut world.friends;
    match order {
        Order::Name { .. } => {
            if !friends.named.entry(player).or_default().insert(other) {
                return Err(Refusal::Already);
            }
            Ok(Happened::Named {
                player,
                other,
                mutual: friends.befriended(player, other),
            })
        }
        Order::Drop { .. } => {
            let mine = friends.named.get_mut(&player).is_some_and(|names| names.remove(&other));
            let theirs = friends.named.get_mut(&other).is_some_and(|names| names.remove(&player));
            friends.named.retain(|_, names| !names.is_empty());
            if mine || theirs {
                Ok(Happened::Dropped { player, other })
            } else {
                Err(Refusal::Strangers)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use polis_config::{GameMs, Settings};

    use super::*;
    use crate::world::Command;

    fn three() -> World {
        let settings = Settings::defaults();
        let mut world = World::default();
        for name in ["Lea", "Nox", "Kaltmark"] {
            world
                .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        world
    }

    const LEA: PlayerId = PlayerId(1);
    const NOX: PlayerId = PlayerId(2);
    const KALT: PlayerId = PlayerId(3);

    fn name(player: PlayerId, other: PlayerId) -> Order {
        Order::Name { player, other }
    }

    #[test]
    fn two_realms_are_friends_once_both_named_each_other() {
        let mut world = three();
        assert_eq!(
            apply(&mut world, name(LEA, NOX)),
            Ok(Happened::Named {
                player: LEA,
                other: NOX,
                mutual: false
            })
        );
        assert!(!world.friends.befriended(LEA, NOX));
        assert_eq!(world.friends.asked(LEA), vec![NOX]);
        assert_eq!(world.friends.asking(NOX), vec![LEA]);
        assert_eq!(world.friends.asking(LEA), Vec::new());
        assert_eq!(apply(&mut world, name(LEA, NOX)), Err(Refusal::Already));
        assert_eq!(
            apply(&mut world, name(NOX, LEA)),
            Ok(Happened::Named {
                player: NOX,
                other: LEA,
                mutual: true
            })
        );
        assert!(world.friends.befriended(LEA, NOX) && world.friends.befriended(NOX, LEA));
        assert!(!world.friends.befriended(LEA, KALT));
        assert_eq!(world.friends.friends_of(LEA), vec![NOX]);
        assert_eq!(world.friends.asked(LEA), Vec::new());
        assert_eq!(world.friends.asking(NOX), Vec::new());
    }

    #[test]
    fn ending_a_friendship_ends_it_on_both_sides() {
        let mut world = three();
        apply(&mut world, name(LEA, NOX)).unwrap();
        apply(&mut world, name(NOX, LEA)).unwrap();
        apply(&mut world, name(LEA, KALT)).unwrap();
        let ended = Order::Drop {
            player: NOX,
            other: LEA,
        };
        assert_eq!(
            apply(&mut world, ended),
            Ok(Happened::Dropped {
                player: NOX,
                other: LEA
            })
        );
        assert!(!world.friends.befriended(LEA, NOX));
        assert_eq!(world.friends.asking(NOX), Vec::new(), "no offer is left");
        assert_eq!(world.friends.friends_of(LEA), Vec::new());
        assert_eq!(world.friends.asked(LEA), vec![KALT]);
        assert_eq!(apply(&mut world, ended), Err(Refusal::Strangers));
        let withdrawn = Order::Drop {
            player: LEA,
            other: KALT,
        };
        assert!(apply(&mut world, withdrawn).is_ok(), "an offer can be withdrawn");
        assert!(world.friends.named.is_empty());
        let declined = Order::Drop {
            player: KALT,
            other: LEA,
        };
        apply(&mut world, name(LEA, KALT)).unwrap();
        assert!(apply(&mut world, declined).is_ok(), "an offer can be declined");
        assert!(world.friends.named.is_empty());
    }

    #[test]
    fn nobody_names_itself_or_a_stranger_realm() {
        let mut world = three();
        assert_eq!(apply(&mut world, name(LEA, LEA)), Err(Refusal::Itself));
        assert_eq!(apply(&mut world, name(LEA, PlayerId(9))), Err(Refusal::Unknown));
        assert_eq!(apply(&mut world, name(PlayerId(9), LEA)), Err(Refusal::Unknown));
        assert!(world.friends.named.is_empty());
    }
}
