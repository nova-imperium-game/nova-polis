//! The battlefield of a world: a tile field with terrain, drawn once when the
//! first troops land (§81). Rows are offset: an odd row sits half a field onto
//! the east. The landing zone is the western column, the fortress stands
//! near the eastern edge in the middle row.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use polis_config::{GameMs, Param, Settings};

use crate::rng::Rng;
use crate::universe::{PER_MILLE, Place};

/// The terrain of one tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Terrain {
    /// No effect.
    Plain,
    /// Costs more steps; the defender takes less damage from fire.
    Ruins,
    /// Costs more steps; the defender's fire hits harder.
    Height,
    /// Impassable.
    Crater,
    /// The defender is better protected.
    Suburb,
    /// The goal: who takes it holds the world.
    Fortress,
    /// Where troops land; attackers are refilled here.
    Landing,
}

impl Terrain {
    /// The terrain of a roll in ‰ for the shares of craters, ruins and heights.
    fn rolled(roll: i64, craters: i64, ruins: i64, rises: i64) -> Self {
        if roll < craters {
            Terrain::Crater
        } else if roll < craters + ruins {
            Terrain::Ruins
        } else if roll < craters + ruins + rises {
            Terrain::Height
        } else {
            Terrain::Plain
        }
    }

    /// The German name.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Terrain::Plain => "Ebene",
            Terrain::Ruins => "Ruinenfeld",
            Terrain::Height => "Höhe",
            Terrain::Crater => "Krater",
            Terrain::Suburb => "Vorstadt",
            Terrain::Fortress => "Festung",
            Terrain::Landing => "Landezone",
        }
    }

    /// What it does, in German.
    #[must_use]
    pub fn effect(self) -> &'static str {
        match self {
            Terrain::Plain => "Keine Wirkung.",
            Terrain::Ruins => "Kostet mehr Schritte. Der Verteidiger erleidet weniger Schaden durch Beschuss.",
            Terrain::Height => "Kostet mehr Schritte. Fernkämpfer des Verteidigers treffen stärker.",
            Terrain::Crater => "Unpassierbar.",
            Terrain::Suburb => "Der Verteidiger ist besser geschützt.",
            Terrain::Fortress => "Das Ziel. Der Verteidiger ist am besten geschützt. Wer sie nimmt, hat die Welt.",
            Terrain::Landing => "Hier landen die Truppen. Angreifer werden hier jeden Zug aufgefüllt.",
        }
    }

    /// The steps it costs onto enter; `None` when impassable.
    #[must_use]
    pub fn steps(self, settings: &Settings, moment: GameMs) -> Option<i64> {
        match self {
            Terrain::Crater => None,
            Terrain::Ruins | Terrain::Height => Some(settings.value(Param::GroundRoughSteps, moment)),
            Terrain::Plain | Terrain::Suburb | Terrain::Fortress | Terrain::Landing => Some(1),
        }
    }
}

/// The tile field of one world.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Field {
    /// Hexes per row.
    pub width: u32,
    /// The terrain, row by row.
    pub terrain: Vec<Terrain>,
}

impl Field {
    /// The number of rows.
    #[must_use]
    pub fn height(&self) -> u32 {
        u32::try_from(self.terrain.len()).unwrap_or(0) / self.width.max(1)
    }

    /// The terrain of `tile`; a crater outside the field.
    #[must_use]
    pub fn terrain(&self, tile: u32) -> Terrain {
        self.terrain
            .get(usize::try_from(tile).unwrap_or(usize::MAX))
            .copied()
            .unwrap_or(Terrain::Crater)
    }

    /// The tile of the fortress.
    #[must_use]
    pub fn fortress(&self) -> u32 {
        self.hexes()
            .find(|tile| self.terrain(*tile) == Terrain::Fortress)
            .unwrap_or(0)
    }

    /// Every tile.
    pub fn hexes(&self) -> impl Iterator<Item = u32> + use<> {
        0..u32::try_from(self.terrain.len()).unwrap_or(0)
    }

    /// The neighbours of `tile` on the field.
    #[must_use]
    pub fn neighbours(&self, tile: u32) -> Vec<u32> {
        let (width, height) = (i64::from(self.width), i64::from(self.height()));
        let (column, row) = (i64::from(tile) % width, i64::from(tile) / width);
        let shift = row & 1;
        let offsets = [
            (shift, -1),
            (1, 0),
            (shift, 1),
            (shift - 1, 1),
            (-1, 0),
            (shift - 1, -1),
        ];
        offsets
            .iter()
            .filter_map(|(east, south)| {
                let (next_column, next_row) = (column + east, row + south);
                let inside = (0..width).contains(&next_column) && (0..height).contains(&next_row);
                inside
                    .then(|| u32::try_from(next_row * width + next_column).ok())
                    .flatten()
            })
            .collect()
    }

    /// The hexes `start` reaches with `steps`, with the steps each costs;
    /// `blocked` hexes cannot be entered. `start` itself is not in the map.
    #[must_use]
    pub fn reach(
        &self,
        settings: &Settings,
        moment: GameMs,
        start: u32,
        steps: i64,
        blocked: &BTreeSet<u32>,
    ) -> BTreeMap<u32, i64> {
        let mut best = BTreeMap::from([(start, 0)]);
        let mut queue = VecDeque::from([start]);
        while let Some(here) = queue.pop_front() {
            let spent = best[&here];
            for next in self.neighbours(here) {
                let Some(cost) = self.terrain(next).steps(settings, moment) else {
                    continue;
                };
                let total = spent + cost;
                if total > steps || blocked.contains(&next) || best.get(&next).is_some_and(|known| *known <= total) {
                    continue;
                }
                best.insert(next, total);
                queue.push_back(next);
            }
        }
        best.remove(&start);
        best
    }

    /// The fewest hexes between `from` and `onto`, ignoring terrain.
    #[must_use]
    pub fn distance(&self, from: u32, onto: u32) -> u32 {
        let mut seen = BTreeMap::from([(from, 0_u32)]);
        let mut queue = VecDeque::from([from]);
        while let Some(here) = queue.pop_front() {
            if here == onto {
                return seen[&here];
            }
            for next in self.neighbours(here) {
                if !seen.contains_key(&next) {
                    seen.insert(next, seen[&here] + 1);
                    queue.push_back(next);
                }
            }
        }
        u32::MAX
    }

    /// Draws the field of `world`: the same world and numbers give the same field.
    #[must_use]
    pub fn draw(settings: &Settings, moment: GameMs, world: Place) -> Self {
        let value = |param| settings.value(param, moment);
        let width = u32::try_from(value(Param::GroundFieldWidth)).unwrap_or(1).max(1);
        let height = u32::try_from(value(Param::GroundFieldHeight)).unwrap_or(1).max(1);
        let mut random = Rng::new(u64::try_from(value(Param::UniverseSeed)).unwrap_or(0));
        for part in [world.galaxy, world.system, world.position] {
            random = Rng::new(random.next_u64() ^ u64::from(part));
        }
        let from_edge = u32::try_from(value(Param::GroundFortressFromEdge))
            .unwrap_or(1)
            .clamp(1, width);
        let fortress = (height >> 1) * width + (width - from_edge);
        let (ruins, rises, craters) = (
            value(Param::GroundRuinsPermille),
            value(Param::GroundHeightPermille),
            value(Param::GroundCraterPermille),
        );
        let mut field = Field {
            width,
            terrain: Vec::new(),
        };
        for tile in 0..width * height {
            let roll = i64::try_from(random.below(u64::try_from(PER_MILLE).unwrap_or(1))).unwrap_or(0);
            let terrain = if tile % width == 0 {
                Terrain::Landing
            } else {
                Terrain::rolled(roll, craters, ruins, rises)
            };
            field.terrain.push(terrain);
        }
        field.terrain[usize::try_from(fortress).unwrap_or(0)] = Terrain::Fortress;
        for next in field.neighbours(fortress) {
            field.terrain[usize::try_from(next).unwrap_or(0)] = Terrain::Suburb;
        }
        if !field.open_way() {
            for terrain in &mut field.terrain {
                if *terrain == Terrain::Crater {
                    *terrain = Terrain::Plain;
                }
            }
        }
        field
    }

    /// Whether every landing tile has a way onto the fortress.
    fn open_way(&self) -> bool {
        let target = self.fortress();
        let mut seen = BTreeSet::from([target]);
        let mut queue = VecDeque::from([target]);
        while let Some(here) = queue.pop_front() {
            for next in self.neighbours(here) {
                if self.terrain(next) != Terrain::Crater && seen.insert(next) {
                    queue.push_back(next);
                }
            }
        }
        self.hexes()
            .filter(|tile| self.terrain(*tile) == Terrain::Landing)
            .all(|tile| seen.contains(&tile))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(position: u32) -> Place {
        Place {
            galaxy: 1,
            system: 2,
            position,
        }
    }

    fn plain(width: u32, height: u32) -> Field {
        Field {
            width,
            terrain: vec![Terrain::Plain; usize::try_from(width * height).unwrap()],
        }
    }

    #[test]
    fn neighbours_of_offset_rows() {
        let field = plain(9, 7);
        assert_eq!(field.height(), 7);
        assert_eq!(field.neighbours(0), vec![1, 9]);
        // row 1 is shifted east: 10 touches 1, 2, 9, 11, 19, 20
        let mut middle = field.neighbours(10);
        middle.sort_unstable();
        assert_eq!(middle, vec![1, 2, 9, 11, 19, 20]);
        // row 2 is not: 20 touches 10, 11, 19, 21, 28, 29
        let mut even = field.neighbours(20);
        even.sort_unstable();
        assert_eq!(even, vec![10, 11, 19, 21, 28, 29]);
        let mut corner = field.neighbours(62);
        corner.sort_unstable();
        assert_eq!(corner, vec![52, 53, 61]);
        let mut east = field.neighbours(17);
        east.sort_unstable();
        assert_eq!(east, vec![8, 16, 26], "odd row at the east edge");
        assert_eq!(field.terrain(500), Terrain::Crater);
    }

    #[test]
    fn steps_follow_the_terrain() {
        let settings = Settings::defaults();
        let mut field = plain(5, 3);
        field.terrain[1] = Terrain::Ruins;
        field.terrain[5] = Terrain::Crater;
        let reach = field.reach(&settings, GameMs(0), 0, 2, &BTreeSet::new());
        assert_eq!(reach.get(&1), Some(&2));
        assert_eq!(reach.get(&5), None, "a crater cannot be entered");
        assert_eq!(reach.get(&0), None, "the start is not a goal");
        assert_eq!(reach.get(&2), None, "behind the ruins the steps run out");
        let wide = field.reach(&settings, GameMs(0), 0, 3, &BTreeSet::from([1]));
        assert_eq!(wide.get(&1), None, "an occupied hex blocks");
        assert_eq!(wide.get(&6), None, "only through the crater or the occupied hex");
        let all = field.reach(&settings, GameMs(0), 0, 3, &BTreeSet::new());
        assert_eq!(all.get(&2), Some(&3));
        assert_eq!(all.get(&6), Some(&3), "the cheaper way over the ruins");
        assert!(field.reach(&settings, GameMs(0), 0, 0, &BTreeSet::new()).is_empty());
        assert_eq!(Terrain::Height.steps(&settings, GameMs(0)), Some(2));
        assert_eq!(Terrain::Fortress.steps(&settings, GameMs(0)), Some(1));
    }

    #[test]
    fn a_cheaper_way_replaces_a_dearer_one() {
        let settings = Settings::defaults();
        let mut field = plain(3, 3);
        // 0 → 1 (ruins, 2) → 4; or 0 → 3 → 4 costs 2 as well; 0 → 1 costs 2 directly
        field.terrain[1] = Terrain::Height;
        let reach = field.reach(&settings, GameMs(0), 0, 4, &BTreeSet::new());
        assert_eq!(reach[&3], 1);
        assert_eq!(reach[&4], 2);
        assert_eq!(reach[&1], 2);
        assert_eq!(reach[&2], 3, "via 4 or 1 for three steps");
    }

    #[test]
    fn distance_counts_hexes() {
        let field = plain(9, 7);
        assert_eq!(field.distance(0, 0), 0);
        assert_eq!(field.distance(0, 1), 1);
        assert_eq!(field.distance(0, 8), 8);
        assert_eq!(field.distance(0, 9), 1);
        assert_eq!(field.distance(0, 18), 2);
        assert_eq!(field.distance(0, 999), u32::MAX);
    }

    #[test]
    fn the_field_is_drawn_with_landing_zone_and_fortress() {
        let settings = Settings::defaults();
        let field = Field::draw(&settings, GameMs(0), place(3));
        assert_eq!((field.width, field.height()), (9, 7));
        assert_eq!(field.fortress(), 3 * 9 + 7);
        assert_eq!(field.terrain(34), Terrain::Fortress);
        for tile in field.neighbours(34) {
            assert_eq!(field.terrain(tile), Terrain::Suburb);
        }
        for row in 0..7 {
            assert_eq!(field.terrain(row * 9), Terrain::Landing);
        }
        assert_eq!(
            field,
            Field::draw(&settings, GameMs(0), place(3)),
            "same world, same field"
        );
        assert_ne!(
            field,
            Field::draw(&settings, GameMs(0), place(4)),
            "another world, another field"
        );
        let kinds: BTreeSet<Terrain> = field.terrain.iter().copied().collect();
        assert!(kinds.contains(&Terrain::Plain));
        assert!(field.open_way());
        let landings = field
            .terrain
            .iter()
            .filter(|terrain| **terrain == Terrain::Landing)
            .count();
        assert_eq!(landings, 7);
    }

    #[test]
    fn the_shares_of_terrain_follow_the_numbers() {
        let mut settings = Settings::defaults();
        for (param, value) in [
            (Param::GroundRuinsPermille, 1000),
            (Param::GroundCraterPermille, 0),
            (Param::GroundHeightPermille, 0),
        ] {
            settings.change(param, value, GameMs(0), true).unwrap();
        }
        let ruins = Field::draw(&settings, GameMs(0), place(1));
        let middle: Vec<Terrain> = ruins
            .hexes()
            .filter(|tile| {
                tile % 9 != 0 && ruins.terrain(*tile) != Terrain::Fortress && ruins.terrain(*tile) != Terrain::Suburb
            })
            .map(|tile| ruins.terrain(tile))
            .collect();
        assert!(middle.iter().all(|terrain| *terrain == Terrain::Ruins));
        settings.change(Param::GroundRuinsPermille, 0, GameMs(1), true).unwrap();
        settings
            .change(Param::GroundHeightPermille, 1000, GameMs(1), true)
            .unwrap();
        let rises = Field::draw(&settings, GameMs(1), place(1));
        assert_eq!(rises.terrain(1), Terrain::Height);
        assert_eq!(rises.terrain(10), Terrain::Height);
        settings
            .change(Param::GroundHeightPermille, 0, GameMs(2), true)
            .unwrap();
        let flat = Field::draw(&settings, GameMs(2), place(1));
        assert_eq!(flat.terrain(1), Terrain::Plain);
    }

    #[test]
    fn craters_never_cut_the_way() {
        let mut settings = Settings::defaults();
        settings
            .change(Param::GroundCraterPermille, 1000, GameMs(0), true)
            .unwrap();
        let field = Field::draw(&settings, GameMs(0), place(1));
        assert!(
            field.terrain.iter().all(|terrain| *terrain != Terrain::Crater),
            "a blocked field is cleared"
        );
        assert!(field.open_way());
        let mut cut = plain(4, 3);
        cut.terrain[0] = Terrain::Landing;
        cut.terrain[4] = Terrain::Landing;
        cut.terrain[6] = Terrain::Fortress;
        cut.terrain[1] = Terrain::Crater;
        cut.terrain[5] = Terrain::Crater;
        cut.terrain[9] = Terrain::Crater;
        assert!(!cut.open_way());
        cut.terrain[9] = Terrain::Plain;
        assert!(cut.open_way());
    }

    #[test]
    fn every_terrain_is_described() {
        for terrain in [
            Terrain::Plain,
            Terrain::Ruins,
            Terrain::Height,
            Terrain::Crater,
            Terrain::Suburb,
            Terrain::Fortress,
            Terrain::Landing,
        ] {
            assert!(!terrain.label().is_empty() && terrain.effect().ends_with('.'));
        }
        assert_eq!(Terrain::Crater.steps(&Settings::defaults(), GameMs(0)), None);
    }

    #[test]
    fn terrain_reads_in_german_and_rolls_by_shares() {
        let labels: Vec<&str> = [
            Terrain::Plain,
            Terrain::Ruins,
            Terrain::Height,
            Terrain::Crater,
            Terrain::Suburb,
            Terrain::Fortress,
            Terrain::Landing,
        ]
        .into_iter()
        .map(Terrain::label)
        .collect();
        assert_eq!(
            labels,
            [
                "Ebene",
                "Ruinenfeld",
                "Höhe",
                "Krater",
                "Vorstadt",
                "Festung",
                "Landezone"
            ]
        );
        let rolled = |roll| Terrain::rolled(roll, 10, 20, 30);
        assert_eq!(rolled(9), Terrain::Crater);
        assert_eq!(rolled(10), Terrain::Ruins);
        assert_eq!(rolled(29), Terrain::Ruins);
        assert_eq!(rolled(30), Terrain::Height);
        assert_eq!(rolled(59), Terrain::Height);
        assert_eq!(rolled(60), Terrain::Plain);
        assert_eq!(rolled(0), Terrain::Crater);
    }

    #[test]
    fn the_field_of_a_world_is_always_the_same() {
        let settings = Settings::defaults();
        let field = Field::draw(
            &settings,
            GameMs(0),
            Place {
                galaxy: 1,
                system: 2,
                position: 3,
            },
        );
        let drawn: String = field
            .hexes()
            .map(|tile| field.terrain(tile).label().chars().next().unwrap_or(' '))
            .collect();
        assert_eq!(drawn, "LEEEHHEKELEEEHRERELHEERHEVVLHRHEHVFVLREEEEEVVLEHREEHERLEEEEEEKH");
    }
}
