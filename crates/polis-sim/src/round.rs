//! One round played by bots from start to end.

use std::collections::BTreeMap;

use polis_config::{GameMs, Param, Settings};
use polis_core::director::{self, Pace};
use polis_core::ledger::Actor;
use polis_core::research::{Tech, teach};
use polis_core::rng::Rng;
use polis_core::universe::PER_MILLE;
use polis_core::{Building, Command, Event, PlayerId, Refusal, System, World};

use crate::bots::Strategy;

/// How a round is played.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize)]
pub struct RunSpec {
    /// The rounds of a run.
    pub rounds: u32,
    /// The players of a round.
    pub players: u32,
    /// The steps of a game day; each bot acts once per step.
    pub steps_per_day: u32,
    /// The seed of the first round; round `n` uses `seed + n`.
    pub seed: u64,
}

/// What a round left behind.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RoundLog {
    /// Every event, in order.
    pub events: Vec<Event>,
    /// The strategy of each seat.
    pub strategies: BTreeMap<PlayerId, Strategy>,
    /// The score of each seat at the end of each day; empty while no score exists.
    pub daily_scores: Vec<BTreeMap<PlayerId, i64>>,
    /// The commands each system accepted.
    pub accepted: BTreeMap<System, u64>,
    /// The game time of the last step.
    pub last_moment: GameMs,
    /// The commands each system refused as not built.
    pub not_built: BTreeMap<System, u64>,
    /// The commands of built systems the rules refused.
    pub refused: BTreeMap<System, u64>,
    /// The steps in which the bot of a built system saw nothing to do.
    pub idle: u64,
    /// The probes caught by an Abwehr, and those that came back from a
    /// guarded world (okf/features/intel.md).
    pub intel_caught: u64,
    /// See `intel_caught`.
    pub intel_through_guard: u64,
    /// The mines the bots built.
    pub mines_built: u64,
    /// The share (‰) of all Richtquarz each holder had at the end of each
    /// day; a day without any Richtquarz is empty.
    pub daily_quartz: Vec<BTreeMap<String, i64>>,
    /// The uprisings of the round: Ordal's miners and the worlds that broke
    /// out against their realm (okf/features/politics.md).
    pub uprisings: u32,
    /// Every event of the director, in order (okf/features/v3-systemic-interplay.md,
    /// section 4). Empty until the director exists.
    pub director: Vec<DirectorMark>,
    /// The facts written to the ledger on each day. Empty until the ledger
    /// exists.
    pub daily_facts: Vec<u64>,
    /// The most facts one subject held at any moment of the round.
    pub subject_peak: u64,
    /// The cap of facts per subject in the round (`ledger.facts_per_subject`).
    pub subject_cap: u64,
    /// Every fact written by a rule about a subject whose facts that rule
    /// reads itself (the rules that need a cooldown, section 6 there).
    pub rule_writes: Vec<RuleWrite>,
    /// What each seat did, for the report of a play-test (`crate::playtest`).
    pub seats: BTreeMap<PlayerId, SeatLog>,
    /// How often the rules refused a command, by system and reason.
    pub refusals: BTreeMap<(System, String), u64>,
    /// What each seat of a loop bot put into round trips of trade and what
    /// came back (G14, `sim:trade-loop-sink`); empty while no loop bot plays.
    pub loop_ledgers: BTreeMap<PlayerId, LoopLedger>,
}

/// The finished round trips of one loop bot in a round, at the base worth of
/// the goods in Adamant (`polis_core::trade::Terms::worth`); production,
/// every other income and a round trip still running at the end are left
/// out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LoopLedger {
    /// Adamant given to the Börse for round trips.
    pub staked: i64,
    /// What came back: the proceeds of the routes and what came home unsold.
    pub returned: i64,
    /// Homecomings of a route between two steps of the bot: their proceeds
    /// went by unbooked, so the ledger cannot show a loss.
    pub unseen: u32,
}

/// One event of the director as the simulation judges it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectorMark {
    /// When it struck.
    pub moment: GameMs,
    /// The realm it struck.
    pub realm: PlayerId,
    /// Whether it was a major event (at most one per realm and game day).
    pub major: bool,
    /// The end of the rest after a bad event, during which no major event
    /// may strike the realm; none after a good one.
    pub rest_until: Option<GameMs>,
    /// How hard it struck.
    pub threat: i64,
    /// The (smoothed) weakness of the realm the director read, ‰.
    pub weakness: i64,
    /// The strength of the realm's group (guild, friends) the director read.
    pub group: i64,
    /// The named rule that chose it, its cause in the ledger.
    pub rule: String,
}

/// A fact that a rule wrote about a subject whose facts it reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleWrite {
    /// The named rule.
    pub rule: String,
    /// The subject of the fact.
    pub subject: String,
    /// When it was written.
    pub moment: GameMs,
    /// The cooldown of the rule at that moment (from params.toml).
    pub cooldown_ms: i64,
}

/// The paces of the director, a round setting (okf/features/v3-gaps.md, A2):
/// ruhig, stetig, hart.
pub const PACES: &[&str] = &["calm", "steady", "harsh"];

/// Plays one round as `play` does, with the director at `pace` (one of
/// [`PACES`]; an unknown name plays the default pace).
#[must_use]
pub fn play_paced(spec: &RunSpec, seed: u64, pace: &str) -> RoundLog {
    let mut settings = Settings::defaults();
    if let Some(pace) = Pace::ALL.iter().find(|candidate| candidate.code() == pace) {
        // A round setting before the round starts: refused only for a value out of range.
        let _ = settings.change(Param::DirectorPace, pace.value(), GameMs::default(), false);
    }
    play_with(spec, seed, Strategy::ALL, &settings)
}

/// What one seat did in a round.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SeatLog {
    /// Commands the rules took.
    pub accepted: u64,
    /// Commands the rules refused.
    pub refused: u64,
    /// Commands of systems that are not built.
    pub not_built: u64,
    /// Steps in which its bot saw nothing to do.
    pub idle: u64,
}

/// The share (‰) of all Richtquarz that each realm and the Schürferbund
/// hold. The guilds count into the whole but are not judged: they are game
/// houses that burn Richtquarz in their gates (okf/features/gates-ordal.md).
#[must_use]
pub fn quartz_shares(world: &World) -> BTreeMap<String, i64> {
    let mut held: BTreeMap<String, i64> = world
        .ordal
        .stock
        .iter()
        .map(|(player, amount)| (format!("Reich {}", player.0), *amount))
        .collect();
    held.insert("Schürferbund".to_owned(), world.ordal.bund);
    let guilds: i64 = world.gates.guilds.values().map(|guild| guild.quartz.max(0)).sum();
    let total: i64 = held.values().map(|amount| (*amount).max(0)).sum::<i64>() + guilds;
    if total <= 0 {
        return BTreeMap::new();
    }
    held.into_iter()
        .filter(|(_, amount)| *amount > 0)
        .map(|(holder, amount)| (holder, amount.saturating_mul(PER_MILLE) / total))
        .collect()
}

/// A game day in ms of game time.
pub(crate) const DAY_MS: i64 = 86_400_000;

/// Plays one round with `spec.players` bots and the seed `seed`; the seats
/// take the strategies in turn.
#[must_use]
pub fn play(spec: &RunSpec, seed: u64) -> RoundLog {
    play_seated(spec, seed, Strategy::ALL)
}

/// Plays one round whose seats take the strategies of `seats` in turn; no
/// seat is taken without `seats`.
#[must_use]
pub fn play_seated(spec: &RunSpec, seed: u64, seats: &[Strategy]) -> RoundLog {
    play_with(spec, seed, seats, &Settings::defaults())
}

/// Plays one round like [`play_seated`] with the numbers of `settings`
/// (`polis-sim sterne` plays the same seeds with the stars off and on).
#[must_use]
pub fn play_with(spec: &RunSpec, seed: u64, seats: &[Strategy], settings: &Settings) -> RoundLog {
    let mut world = World::default();
    world.ledger.seed = seed;
    let mut random = Rng::new(seed);
    let mut record = RoundLog::default();
    let start = GameMs::default();
    for (index, strategy) in (0..spec.players).zip(seats.iter().copied().cycle()) {
        let name = format!("Bot {}", index + 1);
        if let Ok(events) = world.apply(settings, start, &Command::Join { name }) {
            for event in &events {
                if let polis_core::EventKind::Joined { player, .. } = event.kind {
                    record.strategies.insert(player, strategy);
                    // The bots start past the first hours: the simulation
                    // measures the systems, not the opening.
                    for tech in [Tech::Communication1, Tech::Communication3] {
                        teach(&mut world, player, tech);
                    }
                }
            }
            record.events.extend(events);
        }
    }
    let days = settings.value(Param::RoundLengthDays, start);
    let step_ms = DAY_MS / i64::from(spec.steps_per_day.max(1));
    let mut broken_out = std::collections::BTreeSet::new();
    let mut seen_reports = 0;
    let mut written = 0;
    let mut loopers: BTreeMap<PlayerId, crate::looper::LoopBot> = record
        .strategies
        .iter()
        .filter(|(_, strategy)| **strategy == Strategy::Looper)
        .map(|(player, _)| (*player, crate::looper::LoopBot::default()))
        .collect();
    for day_index in 0..days {
        for step in 0..i64::from(spec.steps_per_day) {
            let moment = GameMs(day_index * DAY_MS + step * step_ms);
            record.last_moment = moment;
            for (player, strategy) in record.strategies.clone() {
                let mine = Command::Build {
                    player,
                    building: Building::Mine,
                };
                if let Ok(events) = world.apply(settings, moment, &mine) {
                    record.mines_built += 1;
                    record.events.extend(events);
                }
                let command = if let Some(bot) = loopers.get(&player) {
                    let Some(command) = looper_command(bot, &world, settings, moment, player, &mut record) else {
                        continue;
                    };
                    command
                } else {
                    strategy.decide(&world, settings, moment, player, &mut random)
                };
                let Some(system) = command.system() else { continue };
                let seat = record.seats.entry(player).or_default();
                if matches!(&command, Command::Act(act) if act.system.built()) {
                    record.idle += 1;
                    seat.idle += 1;
                    continue;
                }
                let looked = loopers
                    .contains_key(&player)
                    .then(|| crate::looper::LoopBot::look(&world, settings, moment, &command));
                let applied = world.apply(settings, moment, &command);
                if let (Some(bot), Some(looked)) = (loopers.get_mut(&player), looked) {
                    bot.note(&looked, applied.is_ok());
                }
                match applied {
                    Ok(events) => {
                        *record.accepted.entry(system).or_default() += 1;
                        seat.accepted += 1;
                        record.events.extend(events);
                    }
                    Err(Refusal::NotBuilt(system)) => {
                        *record.not_built.entry(system).or_default() += 1;
                        seat.not_built += 1;
                    }
                    Err(refusal) => {
                        *record.refused.entry(system).or_default() += 1;
                        seat.refused += 1;
                        *record.refusals.entry((system, refusal.to_string())).or_default() += 1;
                    }
                }
                crate::politics::note_uprisings(&world, &mut broken_out);
            }
        }
        count_intel(&world, &mut record, &mut seen_reports);
        note_day(&world, &mut record, &mut written);
        record.daily_quartz.push(quartz_shares(&world));
    }
    note_director(&world, settings, &mut record);
    record.loop_ledgers = loopers.iter().map(|(player, bot)| (*player, bot.closed())).collect();
    record.uprisings = world
        .ordal
        .uprisings
        .saturating_add(u32::try_from(broken_out.len()).unwrap_or(u32::MAX));
    record
}

/// Notes the end of a game day: the peak of facts of one realm, the facts
/// written that day and the scores of the realms.
fn note_day(world: &World, record: &mut RoundLog, written: &mut u64) {
    record.subject_peak = record.subject_peak.max(
        world
            .ledger
            .facts
            .values()
            .map(|facts| u64::try_from(facts.len()).unwrap_or(u64::MAX))
            .max()
            .unwrap_or_default(),
    );
    record.daily_facts.push(world.ledger.next.saturating_sub(*written));
    *written = world.ledger.next;
    let scores: Option<BTreeMap<_, _>> = record
        .strategies
        .keys()
        .map(|player| world.score(*player).map(|score| (*player, score)))
        .collect();
    if let Some(scores) = scores {
        record.daily_scores.push(scores);
    }
}

/// The command of a loop bot this step; a step without one counts as idle.
fn looper_command(
    looper: &crate::looper::LoopBot,
    world: &World,
    settings: &Settings,
    moment: GameMs,
    player: PlayerId,
    record: &mut RoundLog,
) -> Option<Command> {
    let command = looper.command(world, settings, moment, player);
    if command.is_none() {
        record.idle += 1;
        record.seats.entry(player).or_default().idle += 1;
    }
    command
}

/// Counts the reports filed since `seen`: caught probes, and probes that
/// came back from a world whose realm keeps an Abwehr.
fn count_intel(world: &World, record: &mut RoundLog, seen: &mut u64) {
    use polis_core::intel::{Finding, Guard};
    for report in world.intel.reports.iter().filter(|report| report.id > *seen) {
        match &report.finding {
            Finding::Caught { .. } => record.intel_caught += 1,
            Finding::Spied { holder, .. }
                if holder.is_some_and(|holder| world.intel.guard_of(holder) != Guard::Off) =>
            {
                record.intel_through_guard += 1;
            }
            Finding::ChartStolen { holder, .. } if world.intel.guard_of(*holder) != Guard::Off => {
                record.intel_through_guard += 1;
            }
            _ => {}
        }
    }
    *seen = world.intel.last_id.max(*seen);
}

/// Copies what the ledger and the director did into the log: every event of
/// the director with what it read, the most facts one realm held, the cap,
/// and the writes of the rule of the director (its rest is its cooldown).
fn note_director(world: &World, settings: &Settings, record: &mut RoundLog) {
    let moment = record.last_moment;
    record.subject_cap = u64::try_from(settings.value(Param::LedgerFactsPerSubject, moment)).unwrap_or_default();
    for (seat, facts) in &world.ledger.facts {
        for fact in facts.iter().filter(|fact| fact.actor == Actor::Director) {
            let rest = director::rest_ms(settings, fact.time);
            let inputs = fact
                .inputs
                .unwrap_or(polis_core::ledger::Inputs { weakness: 0, group: 0 });
            record.director.push(DirectorMark {
                moment: fact.time,
                realm: *seat,
                major: fact.major,
                rest_until: Some(GameMs(fact.time.0.saturating_add(rest))),
                threat: fact.weight.saturating_neg(),
                weakness: inputs.weakness,
                group: inputs.group,
                rule: director::RULE.to_owned(),
            });
            record.rule_writes.push(RuleWrite {
                rule: director::RULE.to_owned(),
                subject: seat.0.to_string(),
                moment: fact.time,
                cooldown_ms: rest,
            });
        }
    }
    record.director.sort_by_key(|mark| (mark.moment, mark.realm));
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEC: RunSpec = RunSpec {
        rounds: 1,
        players: 10,
        steps_per_day: 2,
        seed: 1,
    };

    #[test]
    fn every_bot_takes_a_seat_with_a_strategy() {
        let log = play(&SPEC, 1);
        assert_eq!(log.strategies.len(), 10);
        assert_eq!(log.strategies[&PlayerId(1)], Strategy::Builder);
        assert_eq!(log.strategies[&PlayerId(6)], Strategy::Builder);
        assert_eq!(log.strategies[&PlayerId(5)], Strategy::Miner);
    }

    #[test]
    fn every_command_is_counted() {
        let log = play(&SPEC, 1);
        let total: u64 = log
            .accepted
            .values()
            .chain(log.not_built.values())
            .chain(log.refused.values())
            .sum::<u64>()
            + log.idle;
        assert_eq!(total, 10 * 2 * 30);
        assert!(log.daily_scores.is_empty(), "no score exists yet");
        assert_eq!(log.last_moment, GameMs(29 * 86_400_000 + 43_200_000));
        let built: Vec<System> = log.accepted.keys().copied().collect();
        assert_eq!(
            built,
            [
                System::Trade,
                System::Pirates,
                System::Influence,
                System::Relations,
                System::MoodPolitics,
                System::Supply,
                System::Fleets,
                System::Missions,
                System::Guilds,
                System::Court,
                System::Succession,
                System::Ordal,
                System::Gates,
                System::Research,
                System::Intel,
                System::GroundWar
            ]
        );
        let guild_events = log
            .events
            .iter()
            .filter(|event| matches!(event.kind, polis_core::EventKind::Guild(_)))
            .count();
        assert_eq!(u64::try_from(guild_events).unwrap(), log.accepted[&System::Guilds]);
        assert_eq!(log.daily_quartz.len(), 30);
        assert!(log.daily_quartz.iter().any(|shares| !shares.is_empty()));
    }

    #[test]
    fn quartz_shares_add_up_per_holder() {
        let mut world = World::default();
        assert_eq!(quartz_shares(&world), BTreeMap::new());
        world.ordal.stock.insert(PlayerId(3), 3_000);
        world.ordal.stock.insert(PlayerId(4), 0);
        world.ordal.bund = 1_000;
        let shares = quartz_shares(&world);
        assert_eq!(shares["Reich 3"], 750);
        assert_eq!(shares["Schürferbund"], 250);
        assert_eq!(shares.len(), 2);
        world.gates.guilds.insert(
            polis_core::gates::guild::MAIN,
            polis_core::gates::guild::Guild {
                quartz: 4_000,
                ..Default::default()
            },
        );
        let shares = quartz_shares(&world);
        assert_eq!(shares["Reich 3"], 375);
        assert_eq!(shares["Schürferbund"], 125);
        assert_eq!(shares.len(), 2);
        world.ordal.stock.clear();
        world.ordal.bund = 0;
        assert_eq!(quartz_shares(&world), BTreeMap::new());
    }

    #[test]
    fn the_bots_build_mines_from_their_ore() {
        let log = play(&SPEC, 1);
        // every slot of every bot fills up within the round
        assert_eq!(log.mines_built, 10 * 10);
        let built = log
            .events
            .iter()
            .filter(|event| matches!(event.kind, polis_core::EventKind::Built { .. }))
            .count();
        assert_eq!(built, 100);
    }

    #[test]
    fn the_seats_add_up_to_the_round() {
        let log = play(&SPEC, 1);
        assert_eq!(log.seats.len(), 10);
        let sum = |pick: fn(&SeatLog) -> u64| log.seats.values().map(pick).sum::<u64>();
        assert_eq!(sum(|seat| seat.accepted), log.accepted.values().sum::<u64>());
        assert_eq!(sum(|seat| seat.refused), log.refused.values().sum::<u64>());
        assert_eq!(sum(|seat| seat.not_built), log.not_built.values().sum::<u64>());
        assert_eq!(sum(|seat| seat.idle), log.idle);
        assert_eq!(log.refusals.values().sum::<u64>(), log.refused.values().sum::<u64>());
        for ((system, reason), count) in &log.refusals {
            assert!(*count <= log.refused[system], "{reason}");
            assert_ne!(reason, "");
        }
    }

    #[test]
    fn chosen_seats_take_their_strategies_in_turn() {
        let log = play_seated(&SPEC, 1, &[Strategy::Warlord, Strategy::Miner]);
        assert_eq!(log.strategies[&PlayerId(1)], Strategy::Warlord);
        assert_eq!(log.strategies[&PlayerId(2)], Strategy::Miner);
        assert_eq!(log.strategies[&PlayerId(10)], Strategy::Miner);
        assert_eq!(log.strategies.values().filter(|s| **s == Strategy::Warlord).count(), 5);
        assert!(play_seated(&SPEC, 1, &[]).strategies.is_empty());
    }

    #[test]
    fn the_same_seed_plays_the_same_round() {
        assert_eq!(play(&SPEC, 9), play(&SPEC, 9));
    }

    #[test]
    fn refusals_of_a_built_system_are_counted() {
        let log = play(&SPEC, 1);
        assert!(log.refused.values().sum::<u64>() > 0);
    }

    #[test]
    fn caught_and_guarded_reports_are_counted_once() {
        use polis_core::intel::{Finding, Guard, Report, Target};
        use polis_core::{Place, SystemRef};
        let (watched, open) = (PlayerId(2), PlayerId(3));
        let place = Place {
            galaxy: 1,
            system: 1,
            position: 1,
        };
        let mut world = World::default();
        world.intel.guards.insert(watched, Guard::Watch);
        let spied = |holder| Finding::Spied {
            world: place,
            holder,
            stock: BTreeMap::new(),
            facilities: BTreeMap::new(),
            workshops: 0,
            genuine: true,
        };
        let stolen = |holder| Finding::ChartStolen {
            world: place,
            holder,
            systems: 0,
        };
        let findings = vec![
            Finding::Caught {
                world: place,
                intruder: PlayerId(1),
                deceived: false,
            },
            spied(Some(watched)),
            spied(Some(watched)),
            spied(Some(open)),
            spied(None),
            stolen(watched),
            stolen(watched),
            stolen(watched),
            stolen(open),
            Finding::Lost {
                target: Target::System(SystemRef { galaxy: 1, system: 1 }),
            },
            Finding::Caught {
                world: place,
                intruder: PlayerId(1),
                deceived: true,
            },
        ];
        for (index, finding) in findings.into_iter().enumerate() {
            let id = u64::try_from(index).unwrap() + 1;
            world.intel.reports.push(Report {
                id,
                owner: PlayerId(1),
                taken: GameMs(0),
                finding,
            });
            world.intel.last_id = id;
        }
        let mut record = RoundLog::default();
        let mut seen = 1;
        count_intel(&world, &mut record, &mut seen);
        assert_eq!(
            (record.intel_caught, record.intel_through_guard),
            (1, 5),
            "the first was seen"
        );
        assert_eq!(seen, 11);
        count_intel(&world, &mut record, &mut seen);
        assert_eq!(
            (record.intel_caught, record.intel_through_guard),
            (1, 5),
            "nothing twice"
        );
        let mut fresh = RoundLog::default();
        count_intel(&world, &mut fresh, &mut 0);
        assert_eq!(fresh.intel_caught, 2);
    }

    #[test]
    fn a_loop_bot_without_a_command_is_idle() {
        let played = play_seated(&SPEC, 1, &[Strategy::Looper]);
        let idle = |seat: &SeatLog| seat.idle;
        assert!(played.idle > 0);
        assert_eq!(played.seats.values().map(idle).sum::<u64>(), played.idle);
        assert!(played.seats.values().any(|seat| seat.idle > 0), "{:?}", played.seats);
    }
}
