//! The drift of the galaxies (section 16): the ways between galaxies grow
//! longer week by week, and now and then two galaxies come close for some
//! days (a drift conjunction, section 90), known weeks ahead.

use polis_config::{GameMs, Param, Settings};

use crate::rng::Rng;
use crate::universe::{PER_MILLE, SystemRef, Universe};

/// Two galaxies close to each other for a while.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Conjunction {
    /// One galaxy.
    pub first: u32,
    /// The other, larger number.
    pub second: u32,
    /// When it begins.
    pub begins: GameMs,
    /// When it ends.
    pub ends: GameMs,
}

impl Conjunction {
    /// Whether it joins the galaxies `pair` (smaller first).
    #[must_use]
    pub fn joins(&self, pair: (u32, u32)) -> bool {
        (self.first, self.second) == pair
    }

    /// Whether it is under way at `moment`.
    #[must_use]
    pub fn is_on(&self, moment: GameMs) -> bool {
        self.begins <= moment && moment < self.ends
    }
}

/// The length of a vector in map units.
#[must_use]
pub fn length(east: i64, south: i64) -> i64 {
    let squared = i128::from(east) * i128::from(east) + i128::from(south) * i128::from(south);
    i64::try_from(squared.isqrt()).unwrap_or(i64::MAX)
}

/// The centre of the systems of `galaxy`.
#[must_use]
pub fn centre(universe: &Universe, galaxy: u32) -> Option<(i64, i64)> {
    let stars: Vec<(i64, i64)> = universe
        .systems
        .iter()
        .filter(|(system, _)| system.galaxy == galaxy)
        .map(|(_, star)| (star.east, star.south))
        .collect();
    let count = i64::try_from(stars.len()).ok().filter(|count| *count > 0)?;
    let east: i64 = stars.iter().map(|star| star.0).sum();
    let south: i64 = stars.iter().map(|star| star.1).sum();
    Some((east / count, south / count))
}

fn point(universe: &Universe, system: SystemRef) -> Option<(i64, i64)> {
    universe.systems.get(&system).map(|star| (star.east, star.south))
}

/// The distance between two systems at `moment`, in map units: between
/// galaxies it grows by `gates.drift_per_week` ‰ a week.
#[must_use]
pub fn distance(
    universe: &Universe,
    settings: &Settings,
    moment: GameMs,
    from: SystemRef,
    target: SystemRef,
) -> Option<i64> {
    let (here, there) = (point(universe, from)?, point(universe, target)?);
    let straight = length(here.0 - there.0, here.1 - there.1);
    if from.galaxy == target.galaxy {
        return Some(straight);
    }
    let week = settings.value(Param::GatesWeekMs, moment).max(1);
    let grown =
        i128::from(straight) * i128::from(settings.value(Param::GatesDriftPerWeek, moment)) * i128::from(moment.0)
            / (i128::from(week) * i128::from(PER_MILLE));
    Some(straight.saturating_add(i64::try_from(grown).unwrap_or(i64::MAX)))
}

/// The distance of `system` to the nearest point of the line between `from`
/// and `target`, in map units (the limit of a corridor's exit, section 89).
#[must_use]
pub fn from_line(universe: &Universe, system: SystemRef, from: SystemRef, target: SystemRef) -> Option<i64> {
    let (spot, start, end) = (
        point(universe, system)?,
        point(universe, from)?,
        point(universe, target)?,
    );
    let (along_east, along_south) = (i128::from(end.0 - start.0), i128::from(end.1 - start.1));
    let (spot_east, spot_south) = (i128::from(spot.0 - start.0), i128::from(spot.1 - start.1));
    let product = spot_east * along_east + spot_south * along_south;
    let squared = along_east * along_east + along_south * along_south;
    if product <= 0 || squared == 0 {
        return Some(length(spot.0 - start.0, spot.1 - start.1));
    }
    if product >= squared {
        return Some(length(spot.0 - end.0, spot.1 - end.1));
    }
    let cross = (spot_east * along_south - spot_south * along_east).abs();
    i64::try_from(cross / squared.isqrt().max(1)).ok()
}

/// The conjunction number `index` (1, 2, …), if the universe has two galaxies.
#[must_use]
pub fn conjunction(universe: &Universe, settings: &Settings, index: i64) -> Option<Conjunction> {
    let galaxies: Vec<u32> = universe.galaxies.keys().copied().collect();
    let count = u64::try_from(galaxies.len()).unwrap_or(0);
    galaxies.get(1)?;
    let start = GameMs(0);
    let every = settings.value(Param::GatesConjunctionEveryMs, start);
    let seed = u64::try_from(settings.value(Param::UniverseSeed, start)).unwrap_or(0);
    let mut random = Rng::new(seed.wrapping_add(u64::try_from(index).unwrap_or(0)));
    let first = random.below(count);
    let second = (first + 1 + random.below(count - 1)) % count;
    let pick = |place: u64| galaxies.get(usize::try_from(place).unwrap_or(0)).copied().unwrap_or(0);
    let (low, high) = (pick(first.min(second)), pick(first.max(second)));
    let begins = GameMs(every.saturating_mul(index));
    Some(Conjunction {
        first: low,
        second: high,
        begins,
        ends: GameMs(begins.0 + settings.value(Param::GatesConjunctionMs, start)),
    })
}

/// The conjunction under way at `moment`.
#[must_use]
pub fn current(universe: &Universe, settings: &Settings, moment: GameMs) -> Option<Conjunction> {
    let every = settings.value(Param::GatesConjunctionEveryMs, GameMs(0)).max(1);
    let index = moment.0 / every;
    conjunction(universe, settings, index).filter(|near| index > 0 && near.is_on(moment))
}

/// The conjunction a player knows at `moment`: the one under way, else the
/// next one once its notice time has come.
#[must_use]
pub fn known(universe: &Universe, settings: &Settings, moment: GameMs) -> Option<Conjunction> {
    if let Some(near) = current(universe, settings, moment) {
        return Some(near);
    }
    let every = settings.value(Param::GatesConjunctionEveryMs, GameMs(0)).max(1);
    let notice = settings.value(Param::GatesConjunctionNoticeMs, GameMs(0));
    conjunction(universe, settings, moment.0 / every + 1).filter(|next| next.begins.0 - notice <= moment.0)
}
