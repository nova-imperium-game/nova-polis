//! The ground war (§11, §24, §81, §82; okf/features/ground-war.md): one war
//! in three steps. Prepare: design regiments and raise them into armies on
//! an own world. Land: an army lands on a foreign world and the tile field of
//! that world opens. Campaign: armies move a few steps per turn, battles are
//! carried out by open rules, and who takes the fortress holds the world.

pub mod battle;
pub mod field;
pub mod marks;
pub mod orders;
pub mod troops;

use std::collections::{BTreeMap, BTreeSet};

use polis_config::{GameMs, Param, Settings};

pub use battle::{Outcome, Side, Support, Tactic, Unit};
pub use field::{Field, Terrain};
pub use orders::{GroundEvent, GroundOrder};
pub use troops::{Armour, Design, Gear, Stats, TroopClass, Weapon};

use crate::universe::{PER_MILLE, Place, Price};
use crate::world::PlayerId;

/// An army, numbered in the round.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct ArmyId(pub u32);

/// A design, numbered in the round.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct DesignId(pub u32);

/// How an army moves this turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Stance {
    /// The usual steps.
    March,
    /// More steps, weaker in the battle of this turn.
    Forced,
    /// No step; better protected and refilled every turn.
    Entrenched,
}

impl Stance {
    /// Every stance.
    pub const ALL: &[Stance] = &[Stance::March, Stance::Forced, Stance::Entrenched];

    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Stance::March => "Marsch",
            Stance::Forced => "Eilmarsch",
            Stance::Entrenched => "Verschanzt",
        }
    }

    /// The code of the windows.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Stance::March => "marsch",
            Stance::Forced => "eil",
            Stance::Entrenched => "schanz",
        }
    }

    /// The stance with this code.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|stance| stance.code() == code)
    }

    /// The steps per turn.
    #[must_use]
    pub fn steps(self, settings: &Settings, moment: GameMs) -> i64 {
        match self {
            Stance::March => settings.value(Param::GroundMarchSteps, moment),
            Stance::Forced => settings.value(Param::GroundForcedSteps, moment),
            Stance::Entrenched => 0,
        }
    }
}

/// A regiment of an army.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Regiment {
    /// Its design.
    pub design: DesignId,
    /// Its soldiers kept.
    pub soldiers: i64,
}

/// An army: regiments that move and fight together.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Army {
    /// Whose army; `None` for the militia of a world without a lord.
    pub owner: Option<PlayerId>,
    /// The name.
    pub name: String,
    /// The world it stands on.
    pub world: Place,
    /// Its tile on the battlefield of that world; `None` in garrison.
    pub tile: Option<u32>,
    /// How it moves.
    pub stance: Stance,
    /// The steps left this turn.
    pub steps: i64,
    /// Whether it moved or fought this turn (then the stance is fixed).
    pub acted: bool,
    /// The tactic it answers an attack with.
    pub tactic: Tactic,
    /// The regiments.
    pub regiments: Vec<Regiment>,
}

impl Army {
    /// The soldiers of the army.
    #[must_use]
    pub fn soldiers(&self) -> i64 {
        self.regiments.iter().map(|regiment| regiment.soldiers).sum()
    }
}

/// A battle as the world remembers it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Report {
    /// When.
    pub happened: GameMs,
    /// The attacking army and its owner.
    pub attacker: (ArmyId, Option<PlayerId>),
    /// The defending army and its owner.
    pub defender: (ArmyId, Option<PlayerId>),
    /// What happened, in German.
    pub text: String,
}

/// The battlefield of a world while troops of more than one side stand on it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Front {
    /// The tile field.
    pub field: Field,
    /// The number of the turn (1, 2, …).
    pub turn: u32,
    /// When the turn began.
    pub turn_start: GameMs,
    /// The command points each player spent this turn.
    pub spent: BTreeMap<PlayerId, i64>,
}

impl Front {
    /// The command points `player` has left this turn.
    #[must_use]
    pub fn points_left(&self, settings: &Settings, moment: GameMs, player: PlayerId) -> i64 {
        settings.value(Param::GroundPointsPerTurn, moment) - self.spent.get(&player).copied().unwrap_or(0)
    }

    /// When the next turn begins.
    #[must_use]
    pub fn next_turn(&self, settings: &Settings) -> GameMs {
        GameMs(self.turn_start.0 + settings.value(Param::GroundTurnMs, self.turn_start))
    }
}

/// Everything of the ground war in a round.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Ground {
    /// The designs.
    pub designs: BTreeMap<DesignId, Design>,
    /// The armies.
    pub armies: BTreeMap<ArmyId, Army>,
    /// The battlefields by world.
    pub fronts: BTreeMap<Place, Front>,
    /// The last battles by world, newest last; they outlast the battlefield.
    pub reports: BTreeMap<Place, Vec<Report>>,
    /// The armies raised so far; the next one gets the number after it.
    pub armies_made: u32,
    /// The designs made so far.
    pub designs_made: u32,
}

impl Ground {
    /// Whether nothing of the ground war exists yet.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.designs.is_empty() && self.armies.is_empty() && self.fronts.is_empty() && self.reports.is_empty()
    }

    /// The armies on the battlefield of `world`, with their hexes.
    pub fn on_field(&self, world: Place) -> impl Iterator<Item = (ArmyId, &Army, u32)> {
        self.armies
            .iter()
            .filter(move |(_, army)| army.world == world)
            .filter_map(|(id, army)| army.tile.map(|tile| (*id, army, tile)))
    }

    /// The occupied hexes of the battlefield of `world`.
    #[must_use]
    pub fn occupied(&self, world: Place) -> BTreeSet<u32> {
        self.on_field(world).map(|(_, _, tile)| tile).collect()
    }

    /// The army on `tile` of the battlefield of `world`.
    #[must_use]
    pub fn army_at(&self, world: Place, tile: u32) -> Option<ArmyId> {
        self.on_field(world)
            .find(|(_, _, there)| *there == tile)
            .map(|(id, _, _)| id)
    }

    /// The values of a regiment of `design`.
    #[must_use]
    pub fn stats(&self, settings: &Settings, moment: GameMs, design: DesignId) -> Option<Stats> {
        self.designs.get(&design).map(|design| design.stats(settings, moment))
    }

    /// The price of a regiment of `design`.
    #[must_use]
    pub fn price(&self, settings: &Settings, moment: GameMs, design: DesignId) -> Option<Price> {
        self.stats(settings, moment, design).map(|stats| stats.price)
    }

    /// The strength of an army: the sum of soldiers × attack × hit points, in
    /// thousands, as a rough number for the windows.
    #[must_use]
    pub fn strength(&self, settings: &Settings, moment: GameMs, army: &Army) -> i64 {
        army.regiments
            .iter()
            .filter_map(|regiment| {
                self.stats(settings, moment, regiment.design).map(|stats| {
                    regiment
                        .soldiers
                        .saturating_mul(stats.toughness)
                        .saturating_mul(stats.attack)
                        / PER_MILLE
                })
            })
            .sum()
    }

    /// Lets every turn of every battlefield that ends by `until` pass:
    /// steps and command points are renewed, entrenched armies and attackers
    /// on the landing zone are refilled. `lords` names the owner of each world.
    pub fn advance(&mut self, settings: &Settings, until: GameMs, lords: &BTreeMap<Place, Option<PlayerId>>) {
        let places: Vec<Place> = self.fronts.keys().copied().collect();
        for place in places {
            while let Some(front) = self.fronts.get_mut(&place) {
                let next = front.next_turn(settings);
                if next > until {
                    break;
                }
                front.turn += 1;
                front.turn_start = next;
                front.spent.clear();
                let terrain = front.field.clone();
                let lord = lords.get(&place).copied().flatten();
                self.new_turn(settings, next, place, &terrain, lord);
            }
        }
    }

    fn new_turn(&mut self, settings: &Settings, moment: GameMs, place: Place, field: &Field, lord: Option<PlayerId>) {
        let value = |param| settings.value(param, moment);
        let members: Vec<ArmyId> = self.on_field(place).map(|(id, _, _)| id).collect();
        for id in members {
            let Some(army) = self.armies.get(&id) else { continue };
            let refill = if army.stance == Stance::Entrenched {
                value(Param::GroundEntrenchRefillPermille)
            } else if army.owner != lord && army.tile.is_some_and(|tile| field.terrain(tile) == Terrain::Landing) {
                value(Param::GroundLandingRefillPermille)
            } else {
                0
            };
            let full: Vec<i64> = army
                .regiments
                .iter()
                .map(|regiment| {
                    self.stats(settings, moment, regiment.design)
                        .map_or(regiment.soldiers, |stats| stats.soldiers)
                })
                .collect();
            let Some(army) = self.armies.get_mut(&id) else { continue };
            army.steps = army.stance.steps(settings, moment);
            army.acted = false;
            for (regiment, most) in army.regiments.iter_mut().zip(full) {
                regiment.soldiers =
                    (regiment.soldiers + most.saturating_mul(refill) / PER_MILLE).min(most.max(regiment.soldiers));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place() -> Place {
        Place {
            galaxy: 1,
            system: 1,
            position: 1,
        }
    }

    fn design() -> Design {
        Design {
            owner: Some(PlayerId(1)),
            name: "Linie".to_owned(),
            class: TroopClass::Infantry,
            weapon: Weapon::Standard,
            armour: Armour::Standard,
            gear: Gear::Banner,
        }
    }

    fn army(owner: Option<PlayerId>, tile: Option<u32>, stance: Stance) -> Army {
        Army {
            owner,
            name: "1. Armee".to_owned(),
            world: place(),
            tile,
            stance,
            steps: 0,
            acted: true,
            tactic: Tactic::Hold,
            regiments: vec![Regiment {
                design: DesignId(1),
                soldiers: 20,
            }],
        }
    }

    fn ground() -> Ground {
        let settings = Settings::defaults();
        let mut ground = Ground::default();
        assert!(ground.is_empty());
        ground.designs.insert(DesignId(1), design());
        ground
            .armies
            .insert(ArmyId(1), army(Some(PlayerId(1)), Some(0), Stance::March));
        ground
            .armies
            .insert(ArmyId(2), army(None, Some(34), Stance::Entrenched));
        ground
            .armies
            .insert(ArmyId(3), army(Some(PlayerId(1)), None, Stance::March));
        ground
            .armies
            .insert(ArmyId(4), army(Some(PlayerId(2)), Some(5), Stance::Forced));
        ground.fronts.insert(
            place(),
            Front {
                field: Field::draw(&settings, GameMs(0), place()),
                turn: 1,
                turn_start: GameMs(0),
                spent: BTreeMap::from([(PlayerId(1), 2)]),
            },
        );
        ground
    }

    #[test]
    fn stances_have_steps() {
        let settings = Settings::defaults();
        assert_eq!(Stance::March.steps(&settings, GameMs(0)), 3);
        assert_eq!(Stance::Forced.steps(&settings, GameMs(0)), 5);
        assert_eq!(Stance::Entrenched.steps(&settings, GameMs(0)), 0);
        for stance in Stance::ALL {
            assert_eq!(Stance::from_code(stance.code()), Some(*stance));
        }
        let labels: Vec<&str> = Stance::ALL.iter().map(|stance| stance.label()).collect();
        assert_eq!(labels, ["Marsch", "Eilmarsch", "Verschanzt"]);
        assert_eq!(Stance::from_code("x"), None);
    }

    #[test]
    fn the_ground_is_empty_only_without_anything() {
        assert!(Ground::default().is_empty());
        let mut designs = Ground::default();
        designs.designs.insert(
            DesignId(1),
            Design {
                owner: None,
                name: String::new(),
                class: TroopClass::Infantry,
                weapon: Weapon::Standard,
                armour: Armour::Standard,
                gear: Gear::Banner,
            },
        );
        assert!(!designs.is_empty());
        let mut reports = Ground::default();
        reports.reports.insert(
            Place {
                galaxy: 1,
                system: 1,
                position: 1,
            },
            Vec::new(),
        );
        assert!(!reports.is_empty());
    }

    #[test]
    fn the_field_knows_who_stands_where() {
        let ground = ground();
        assert!(!ground.is_empty());
        assert_eq!(ground.occupied(place()), BTreeSet::from([0, 5, 34]));
        assert_eq!(ground.army_at(place(), 34), Some(ArmyId(2)));
        assert_eq!(ground.army_at(place(), 3), None);
        assert_eq!(ground.on_field(place()).count(), 3, "the garrison is not on the field");
        let settings = Settings::defaults();
        let lea = &ground.armies[&ArmyId(1)];
        assert_eq!(lea.soldiers(), 20);
        assert_eq!(ground.strength(&settings, GameMs(0), lea), 6);
        assert_eq!(ground.stats(&settings, GameMs(0), DesignId(9)), None);
        assert_eq!(
            ground.price(&settings, GameMs(0), DesignId(1)),
            Some(Price {
                adamant: 945,
                psikristall: 210
            })
        );
    }

    #[test]
    fn a_turn_renews_steps_points_and_men() {
        let settings = Settings::defaults();
        let mut ground = ground();
        let front = &ground.fronts[&place()];
        assert_eq!(front.points_left(&settings, GameMs(0), PlayerId(1)), 0);
        assert_eq!(front.points_left(&settings, GameMs(0), PlayerId(2)), 2);
        assert_eq!(front.next_turn(&settings), GameMs(3_600_000));
        let lords = BTreeMap::from([(place(), Some(PlayerId(2)))]);
        ground.advance(&settings, GameMs(3_599_999), &lords);
        assert_eq!(ground.fronts[&place()].turn, 1, "not yet");
        ground.advance(&settings, GameMs(7_200_000), &lords);
        let front = &ground.fronts[&place()];
        assert_eq!((front.turn, front.turn_start), (3, GameMs(7_200_000)));
        assert!(front.spent.is_empty());
        let lea = &ground.armies[&ArmyId(1)];
        assert_eq!((lea.steps, lea.acted), (3, false));
        // two turns on the landing zone: 20 + 2 × 30 soldiers
        assert_eq!(lea.regiments[0].soldiers, 80);
        let militia = &ground.armies[&ArmyId(2)];
        assert_eq!(militia.steps, 0);
        // two turns entrenched: 20 + 2 × 9 soldiers (80 ‰ of 120)
        assert_eq!(militia.regiments[0].soldiers, 38);
        let tom = &ground.armies[&ArmyId(4)];
        assert_eq!(
            (tom.steps, tom.regiments[0].soldiers),
            (5, 20),
            "no refill off the landing zone"
        );
        let garrison = &ground.armies[&ArmyId(3)];
        assert_eq!(
            (garrison.steps, garrison.regiments[0].soldiers),
            (0, 20),
            "only the field has turns"
        );
    }

    #[test]
    fn the_lord_is_not_refilled_on_the_landing_zone_and_nobody_above_full() {
        let settings = Settings::defaults();
        let mut ground = ground();
        ground.armies.get_mut(&ArmyId(1)).unwrap().regiments[0].soldiers = 110;
        let lords = BTreeMap::from([(place(), Some(PlayerId(1)))]);
        ground.advance(&settings, GameMs(3_600_000), &lords);
        assert_eq!(ground.armies[&ArmyId(1)].regiments[0].soldiers, 110);
        let lords = BTreeMap::new();
        ground.advance(&settings, GameMs(7_200_000), &lords);
        assert_eq!(ground.armies[&ArmyId(1)].regiments[0].soldiers, 120, "full is full");
        ground.armies.get_mut(&ArmyId(1)).unwrap().regiments[0].soldiers = 130;
        ground.advance(&settings, GameMs(10_800_000), &lords);
        assert_eq!(
            ground.armies[&ArmyId(1)].regiments[0].soldiers,
            130,
            "more than full stays"
        );
        ground.armies.get_mut(&ArmyId(2)).unwrap().regiments[0] = Regiment {
            design: DesignId(9),
            soldiers: 20,
        };
        ground.advance(&settings, GameMs(14_400_000), &lords);
        assert_eq!(
            ground.armies[&ArmyId(2)].regiments[0].soldiers,
            20,
            "an unknown design is not refilled"
        );
    }
}
