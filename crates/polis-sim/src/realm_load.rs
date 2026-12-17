//! Hundreds of worlds in one realm (Kat/L-16 of the study, issue #19): the
//! tick, the work of the governors and the exceptions that reach the ruler.
//! One player holds `worlds` worlds: the seat, `loose` worlds outside every
//! sector, the rest cut into sectors of `politics.sector_max_worlds` worlds
//! under governors (okf/features/politics.md, „Sectors“).
//!
//! `sim:sector-tick` measures real time (as `scripts/load.ts` does): a game
//! day of the large realm against a game day of the small one, so that a
//! world more costs about what one world costs (no work that grows with the
//! square of the worlds), and the large day within `day_ms_max`.
//! `sim:sector-exceptions` is deterministic: routine demands of the worlds of
//! sectors with a free hand are the governor's; only the worlds he may not
//! decide keep a demand or an uprising.

use std::time::{Duration, Instant};

use polis_config::{GameMs, Param, Settings};
use polis_core::politics::{self, Office, Order};
use polis_core::{Command, EventKind, Place, PlayerId, World};

use crate::round::DAY_MS;

/// A realm of many worlds, built through the rules where a command exists.
#[derive(Clone, Debug)]
pub struct Realm {
    /// The world.
    pub world: World,
    /// The numbers (the defaults).
    pub settings: Settings,
    /// The ruler.
    pub player: PlayerId,
    /// The seat world.
    pub seat: Place,
    /// The worlds outside every sector, the seat not included.
    pub loose: Vec<Place>,
    /// The worlds of the sectors.
    pub sectored: Vec<Place>,
    /// The sectors cut.
    pub sectors: usize,
}

/// Founds a realm of `worlds` worlds, `loose` of them (besides the seat)
/// outside every sector, the rest cut into sectors as large as the numbers
/// allow; `None` when the universe has too few free worlds or a command is
/// refused.
#[must_use]
pub fn found(worlds: usize, loose: usize) -> Option<Realm> {
    let settings = Settings::defaults();
    let mut world = World::default();
    let start = GameMs::default();
    let events = world
        .apply(&settings, start, &Command::Join { name: "Lea".to_owned() })
        .ok()?;
    let player = events.iter().find_map(|event| match event.kind {
        EventKind::Joined { player, .. } => Some(player),
        _ => None,
    })?;
    let seat = politics::seat(&world, player)?;
    let free: Vec<Place> = world
        .universe
        .planets
        .iter()
        .filter(|(_, planet)| planet.owner.is_none())
        .map(|(place, _)| *place)
        .take(worlds.checked_sub(1)?)
        .collect();
    if free.len() + 1 < worlds {
        return None;
    }
    for place in &free {
        world.universe.grant(*place, Some(player));
    }
    let (outside, inside) = free.split_at(loose.min(free.len()));
    let size = usize::try_from(settings.value(Param::PoliticsSectorMaxWorlds, start))
        .ok()?
        .max(1);
    let mut sectors = 0;
    for chunk in inside.chunks(size) {
        sectors += 1;
        let order = Order::CutSector {
            name: format!("Sektor {sectors}"),
            worlds: chunk.to_vec(),
        };
        world
            .apply(&settings, start, &Command::Politics { player, order })
            .ok()?;
    }
    Some(Realm {
        world,
        settings,
        player,
        seat,
        loose: outside.to_vec(),
        sectored: inside.to_vec(),
        sectors,
    })
}

impl Realm {
    /// Gives the governor of every sector a free hand.
    ///
    /// # Errors
    ///
    /// The refusal of the rules, as text.
    pub fn free_hands(&mut self, moment: GameMs) -> Result<(), String> {
        for sector in 0..self.sectors {
            self.order(moment, Order::FreeHand { sector, free: true })?;
        }
        Ok(())
    }

    /// Sets the mood of every world but the seat to `target`, through its
    /// base, as the seeds of the server do.
    pub fn sink(&mut self, moment: GameMs, target: i64) {
        for place in self.loose.iter().chain(&self.sectored) {
            let current = politics::mood(&self.world, &self.settings, moment, *place);
            let base_mood = self.settings.value(Param::PoliticsBaseMood, moment);
            let entry = self.world.politics.make_mut().worlds.entry(*place).or_default();
            let base = entry.base.unwrap_or(base_mood);
            entry.base = Some(base + target - current);
        }
    }

    /// One command of the ruler: a seat of the council falls silent. It
    /// changes nothing else, but like every order of politics it lets the
    /// worlds under the line raise their demands.
    ///
    /// # Errors
    ///
    /// The refusal of the rules, as text.
    pub fn command(&mut self, moment: GameMs, turn: usize) -> Result<(), String> {
        let office = Office::ALL[turn % Office::ALL.len()];
        self.order(moment, Order::Silence { office })
    }

    fn order(&mut self, moment: GameMs, order: Order) -> Result<(), String> {
        let player = self.player;
        self.world
            .apply(&self.settings, moment, &Command::Politics { player, order })
            .map(|_| ())
            .map_err(|refusal| refusal.to_string())
    }

    /// Plays `days` game days of `steps` steps: the ruler acts once a step.
    ///
    /// # Errors
    ///
    /// The refusal of the rules, as text.
    pub fn play_days(&mut self, from: GameMs, days: i64, steps: i64) -> Result<GameMs, String> {
        let step_ms = DAY_MS / steps.max(1);
        let mut moment = from;
        for turn in 0..usize::try_from(days.saturating_mul(steps.max(1))).unwrap_or(0) {
            moment = GameMs(moment.0 + step_ms);
            self.command(moment, turn)?;
        }
        Ok(moment)
    }

    /// The worlds of the realm that ask the ruler for a stance (a demand or
    /// an uprising): `(in sectors with a free hand, all)`.
    #[must_use]
    pub fn asking(&self) -> (usize, usize) {
        let asks = |place: &&Place| politics::polity(&self.world, **place).situation.is_some();
        let in_free = self.sectored.iter().filter(asks).count();
        let owned = politics::orders::worlds_of(&self.world, self.player);
        (in_free, owned.iter().filter(asks).count())
    }
}

/// The real time of one game day of a realm of `worlds` worlds with free
/// hands and every world but the seat under the line of demands, in `steps`
/// steps with one command each; `None` when the realm cannot be built.
#[must_use]
pub fn day_time(worlds: usize, loose: usize, steps: i64) -> Option<Duration> {
    let mut realm = found(worlds, loose)?;
    let start = GameMs::default();
    let line = realm.settings.value(Param::PoliticsDemandMood, start);
    realm.sink(start, line - 1);
    realm.free_hands(start).ok()?;
    let clock = Instant::now();
    realm.play_days(start, 1, steps).ok()?;
    Some(clock.elapsed())
}

/// The median real time of `repeats` game days (see [`day_time`]).
#[must_use]
pub fn median_day_time(worlds: usize, loose: usize, steps: i64, repeats: usize) -> Option<Duration> {
    let mut times = (0..repeats.max(1))
        .map(|_| day_time(worlds, loose, steps))
        .collect::<Option<Vec<_>>>()?;
    times.sort_unstable();
    times.get(times.len() / (1 + 1)).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_realm_of_three_hundred_worlds_is_cut_into_sectors() {
        let realm = found(300, 3).unwrap();
        assert_eq!(politics::orders::worlds_of(&realm.world, realm.player).len(), 300);
        assert_eq!(realm.loose.len(), 3);
        assert_eq!(realm.sectored.len(), 296);
        assert_eq!(realm.sectors, 6);
        let stored = politics::realm(&realm.world, realm.player);
        assert_eq!(stored.sectors.len(), 6);
        assert!(stored.sectors.iter().all(|sector| sector.governor.is_some()));
        assert_eq!(stored.sector_of(realm.seat), None);
    }

    #[test]
    fn the_ruler_acts_once_a_step() {
        let mut realm = found(12, 2).unwrap();
        let end = realm.play_days(GameMs::default(), 1, 4).unwrap();
        assert_eq!(end, GameMs(DAY_MS));
        assert_eq!(realm.asking(), (0, 0));
    }
}
