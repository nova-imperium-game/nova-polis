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
        self.order(moment, Order::Silence { office: silenced(turn) })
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

/// The seat of the council the ruler silences on his `turn`: the seats in
/// turn.
fn silenced(turn: usize) -> Office {
    Office::ALL[turn % Office::ALL.len()]
}

/// A realm of `worlds` worlds with free hands and every world but the seat
/// just under the line of demands; `None` when it cannot be built.
fn under_the_line(worlds: usize, loose: usize) -> Option<Realm> {
    let mut realm = found(worlds, loose)?;
    let start = GameMs::default();
    let line = realm.settings.value(Param::PoliticsDemandMood, start);
    realm.sink(start, line - 1);
    realm.free_hands(start).ok()?;
    Some(realm)
}

/// The real time of one game day of a realm of `worlds` worlds with free
/// hands and every world but the seat under the line of demands, in `steps`
/// steps with one command each; `None` when the realm cannot be built.
#[must_use]
pub fn day_time(worlds: usize, loose: usize, steps: i64) -> Option<Duration> {
    let mut realm = under_the_line(worlds, loose)?;
    let clock = Instant::now();
    realm.play_days(GameMs::default(), 1, steps).ok()?;
    Some(clock.elapsed())
}

/// The median real time of `repeats` game days (see [`day_time`]).
#[must_use]
pub fn median_day_time(worlds: usize, loose: usize, steps: i64, repeats: usize) -> Option<Duration> {
    let times = (0..repeats.max(1))
        .map(|_| day_time(worlds, loose, steps))
        .collect::<Option<Vec<_>>>()?;
    median(times)
}

/// The median of `times`: the upper middle of an even count.
fn median(mut times: Vec<Duration>) -> Option<Duration> {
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
    fn a_realm_larger_than_the_universe_is_not_founded() {
        let planets = found(2, 0).unwrap().world.universe.planets.len();
        assert!(found(planets, 0).is_some());
        assert!(found(planets + 1, 0).is_none());
        assert!(found(0, 0).is_none());
    }

    fn moods(realm: &Realm) -> Vec<i64> {
        realm
            .loose
            .iter()
            .chain(&realm.sectored)
            .map(|place| politics::mood(&realm.world, &realm.settings, GameMs::default(), *place))
            .collect()
    }

    #[test]
    fn the_worlds_sink_to_the_target() {
        let mut realm = found(12, 2).unwrap();
        let start = GameMs::default();
        let seat = politics::mood(&realm.world, &realm.settings, start, realm.seat);
        realm.sink(start, 20);
        assert_eq!(moods(&realm), vec![20; 11]);
        realm.sink(start, 70);
        assert_eq!(moods(&realm), vec![70; 11]);
        assert_eq!(politics::mood(&realm.world, &realm.settings, start, realm.seat), seat);
    }

    #[test]
    fn the_timed_realm_sits_just_under_the_line_of_demands() {
        let realm = under_the_line(12, 2).unwrap();
        let line = realm.settings.value(Param::PoliticsDemandMood, GameMs::default());
        // the governors with a free hand lift the moods of their sectors
        let loose: Vec<i64> = moods(&realm).into_iter().take(realm.loose.len()).collect();
        assert_eq!(loose, vec![line - 1; 2]);
        assert!(under_the_line(0, 0).is_none());
    }

    #[test]
    fn the_seats_fall_silent_in_turn() {
        for (turn, office) in Office::ALL.iter().chain(Office::ALL.iter()).enumerate() {
            assert_eq!(silenced(turn), *office);
        }
    }

    #[test]
    fn a_game_day_takes_time() {
        assert!(day_time(12, 2, 4).unwrap() > Duration::ZERO);
        assert!(median_day_time(12, 2, 4, 2).unwrap() > Duration::ZERO);
        assert_eq!(day_time(0, 0, 4), None);
        assert_eq!(median_day_time(0, 0, 4, 2), None);
    }

    #[test]
    fn the_median_is_the_upper_middle() {
        let ms = |values: &[u64]| values.iter().map(|value| Duration::from_millis(*value)).collect();
        assert_eq!(median(ms(&[4, 1, 3, 2])), Some(Duration::from_millis(3)));
        assert_eq!(median(ms(&[5, 1, 9])), Some(Duration::from_millis(5)));
        assert_eq!(median(Vec::new()), None);
    }

    #[test]
    fn the_ruler_acts_once_a_step() {
        let mut realm = found(12, 2).unwrap();
        let end = realm.play_days(GameMs::default(), 1, 4).unwrap();
        assert_eq!(end, GameMs(DAY_MS));
        assert_eq!(realm.asking(), (0, 0));
    }
}
