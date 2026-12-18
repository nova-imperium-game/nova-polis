//! The ledger of a battle („Schlachtbuch“, Gap/A4, issues #433 and #388):
//! every round, per side and per design of every fleet, the ships at the
//! start of the round, the damage they fired, the damage their shields
//! caught, the structure damage they took and the ships they lost; with the
//! orders in force and the fleets that retreated after the round.
//!
//! The report of a finished battle is made from its ledger: its losses are
//! the sum of the rounds. The ledger travels with the report; a report keeps
//! the last `fleets.ledger_rounds_kept` rounds in detail and folds the older
//! ones into one summary line.
//!
use std::collections::BTreeMap;

use super::battle::{self, Group, Hit};
use super::orders::Sheet;
use super::{Battle, Model, Report};
use crate::world::PlayerId;

/// The side of a battle a line belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Side {
    /// The attacking fleets.
    Attacker,
    /// The defending fleets and the ring.
    Defender,
}

/// What one design of one fleet did in one round.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Line {
    /// The side.
    pub side: Side,
    /// The fleet; 0 for the ring of the world.
    pub fleet: u32,
    /// The design; `None` for the lances of the ring.
    pub model: Option<Model>,
    /// The ships (or lances) at the start of the round.
    pub ships: i64,
    /// The damage they fired.
    pub dealt: i64,
    /// The damage their shields caught.
    pub absorbed: i64,
    /// The structure damage they took (wear included).
    pub taken: i64,
    /// The ships (or lances) they lost.
    pub lost: i64,
}

/// One round of the ledger.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Round {
    /// The number of the round, from 1.
    pub number: i64,
    /// One line per side, fleet and design on the field at its start.
    pub lines: Vec<Line>,
    /// The orders in force in this round, by player.
    #[serde(default)]
    pub orders: BTreeMap<PlayerId, Sheet>,
    /// The fleets that retreated after this round.
    #[serde(default)]
    pub retreats: Vec<u32>,
}

/// Older rounds folded into one line.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Summary {
    /// The first round folded.
    pub first: i64,
    /// The last round folded.
    pub last: i64,
    /// One line per side, fleet and design: the ships at the start of the
    /// first round it fought in, the rest summed.
    pub lines: Vec<Line>,
    /// The fleets that retreated in the folded rounds.
    #[serde(default)]
    pub retreats: Vec<u32>,
}

/// The ledger of a battle.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Ledger {
    /// The rounds before those kept in detail, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub earlier: Option<Summary>,
    /// The rounds kept in detail, the oldest first.
    #[serde(default)]
    pub rounds: Vec<Round>,
}

impl Line {
    /// Adds the figures of `other` (same side, fleet and design) to this one.
    fn merge(&mut self, other: &Line) {
        self.dealt = self.dealt.saturating_add(other.dealt);
        self.absorbed = self.absorbed.saturating_add(other.absorbed);
        self.taken = self.taken.saturating_add(other.taken);
        self.lost = self.lost.saturating_add(other.lost);
    }

    fn same(&self, other: &Line) -> bool {
        (self.side, self.fleet, self.model) == (other.side, other.fleet, other.model)
    }
}

impl Summary {
    fn take(&mut self, round: &Round) {
        self.last = round.number;
        for line in &round.lines {
            match self.lines.iter_mut().find(|held| held.same(line)) {
                Some(held) => held.merge(line),
                None => self.lines.push(line.clone()),
            }
        }
        self.retreats.extend(&round.retreats);
    }
}

impl Ledger {
    /// Books a finished round and folds the ledger down to `kept` rounds in
    /// detail. The first round of a battle starts a fresh ledger.
    pub fn book(&mut self, round: Round, kept: usize) {
        if round.number == 1 {
            *self = Ledger::default();
        }
        self.rounds.push(round);
        self.fold(kept);
    }

    /// Keeps the last `kept` rounds in detail and folds the older ones into
    /// [`Ledger::earlier`] (merged with what was folded before).
    pub fn fold(&mut self, kept: usize) {
        let surplus = self.rounds.len().saturating_sub(kept);
        if surplus == 0 {
            return;
        }
        let older: Vec<Round> = self.rounds.drain(..surplus).collect();
        let summary = self.earlier.get_or_insert_with(|| Summary {
            first: older[0].number,
            ..Summary::default()
        });
        for round in &older {
            summary.take(round);
        }
    }
}

impl Battle {
    /// The ledger of the rounds fought so far.
    #[must_use]
    pub fn ledger(&self) -> &Ledger {
        &self.ledger
    }
}

impl Report {
    /// The ledger the report was made from.
    #[must_use]
    pub fn ledger(&self) -> &Ledger {
        &self.ledger
    }
}

/// The lines of one side: a line per group on the field, from its figures at
/// the start of the round and what the fire of the round did to it. The
/// side's fire `landed` (its firepower with the bonus of its priority) is
/// shared out by firepower, so the lines add up to what the other side took.
pub(super) fn lines(side: Side, before: &[(u32, Group)], hits: &BTreeMap<String, Hit>, landed: i64) -> Vec<Line> {
    let mut lines: Vec<Line> = before
        .iter()
        .filter(|(_, group)| group.count > 0)
        .map(|(fleet, group)| {
            let blow = hits.get(&group.key).copied().unwrap_or_default();
            Line {
                side,
                fleet: *fleet,
                model: group.key.split_once(':').and_then(|(_, model)| Model::parse(model)),
                ships: group.count,
                dealt: battle::firepower(std::slice::from_ref(group)),
                absorbed: blow.absorbed,
                taken: blow.taken,
                lost: blow.lost,
            }
        })
        .collect();
    share(&mut lines, landed);
    lines
}

/// Scales the `dealt` of `lines` so they add up to `landed`, in proportion
/// to what each fired; the rounding goes to the line that fired most.
fn share(lines: &mut [Line], landed: i64) {
    let fired = lines.iter().map(|line| i128::from(line.dealt)).sum::<i128>();
    if fired <= 0 || fired == i128::from(landed) {
        return;
    }
    for line in lines.iter_mut() {
        let part = i128::from(line.dealt) * i128::from(landed) / fired;
        line.dealt = i64::try_from(part).unwrap_or(i64::MAX);
    }
    let shared = lines.iter().map(|line| line.dealt).fold(0, i64::saturating_add);
    if let Some(most) = lines.iter_mut().max_by_key(|line| line.dealt) {
        most.dealt = most.dealt.saturating_add(landed.saturating_sub(shared));
    }
}

#[cfg(test)]
mod tests {
    use polis_config::{GameMs, Param, Settings};

    use super::*;
    use crate::fleets::battle::Focus;
    use crate::fleets::design::{Design, Hull, Part, Rules};
    use crate::fleets::{Commander, Doctrine, Fleet, FleetCommand, Losses, Mission, Outcome, Ring, Stance, Task};
    use crate::universe::{Good, Place, StarSystem};
    use crate::world::{Command, World};

    const LEA: PlayerId = PlayerId(1);
    const TOM: PlayerId = PlayerId(2);
    const HOUR: i64 = 3_600_000;

    /// Two realms in a line, 3000 apart, with full stocks and no production.
    fn line() -> (World, Settings, Place, Place) {
        let settings = Settings::defaults();
        let mut world = World::default();
        for name in ["Lea", "Tom"] {
            world
                .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        let lea = world.players[&LEA].capital.unwrap();
        let tom = world.players[&TOM].capital.unwrap();
        for seat in [LEA, TOM] {
            world
                .research
                .realms
                .entry(seat)
                .or_default()
                .done
                .insert(crate::research::Tech::Communication1);
        }
        for (place, east) in [(lea, 0), (tom, 3000)] {
            let planet = world.universe.planets.get_mut(&place).unwrap();
            planet.facilities.clear();
            planet.workshops.clear();
            planet.wants.clear();
            planet.stock = BTreeMap::from([
                (Good::Adamant, 1_000_000),
                (Good::Psikristall, 1_000_000),
                (Good::Promethium, 100_000),
            ]);
            world
                .universe
                .systems
                .insert(place.system_ref(), StarSystem { east, south: 0 });
        }
        (world, settings, lea, tom)
    }

    fn station(world: &mut World, owner: PlayerId, place: Place, ships: BTreeMap<Model, i64>) -> u32 {
        world.navy.add_fleet(Fleet {
            owner,
            name: format!("Flotte {}", world.navy.last_id + 1),
            home: place,
            place,
            ships,
            stance: Stance::Hold,
            focus: Focus::Small,
            commander: None,
            task: Task::Idle,
        })
    }

    fn standard(hull: Hull, many: i64) -> BTreeMap<Model, i64> {
        BTreeMap::from([(Model::Standard(hull), many)])
    }

    fn bold(world: &mut World, fleet: u32) {
        world.navy.fleets.get_mut(&fleet).unwrap().commander = Some(Commander {
            name: "Hadrun Pell".to_owned(),
            doctrine: Doctrine::Bold,
            character: "eigensinnig".to_owned(),
            level: 1,
            renown: 0,
            facts: Vec::new(),
        });
    }

    fn ring_at(world: &mut World, place: Place, level: i64) {
        world.navy.rings.insert(
            place,
            Ring {
                level,
                lost: 0,
                raising: None,
            },
        );
    }

    /// Sends `fleet` of Lea against `target`; returns the arrival.
    fn attack(world: &mut World, settings: &Settings, fleet: u32, target: Place) -> GameMs {
        let moment = world.settled;
        world
            .apply(
                settings,
                moment,
                &Command::Fleet(FleetCommand::Launch {
                    player: LEA,
                    fleet,
                    target,
                    mission: Mission::Assault,
                }),
            )
            .unwrap();
        let Task::Flight(flight) = &world.navy.fleets[&fleet].task else {
            panic!("launched")
        };
        flight.arrive
    }

    /// Fights the battle to its end and returns Lea's newest report.
    fn fought(world: &mut World, settings: &Settings, fleet: u32, target: Place) -> Report {
        let arrive = attack(world, settings, fleet, target);
        world.advance(settings, GameMs(arrive.0 + 1000 * HOUR));
        assert!(world.navy.battles.is_empty(), "the battle is over");
        world.navy.reports[&LEA].last().unwrap().clone()
    }

    /// Every line of a ledger, the summary first.
    fn every_line(ledger: &Ledger) -> Vec<&Line> {
        ledger
            .earlier
            .iter()
            .flat_map(|summary| &summary.lines)
            .chain(ledger.rounds.iter().flat_map(|round| &round.lines))
            .collect()
    }

    /// The losses the ledger counts: ships of each side, lances apart.
    fn counted(ledger: &Ledger) -> (Losses, i64) {
        let mut losses = Losses::default();
        let mut lances = 0;
        for line in every_line(ledger) {
            match (line.side, line.model) {
                (Side::Attacker, _) => losses.attacker += line.lost,
                (Side::Defender, Some(_)) => losses.defender += line.lost,
                (Side::Defender, None) => lances += line.lost,
            }
        }
        (losses, lances)
    }

    /// The report's losses are the sum of its ledger.
    fn assert_invariant(report: &Report) {
        let (losses, lances) = counted(report.ledger());
        assert_eq!(losses, report.lost, "losses of the report = sum of the ledger");
        assert_eq!(lances, report.lances_lost, "lances of the report = sum of the ledger");
        let folded = report.ledger().earlier.as_ref().map_or(0, |summary| summary.last);
        let detailed = i64::try_from(report.ledger().rounds.len()).unwrap();
        assert_eq!(folded + detailed, report.rounds, "every round is in the ledger");
    }

    fn line_of(round: &Round, side: Side, fleet: u32, model: Option<Model>) -> &Line {
        round
            .lines
            .iter()
            .find(|line| line.side == side && line.fleet == fleet && line.model == model)
            .unwrap_or_else(|| panic!("no line {side:?} {fleet} {model:?} in round {}", round.number))
    }

    #[test]
    fn every_round_has_a_line_per_side_fleet_and_design() {
        let (mut world, mut settings, lea, tom) = line();
        settings.change(Param::FleetsBattleRounds, 3, GameMs(0), true).unwrap();
        ring_at(&mut world, tom, 1);
        let guard = station(&mut world, TOM, tom, standard(Hull::Cathedral, 1));
        let mixed = BTreeMap::from([
            (Model::Standard(Hull::Cathedral), 2),
            (Model::Standard(Hull::Frigate), 3),
        ]);
        let fleet = station(&mut world, LEA, lea, mixed);
        bold(&mut world, fleet);
        let report = fought(&mut world, &settings, fleet, tom);
        let ledger = report.ledger();
        assert_eq!(ledger.earlier, None, "three rounds are kept in detail");
        let numbers: Vec<i64> = ledger.rounds.iter().map(|round| round.number).collect();
        assert_eq!(numbers, (1..=report.rounds).collect::<Vec<_>>());
        let first = &ledger.rounds[0];
        let cathedrals = line_of(first, Side::Attacker, fleet, Some(Model::Standard(Hull::Cathedral)));
        let frigates = line_of(first, Side::Attacker, fleet, Some(Model::Standard(Hull::Frigate)));
        assert_eq!((cathedrals.ships, frigates.ships), (2, 3), "ships at the start");
        assert!(
            cathedrals.dealt > frigates.dealt,
            "two cathedrals outgun three frigates"
        );
        let defended = line_of(first, Side::Defender, guard, Some(Model::Standard(Hull::Cathedral)));
        assert_eq!(defended.ships, 1);
        assert!(defended.dealt > 0);
        let ring = line_of(first, Side::Defender, 0, None);
        assert_eq!(ring.ships, 4, "one level of the ring: four lances");
        for pair in ledger.rounds.windows(2) {
            for before in &pair[0].lines {
                let left = before.ships - before.lost;
                let after = pair[1]
                    .lines
                    .iter()
                    .find(|line| line.side == before.side && line.fleet == before.fleet && line.model == before.model);
                match after {
                    Some(after) => assert_eq!(after.ships, left, "a round starts with what the last left"),
                    None => assert!(
                        left == 0 || pair[0].retreats.contains(&before.fleet),
                        "a line ends when its ships are gone or retreated: {before:?}"
                    ),
                }
            }
        }
        assert_invariant(&report);
    }

    #[test]
    fn shields_catch_and_the_structure_takes_the_rest() {
        let (mut world, mut settings, lea, tom) = line();
        settings.change(Param::FleetsBattleRounds, 2, GameMs(0), true).unwrap();
        let guard = station(&mut world, TOM, tom, standard(Hull::Cathedral, 2));
        let fleet = station(&mut world, LEA, lea, standard(Hull::Interceptor, 30));
        bold(&mut world, fleet);
        let report = fought(&mut world, &settings, fleet, tom);
        assert_eq!(report.ledger().rounds.len(), 2, "two rounds booked");
        let first = &report.ledger().rounds[0];
        let shielded = line_of(first, Side::Defender, guard, Some(Model::Standard(Hull::Cathedral)));
        let bare = line_of(first, Side::Attacker, fleet, Some(Model::Standard(Hull::Interceptor)));
        assert!(shielded.absorbed > 0, "the cathedrals carry shields: {shielded:?}");
        assert_eq!(bare.absorbed, 0, "interceptors carry no shield: {bare:?}");
        assert!(bare.lost > 0 && bare.taken > 0, "{bare:?}");
        let fired: i64 = first
            .lines
            .iter()
            .filter(|line| line.side == Side::Attacker)
            .map(|line| line.dealt)
            .sum();
        let received: i64 = first
            .lines
            .iter()
            .filter(|line| line.side == Side::Defender)
            .map(|line| line.absorbed + line.taken)
            .sum();
        assert!(
            received <= fired,
            "no side takes more than the other fired: {received} > {fired}"
        );
        assert_invariant(&report);
    }

    #[test]
    fn the_bonus_of_the_priority_is_booked_as_damage_dealt() {
        // Lea's priority „Jäger zuerst“ meets Tom's interceptors: her fire
        // lands with the bonus, and the ledger books what landed.
        let (mut world, mut settings, lea, tom) = line();
        settings.change(Param::FleetsBattleRounds, 2, GameMs(0), true).unwrap();
        station(&mut world, TOM, tom, standard(Hull::Interceptor, 40));
        let fleet = station(&mut world, LEA, lea, standard(Hull::Frigate, 10));
        bold(&mut world, fleet);
        let rules = Rules {
            settings: &settings,
            moment: GameMs(0),
        };
        let base = 10 * world.navy.stats(Model::Standard(Hull::Frigate), rules).attack;
        let bonus = settings.value(Param::FleetsFocusBonus, GameMs(0));
        let report = fought(&mut world, &settings, fleet, tom);
        let first = &report.ledger().rounds[0];
        let fired = |side: Side| -> i64 {
            first
                .lines
                .iter()
                .filter(|line| line.side == side)
                .map(|line| line.dealt)
                .sum()
        };
        let received = |side: Side| -> i64 {
            first
                .lines
                .iter()
                .filter(|line| line.side == side)
                .map(|line| line.absorbed + line.taken)
                .sum()
        };
        assert!(bonus > 0, "the priority carries a bonus");
        assert_eq!(
            fired(Side::Attacker),
            base * (crate::universe::PER_MILLE + bonus) / crate::universe::PER_MILLE,
            "the bonus is part of the damage dealt"
        );
        for (shooter, target) in [(Side::Attacker, Side::Defender), (Side::Defender, Side::Attacker)] {
            assert!(
                received(target) <= fired(shooter),
                "no side takes more than the other fired: {} > {}",
                received(target),
                fired(shooter)
            );
        }
        assert_invariant(&report);
    }

    #[test]
    fn the_orders_in_force_and_the_retreats_are_booked() {
        let (mut world, settings, lea, tom) = line();
        ring_at(&mut world, tom, 1);
        let fleet = station(&mut world, LEA, lea, standard(Hull::Interceptor, 10));
        let arrive = attack(&mut world, &settings, fleet, tom);
        world.advance(&settings, arrive);
        let battle = *world.navy.battles.keys().next().unwrap();
        assert_eq!(
            world.navy.battles[&battle].ledger().rounds.len(),
            1,
            "a running battle keeps its ledger"
        );
        let sheet = Sheet {
            focus: Focus::Towers,
            ..Sheet::default()
        };
        world
            .apply(
                &settings,
                arrive,
                &Command::Fleet(FleetCommand::OrderBattle {
                    player: LEA,
                    battle,
                    sheet,
                }),
            )
            .unwrap();
        world.advance(&settings, GameMs(arrive.0 + 1000 * HOUR));
        let report = world.navy.reports[&LEA].last().unwrap();
        assert_eq!((report.rounds, report.outcome), (2, Outcome::DefenderHeld));
        let rounds = &report.ledger().rounds;
        assert_eq!(rounds.len(), 2);
        assert_eq!(rounds[0].orders.len(), 0, "no orders in the first round");
        assert_eq!(rounds[1].orders.get(&LEA).map(|held| held.focus), Some(Focus::Towers));
        assert_eq!(rounds[0].retreats.len(), 0);
        assert_eq!(
            rounds[1].retreats,
            vec![fleet],
            "the balanced doctrine retreats at half"
        );
        assert_invariant(report);
    }

    #[test]
    fn the_report_losses_are_the_sum_of_the_ledger() {
        // plundered in one round, wiped by a strong ring, worn down until
        // undecided: every report adds up.
        let (mut world, settings, lea, tom) = line();
        let fleet = station(&mut world, LEA, lea, standard(Hull::Frigate, 10));
        let plundered = fought(&mut world, &settings, fleet, tom);
        assert_eq!(plundered.outcome, Outcome::AttackerWon);
        assert_eq!(plundered.ledger().rounds.len(), 1);
        assert_invariant(&plundered);

        let (mut world, settings, lea, tom) = line();
        ring_at(&mut world, tom, 10);
        station(&mut world, TOM, tom, standard(Hull::Interceptor, 5));
        let fleet = station(&mut world, LEA, lea, standard(Hull::Interceptor, 20));
        bold(&mut world, fleet);
        let wiped = fought(&mut world, &settings, fleet, tom);
        assert_eq!((wiped.outcome, wiped.lost.attacker), (Outcome::DefenderHeld, 20));
        assert_invariant(&wiped);

        let (mut world, settings, lea, tom) = line();
        ring_at(&mut world, tom, 1);
        station(&mut world, TOM, tom, standard(Hull::Frigate, 6));
        let fleet = station(&mut world, LEA, lea, standard(Hull::Cathedral, 3));
        bold(&mut world, fleet);
        let long = fought(&mut world, &settings, fleet, tom);
        assert!(long.rounds > 1, "{long:?}");
        assert_invariant(&long);
    }

    #[test]
    fn a_fleet_that_joins_later_is_booked_from_its_first_round() {
        let (mut world, mut settings, lea, tom) = line();
        settings.change(Param::FleetsBattleRounds, 6, GameMs(0), true).unwrap();
        station(&mut world, TOM, tom, standard(Hull::Cathedral, 2));
        let first = station(&mut world, LEA, lea, standard(Hull::Cathedral, 2));
        bold(&mut world, first);
        let arrive = attack(&mut world, &settings, first, tom);
        let round_ms = settings.value(Param::FleetsBattleRoundMs, GameMs(0));
        world.advance(&settings, GameMs(arrive.0 + round_ms));
        assert_eq!(world.navy.battles.len(), 1, "the battle runs");
        let second = station(&mut world, LEA, lea, standard(Hull::Frigate, 4));
        bold(&mut world, second);
        let report = fought(&mut world, &settings, second, tom);
        let rounds = &report.ledger().rounds;
        let joined = rounds
            .iter()
            .position(|round| round.lines.iter().any(|line| line.fleet == second))
            .expect("the second fleet is booked");
        assert!(joined > 0, "it joins the running battle, not before it arrived");
        assert!(
            rounds[0].lines.iter().any(|line| line.fleet == first),
            "the first fleet from the first round"
        );
        assert_invariant(&report);
    }

    #[test]
    fn older_rounds_fold_into_one_line() {
        let (mut world, mut settings, lea, tom) = line();
        settings.change(Param::FleetsBattleRounds, 5, GameMs(0), true).unwrap();
        settings
            .change(Param::FleetsLedgerRoundsKept, 2, GameMs(0), true)
            .unwrap();
        station(&mut world, TOM, tom, standard(Hull::Cathedral, 1));
        let fleet = station(&mut world, LEA, lea, standard(Hull::Cathedral, 1));
        bold(&mut world, fleet);
        let report = fought(&mut world, &settings, fleet, tom);
        assert_eq!((report.outcome, report.rounds), (Outcome::Undecided, 5));
        let ledger = report.ledger();
        let numbers: Vec<i64> = ledger.rounds.iter().map(|round| round.number).collect();
        assert_eq!(numbers, vec![4, 5], "the last two rounds in detail");
        let earlier = ledger.earlier.as_ref().expect("rounds 1 to 3 folded");
        assert_eq!((earlier.first, earlier.last), (1, 3));
        let ours = earlier
            .lines
            .iter()
            .find(|line| line.side == Side::Attacker && line.fleet == fleet)
            .expect("one summary line of the attacker");
        assert_eq!(ours.ships, 1, "the ships at the start of the first folded round");
        assert!(ours.dealt > 0);
        assert_invariant(&report);
    }

    fn booked(number: i64, lost: i64) -> Round {
        let line = |side, fleet, model| Line {
            side,
            fleet,
            model,
            ships: 10 - number,
            dealt: 100,
            absorbed: 20,
            taken: 30,
            lost,
        };
        Round {
            number,
            lines: vec![
                line(Side::Attacker, 7, Some(Model::Standard(Hull::Frigate))),
                line(Side::Defender, 0, None),
            ],
            orders: BTreeMap::new(),
            retreats: if number == 2 { vec![7] } else { Vec::new() },
        }
    }

    #[test]
    fn fold_sums_the_older_rounds_and_keeps_the_newest() {
        let mut ledger = Ledger {
            earlier: None,
            rounds: (1..=5).map(|number| booked(number, 1)).collect(),
        };
        ledger.fold(2);
        let numbers: Vec<i64> = ledger.rounds.iter().map(|round| round.number).collect();
        assert_eq!(numbers, vec![4, 5]);
        let earlier = ledger.earlier.clone().expect("folded");
        assert_eq!((earlier.first, earlier.last), (1, 3));
        assert_eq!(earlier.retreats, vec![7]);
        let attacker = earlier.lines.iter().find(|line| line.side == Side::Attacker).unwrap();
        assert_eq!(
            (
                attacker.ships,
                attacker.dealt,
                attacker.absorbed,
                attacker.taken,
                attacker.lost
            ),
            (9, 300, 60, 90, 3)
        );
        ledger.rounds.push(booked(6, 2));
        ledger.fold(2);
        let earlier = ledger.earlier.clone().unwrap();
        assert_eq!((earlier.first, earlier.last), (1, 4), "merged with the earlier fold");
        let ring = earlier.lines.iter().find(|line| line.model.is_none()).unwrap();
        assert_eq!((ring.ships, ring.lost, ring.dealt), (9, 4, 400));
        let mut short = Ledger {
            earlier: None,
            rounds: vec![booked(1, 0)],
        };
        short.fold(2);
        assert_eq!((short.earlier, short.rounds.len()), (None, 1), "nothing to fold");
    }

    #[test]
    fn the_ledger_survives_a_save() {
        let mut ledger = Ledger {
            earlier: None,
            rounds: (1..=3).map(|number| booked(number, 1)).collect(),
        };
        ledger.rounds[0].orders.insert(LEA, Sheet::default());
        ledger.fold(1);
        let text = serde_json::to_string(&ledger).unwrap();
        assert_eq!(serde_json::from_str::<Ledger>(&text).unwrap(), ledger);
        assert!(ledger.earlier.is_some(), "{text}");
    }

    /// Lea's frigates of `parts` against the same defence; the report.
    fn duel(parts: &BTreeMap<Part, i64>) -> (Report, Model) {
        let (mut world, mut settings, lea, tom) = line();
        settings.change(Param::FleetsBattleRounds, 4, GameMs(0), true).unwrap();
        // 20 lances and four frigates fire about as much as twelve frigates'
        // shields hold: one shield generator more decides the losses.
        ring_at(&mut world, tom, 5);
        station(&mut world, TOM, tom, standard(Hull::Frigate, 4));
        let design = world.navy.add_design(Design {
            owner: LEA,
            name: "Probe".to_owned(),
            hull: Hull::Frigate,
            parts: parts.clone(),
            ordered: Some(GameMs(0)),
            ready: Some(GameMs(0)),
        });
        let model = Model::Custom(design);
        let fleet = station(&mut world, LEA, lea, BTreeMap::from([(model, 12)]));
        bold(&mut world, fleet);
        (fought(&mut world, &settings, fleet, tom), model)
    }

    #[test]
    fn two_designs_one_part_apart_fight_differently() {
        let settings = Settings::defaults();
        let rules = Rules {
            settings: &settings,
            moment: GameMs(0),
        };
        let plain = Hull::Frigate.standard(rules);
        let mut shielded = plain.clone();
        *shielded.entry(Part::Shield).or_default() += 1;
        let (unshielded, first) = duel(&plain);
        let (guarded, second) = duel(&shielded);
        let ours = |report: &Report, model: Model| -> Vec<Line> {
            report
                .ledger()
                .rounds
                .iter()
                .flat_map(|round| round.lines.iter())
                .filter(|line| line.side == Side::Attacker && line.model == Some(model))
                .map(|line| Line {
                    model: None,
                    ..line.clone()
                })
                .collect()
        };
        let (plain_lines, shielded_lines) = (ours(&unshielded, first), ours(&guarded, second));
        assert!(!plain_lines.is_empty(), "the ledger counts per design");
        assert_ne!(plain_lines, shielded_lines, "one shield generator changes the book");
        assert!(
            shielded_lines[0].absorbed > plain_lines[0].absorbed,
            "the extra shield catches more in the first round"
        );
        assert_ne!(
            (unshielded.outcome, unshielded.lost, unshielded.rounds),
            (guarded.outcome, guarded.lost, guarded.rounds),
            "and the outcome"
        );
        assert_invariant(&unshielded);
        assert_invariant(&guarded);
    }

    #[test]
    fn the_first_round_starts_a_fresh_ledger() {
        let mut ledger = Ledger {
            earlier: None,
            rounds: (1..=3).map(|number| booked(number, 1)).collect(),
        };
        ledger.book(booked(4, 1), 3);
        assert_eq!(ledger.earlier.as_ref().map(|summary| summary.last), Some(1));
        ledger.book(booked(1, 0), 3);
        assert_eq!((ledger.earlier, ledger.rounds.len()), (None, 1));
    }

    fn shot(dealt: i64) -> Line {
        Line {
            side: Side::Attacker,
            fleet: 1,
            model: None,
            ships: 1,
            dealt,
            absorbed: 0,
            taken: 0,
            lost: 0,
        }
    }

    #[test]
    fn the_landed_fire_is_shared_by_firepower() {
        let mut lines = [shot(10), shot(20), shot(30)];
        share(&mut lines, 120);
        assert_eq!(lines.map(|line| line.dealt), [20, 40, 60]);
    }

    #[test]
    fn a_side_that_fired_nothing_shares_nothing() {
        let mut lines = [shot(0), shot(0)];
        share(&mut lines, 50);
        assert_eq!(lines.map(|line| line.dealt), [0, 0]);
    }

    #[test]
    fn a_group_without_ships_has_no_line() {
        let gone = battle::Group {
            key: "fleet:gone".to_owned(),
            class: battle::Class::Small,
            count: 0,
            attack: 10,
            shield: 0,
            structure: 10,
        };
        let here = battle::Group {
            key: "fleet:here".to_owned(),
            count: 2,
            ..gone.clone()
        };
        let found = lines(Side::Defender, &[(1, gone), (2, here)], &BTreeMap::new(), 20);
        assert_eq!(
            found
                .iter()
                .map(|line| (line.fleet, line.ships, line.dealt))
                .collect::<Vec<_>>(),
            [(2, 2, 20)]
        );
    }
}
