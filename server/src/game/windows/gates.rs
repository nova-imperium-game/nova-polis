//! The windows of the jump gates and of Ordal (okf/features/gates-ordal.md):
//! „Sprungtore“ (`tore`), „Ordal und Richtquarz“ (`ord`) and a gate picked
//! from the window (`auswahl` with `tor:<id>:<from>`). The texts are German
//! and name what the player needs for the decision; the frontend draws them.

use std::fmt::Write;

use laravel::time::{RoundMode, SignedDuration, Span as TimeSpan, SpanRelativeTo, SpanRound, Unit};
use polis_core::chart::{ChartObject, Kind};
use polis_core::gates::chronicle::What;
use polis_core::gates::guild::MAIN;
use polis_core::gates::marks::{GATE_MARK, ORDAL_MARK, STREAM_MARK};
use polis_core::gates::orders::{self, Happening, Order};
use polis_core::gates::{Gate, GateId, Span, Stage, drift, milli, share_of, travel};
use polis_core::ordal::{self, Answer, Buyer, Holder, Means, Pace};
use polis_core::universe::{Good, PER_MILLE, SystemRef};
use polis_core::{Command, GameMs, Param, PlayerId, World};
use serde_json::{Value, json};

use super::universe::{Button, Line, Section, grouped};
use super::{Action, Viewer};
use crate::game::Round;
use crate::game::map::SELECTION;
use crate::game::notices::{Notice, Sheet};

/// The window „Sprungtore“.
pub const GATES: &str = "tore";
/// The window „Ordal und Richtquarz“.
pub const ORDAL: &str = "ord";
/// The window keys of this system.
pub const KEYS: &[&str] = &[GATES, ORDAL, SELECTION];
/// The kind of a gate in the selection: `tor:<id>:<from>`.
pub const PICK: &str = "tor";

/// Per cent of a whole.
const PERCENT: i64 = 100;

fn button(label: impl Into<String>, name: &str, argument: impl Into<String>, enabled: bool) -> Button {
    Button {
        label: label.into(),
        name: name.to_owned(),
        argument: argument.into(),
        enabled,
        amount: None,
    }
}

fn line(text: impl Into<String>) -> Line {
    Line {
        text: text.into(),
        ..Line::default()
    }
}

fn noted(text: impl Into<String>, note: impl Into<String>) -> Line {
    Line {
        text: text.into(),
        note: Some(note.into()),
        ..Line::default()
    }
}

fn section(heading: &str, lines: Vec<Line>) -> Section {
    Section {
        heading: heading.to_owned(),
        lines,
    }
}

fn percent(permille: i64) -> String {
    format!("{} %", permille * PERCENT / PER_MILLE)
}

/// A signed whole number with a real minus sign: „+3“, „−4“, „0“.
#[must_use]
pub fn signed(number: i64) -> String {
    match number.signum() {
        1 => format!("+{number}"),
        -1 => format!("−{}", number.unsigned_abs()),
        _ => "0".to_owned(),
    }
}

/// A span of game time in hours and minutes: „2 Std 5 Min“, „40 Min“.
#[must_use]
pub fn span_label(millis: i64) -> String {
    let hour = i64::try_from(SignedDuration::from_hours(1).as_millis()).unwrap_or(i64::MAX);
    let minute = i64::try_from(SignedDuration::from_mins(1).as_millis()).unwrap_or(i64::MAX);
    let (hours, minutes) = (millis / hour, millis % hour / minute);
    match (hours, minutes) {
        (0, minutes) => format!("{minutes} Min"),
        (hours, 0) => format!("{hours} Std"),
        (hours, minutes) => format!("{hours} Std {minutes} Min"),
    }
}

/// Days of game time: „2 T“.
fn days_label(millis: i64) -> String {
    let rounding = SpanRound::new()
        .largest(Unit::Day)
        .smallest(Unit::Day)
        .mode(RoundMode::Trunc)
        .relative(SpanRelativeTo::days_are_24_hours());
    let days = TimeSpan::try_from(SignedDuration::from_millis(millis.max(0)))
        .and_then(|span| span.round(rounding))
        .map_or(0, |span| span.get_days());
    format!("{days} T")
}

/// What the player sees of the gates and Ordal now.
struct Look<'view> {
    world: std::sync::Arc<World>,
    round: &'view Round,
    seat: PlayerId,
    moment: GameMs,
}

impl Look<'_> {
    fn value(&self, param: Param) -> i64 {
        self.round.settings.value(param, self.moment)
    }

    fn points(milli_points: i64) -> i64 {
        milli_points / PER_MILLE
    }

    fn units(milli_units: i64) -> i64 {
        milli_units / PER_MILLE
    }

    fn home(&self) -> Option<SystemRef> {
        self.world
            .players
            .get(&self.seat)?
            .capital
            .map(polis_core::Place::system_ref)
    }

    fn guild_name(&self, gate: &Gate) -> String {
        self.world
            .gates
            .guilds
            .get(&gate.keeper)
            .map_or_else(String::new, |kept| kept.name.clone())
    }

    fn state(&self, gate: &Gate, condition: i64) -> String {
        match gate.stage {
            Stage::Wreck => "Wrack".to_owned(),
            Stage::Waiting { .. } => "wartet auf Richtquarz".to_owned(),
            Stage::Building { ready } => {
                format!("im Bau, {}", crate::game::notices::left_label(ready.0 - self.moment.0))
            }
            Stage::Open => {
                let points = Self::points(condition);
                let word = if condition < milli(self.value(Param::GatesRiskyBelow)) {
                    "riskant"
                } else if condition < milli(self.value(Param::GatesSlowBelow)) {
                    "verschlissen"
                } else {
                    "gewartet"
                };
                format!("{word} ({points} von {})", self.value(Param::GatesFull))
            }
        }
    }

    fn passage(&self, gate: &Gate, from: SystemRef) -> Option<travel::Passage> {
        let hacked = gate.hackers.contains(&self.seat);
        travel::passage(
            &self.world.universe,
            &self.round.settings,
            self.moment,
            gate,
            from,
            self.value(Param::GatesConvoyTons),
            hacked,
        )
    }

    /// The gates near the realm: those touching a known system, nearest to
    /// the capital first.
    fn near_gates(&self) -> Vec<(GateId, SystemRef)> {
        let Some(home) = self.home() else { return Vec::new() };
        let known = self.world.universe.knowledge.get(&self.seat);
        let mut found: Vec<(i64, GateId, SystemRef)> = self
            .world
            .gates
            .gates
            .iter()
            .filter(|(_, gate)| gate.span == Span::Inner || gate.touches(home))
            .filter_map(|(id, gate)| {
                let from = gate
                    .sides
                    .iter()
                    .map(|side| side.from)
                    .find(|system| *system == home || known.is_some_and(|systems| systems.contains(system)))?;
                let distance = drift::distance(&self.world.universe, &self.round.settings, self.moment, home, from)
                    .unwrap_or(i64::MAX);
                Some((distance, *id, from))
            })
            .collect();
        found.sort_unstable();
        found.truncate(usize::try_from(self.value(Param::GatesWindowRows)).unwrap_or(0));
        found.into_iter().map(|(_, id, from)| (id, from)).collect()
    }

    fn overview(&self) -> Section {
        let gates = &self.world.gates;
        let standing = gates.gates.values().filter(|gate| gate.stage != Stage::Wreck).count();
        let systems = self.world.universe.systems.len();
        let main = gates.main_guild();
        let spot = ordal::spot_price(&self.world, &self.round.settings, self.moment);
        section(
            "SPRUNGTORE",
            vec![
                noted(
                    format!("{standing} Tore auf {systems} Systeme"),
                    "Tore sind selten. Die Raumfahrergilde baut und wartet sie: in einer Galaxie mit Dunkler Materie, zwischen den Galaxien mit Richtquarz.",
                ),
                Line {
                    text: "Zwischen den Galaxien braucht ein Tor Richtquarz von Ordal.".to_owned(),
                    note: Some(format!(
                        "Nur Raumfahrer verwenden ihn; die Gilde hält {} Adamant je Einheit für gerecht.",
                        grouped(spot)
                    )),
                    warn: false,
                    buttons: vec![button("Ordal ansehen", "open", ORDAL, true)],
                },
                noted(
                    format!(
                        "Die Raumfahrergilde hat {} Dunkle Materie und {} Richtquarz.",
                        main.map_or(0, |kept| Self::units(kept.matter)),
                        main.map_or(0, |kept| Self::units(kept.quartz))
                    ),
                    format!(
                        "Dein Ansehen bei ihr: {} (ab {} baut sie für dich).",
                        gates.standing(&self.round.settings, self.moment, MAIN, self.seat),
                        self.value(Param::GatesStandingNeeded)
                    ),
                ),
            ],
        )
    }

    fn near_section(&self) -> Section {
        let mut lines = Vec::new();
        for (id, from) in self.near_gates() {
            let Some(gate) = self.world.gates.gates.get(&id) else {
                continue;
            };
            let Some(target) = gate.other_end(from) else { continue };
            let condition = gate.side(from).map_or(0, |side| side.condition);
            let mut note = format!(
                "Maut {} · Hüter: {}",
                percent(self.value(Param::GatesToll)),
                self.guild_name(gate)
            );
            if let (true, Some(passage)) = (gate.is_open(), self.passage(gate, from)) {
                note = format!(
                    "{note} · mit Tor {} statt {} Flugzeit",
                    span_label(passage.with_gate()),
                    span_label(passage.cruise)
                );
            }
            if gate.overdue.is_some() {
                note.push_str(" · Wartung überfällig");
            }
            if gate.locked {
                note.push_str(" · gesperrt");
            }
            lines.push(Line {
                text: format!("{from} → {target} · {}", self.state(gate, condition)),
                note: Some(note),
                warn: gate.stage == Stage::Wreck || condition < milli(self.value(Param::GatesSlowBelow)),
                buttons: vec![button(
                    format!("Tor nach {target}"),
                    "sel",
                    format!("{PICK}:{}:{from}", id.0),
                    true,
                )],
            });
        }
        if lines.is_empty() {
            lines.push(line("In deiner Nähe steht kein Tor; Flotten fliegen im Marschflug."));
        }
        section("TORE IN DEINER NÄHE", lines)
    }

    fn commission_section(&self) -> Section {
        let gates = &self.world.gates;
        let mut lines = vec![noted(
            format!(
                "Ein Tor in einer Galaxie kostet {} Adamant; die Raumfahrergilde setzt {} Dunkle Materie als Anker und baut es in {}.",
                grouped(self.value(Param::GatesInnerPrice)),
                self.value(Param::GatesAnchorMatter),
                days_label(self.value(Param::GatesBuildMs))
            ),
            format!(
                "Eine Brücke in eine andere Galaxie kostet {} Adamant und {} Richtquarz, den die Gilde beschafft und einpreist.",
                grouped(self.value(Param::GatesBridgePrice)),
                self.value(Param::GatesBridgeQuartz)
            ),
        )];
        if let Some((from, target)) = self.suggestion() {
            let (price, _, _) = orders::quote(&self.world, &self.round.settings, self.moment, from, target);
            let standing = gates.standing(&self.round.settings, self.moment, MAIN, self.seat);
            let enabled = standing >= self.value(Param::GatesStandingNeeded);
            lines.push(Line {
                text: format!("Vorschlag: {from} → {target}, das nächste System ohne Tor"),
                note: Some(format!("{} Adamant", grouped(price))),
                warn: false,
                buttons: vec![button(
                    format!("Tor nach {target} in Auftrag geben"),
                    "auftrag",
                    format!("{from}>{target}"),
                    enabled,
                )],
            });
        }
        section("NEUES TOR IN AUFTRAG GEBEN", lines)
    }

    /// The nearest known system of the home galaxy without a gate to home.
    fn suggestion(&self) -> Option<(SystemRef, SystemRef)> {
        let home = self.home()?;
        let known = self.world.universe.knowledge.get(&self.seat)?;
        known
            .iter()
            .filter(|system| **system != home && system.galaxy == home.galaxy)
            .filter(|system| self.world.gates.between(home, **system).is_none())
            .min_by_key(|system| {
                drift::distance(&self.world.universe, &self.round.settings, self.moment, home, **system)
                    .unwrap_or(i64::MAX)
            })
            .map(|system| (home, *system))
    }

    fn weekly_wear(&self, gate: &Gate, freight: i64) -> i64 {
        let idle = self.value(Param::GatesIdleWear);
        let worn = idle + freight / self.value(Param::GatesFreightPerPoint).max(1);
        if matches!(gate.span, Span::Exit { .. }) {
            share_of(worn, self.value(Param::GatesExitWear))
        } else {
            worn
        }
    }

    /// Freight, wear and what a worn side does to the jumps.
    fn side_note(&self, gate: &Gate, condition: i64, week: i64) -> String {
        let mut note = format!(
            "Fracht {} t je Woche, {} je Woche",
            grouped(week),
            signed(-self.weekly_wear(gate, week))
        );
        if condition < milli(self.value(Param::GatesSlowBelow)) {
            note.push_str(" · Sprünge werden langsamer");
        }
        if condition < milli(self.value(Param::GatesRiskyBelow)) {
            let _ = write!(
                note,
                " · Sprünge können Schiffe kosten ({})",
                percent(self.value(Param::GatesLossChance))
            );
        }
        note
    }

    fn bridge_lines(&self, id: GateId, gate: &Gate) -> Vec<Line> {
        let ends: Vec<SystemRef> = gate.sides.iter().map(|side| side.from).collect();
        let name = ends.iter().map(ToString::to_string).collect::<Vec<_>>().join("–");
        let kind = if matches!(gate.span, Span::Exit { .. }) {
            "Abfahrt"
        } else {
            "Brücke"
        };
        let mut lines = vec![noted(
            format!("{kind} {name} · {}", self.guild_name(gate)),
            match gate.stage {
                Stage::Open if gate.locked => "gesperrt".to_owned(),
                Stage::Open => "in Betrieb".to_owned(),
                _ => self.state(gate, gate.weakest()),
            },
        )];
        if gate.stage == Stage::Wreck {
            lines.push(Line {
                text: "Die Brücke ist zusammengebrochen und trägt keinen Weg mehr.".to_owned(),
                note: Some(format!(
                    "Neu bauen kostet {} Richtquarz.",
                    self.value(Param::GatesBridgeQuartz)
                )),
                warn: true,
                buttons: vec![button("Neu bauen lassen", "neubau", id.0.to_string(), true)],
            });
            return lines;
        }
        let help = orders::help_price(&self.round.settings, self.moment, gate, Good::Adamant);
        let help_crystal = orders::help_price(&self.round.settings, self.moment, gate, Good::Psikristall);
        let full = self.value(Param::GatesFull);
        for side in &gate.sides {
            let Some(toward) = gate.other_end(side.from) else {
                continue;
            };
            let week = side.week_freight();
            let left = self.value(Param::GatesHelpPoints) - side.helped;
            let can_help = gate.is_open() && left > 0 && side.condition < milli(full);
            let mut buttons = Vec::new();
            if let Some(price) = help {
                buttons.push(button(
                    format!("Bei {} helfen ({} Adamant)", side.from, grouped(price.adamant)),
                    "helfen",
                    format!("{}>{}>adamant", id.0, side.from),
                    can_help,
                ));
            }
            if let Some(price) = help_crystal {
                buttons.push(button(
                    format!("Mit Psikristall ({})", grouped(price.psikristall)),
                    "helfen",
                    format!("{}>{}>psikristall", id.0, side.from),
                    can_help,
                ));
            }
            let note = self.side_note(gate, side.condition, week);
            lines.push(Line {
                text: format!(
                    "Seite {} (Richtung {toward}): {}",
                    side.from,
                    self.state(gate, side.condition)
                ),
                note: Some(note),
                warn: side.condition < milli(self.value(Param::GatesSlowBelow)),
                buttons,
            });
        }
        let wear: i64 = gate
            .sides
            .iter()
            .map(|side| self.weekly_wear(gate, side.week_freight()))
            .sum();
        let per_quartz = self.value(Param::GatesQuartzPoints).max(1);
        lines.push(line(format!(
            "{kind} {name}: Wartung braucht {} Richtquarz je Woche",
            (wear + per_quartz - 1) / per_quartz
        )));
        lines.extend(self.lock_line(id, gate));
        if gate.hackers.contains(&self.seat) {
            lines.push(Line {
                text: format!("Gehackt: Sprünge dauern {} so lang.", {
                    let times = self.value(Param::GatesHackSlowdown) / PER_MILLE;
                    usize::try_from(times)
                        .ok()
                        .and_then(|count| count.checked_sub(1))
                        .and_then(|index| {
                            ["einfach", "doppelt", "dreifach"]
                                .get(index)
                                .map(|word| (*word).to_owned())
                        })
                        .unwrap_or_else(|| format!("{times}-mal"))
                }),
                warn: true,
                ..Line::default()
            });
        }
        if gate.span == Span::Bridge {
            lines.extend(self.exit_lines(id, &ends));
        }
        lines
    }

    fn lock_line(&self, id: GateId, gate: &Gate) -> Option<Line> {
        let member = self
            .world
            .gates
            .guilds
            .get(&gate.keeper)
            .is_some_and(|kept| kept.members.contains(&self.seat));
        if member {
            let (label, name) = if gate.locked {
                ("Öffnen", "oeffnen")
            } else {
                ("Sperren", "sperren")
            };
            return Some(Line {
                text: "Deine Gilde kann die Brücke sperren.".to_owned(),
                buttons: vec![button(label, name, id.0.to_string(), gate.is_open())],
                ..Line::default()
            });
        }
        if gate.locked && !gate.hackers.contains(&self.seat) {
            return Some(Line {
                text: format!(
                    "Gesperrt. Hacken kostet Ansehen −{} bei der Gilde und steht in der Chronik; steht eine Flotte der Gilde dort, kommt es zum Kampf.",
                    self.value(Param::GatesHackStanding)
                ),
                warn: true,
                buttons: vec![button("Sperre hacken", "hacken", id.0.to_string(), true)],
                ..Line::default()
            });
        }
        None
    }

    fn exit_lines(&self, id: GateId, ends: &[SystemRef]) -> Vec<Line> {
        let (Some(start), Some(end)) = (ends.first().copied(), ends.last().copied()) else {
            return Vec::new();
        };
        let limit = orders::exit_limit(&self.world, &self.round.settings, self.moment);
        let mut lines = vec![noted(
            format!(
                "Abfahrt in eine dritte Galaxie: höchstens {} Karteneinheiten vom nächsten Punkt der Brücke.",
                grouped(limit)
            ),
            format!(
                "Ein Fünftel des mittleren Abstands der Galaxien ({}); halbe Kosten, {}-facher Verschleiß.",
                grouped(polis_core::gates::mean_neighbour_distance(&self.world.universe)),
                self.value(Param::GatesExitWear) / PER_MILLE
            ),
        )];
        for galaxy in self.world.universe.galaxies.keys() {
            if *galaxy == start.galaxy || *galaxy == end.galaxy {
                continue;
            }
            let nearest = self
                .world
                .universe
                .systems
                .keys()
                .filter(|system| system.galaxy == *galaxy)
                .filter_map(|system| {
                    drift::from_line(&self.world.universe, *system, start, end).map(|distance| (distance, *system))
                })
                .min();
            let Some((distance, system)) = nearest else { continue };
            let near = distance <= limit;
            lines.push(Line {
                text: format!(
                    "Galaxie {galaxy}: {} entfernt, {}",
                    grouped(distance),
                    if near { "erreichbar" } else { "zu weit" }
                ),
                note: None,
                warn: false,
                buttons: if near {
                    vec![button(
                        format!("Abfahrt nach {system} in Auftrag geben"),
                        "abfahrt",
                        format!("{}>{system}", id.0),
                        true,
                    )]
                } else {
                    Vec::new()
                },
            });
        }
        lines
    }

    /// The strike of the main guild, or the threat of one.
    fn strike_lines(&self) -> Vec<Line> {
        let mut lines = Vec::new();
        if let Some(strike) = self.world.gates.strike {
            lines.push(Line {
                text: format!(
                    "Die Raumfahrergilde streikt: Ihre Tore sind geschlossen, {}.",
                    crate::game::notices::left_label(strike.ends.0 - self.moment.0)
                ),
                warn: true,
                ..Line::default()
            });
            lines.push(line(format!(
                "Quorum erreicht: {} von {} Mitgliedern",
                strike.voted, strike.members
            )));
            lines.push(line(format!(
                "Ansehen der Gilde −{} bei jedem Reich",
                self.value(Param::GatesStrikeStanding)
            )));
        } else if let Some(since) = self.world.ordal.underpaid {
            let weeks = (self.moment.0 - since.0) / self.value(Param::GatesWeekMs).max(1);
            if weeks > 0 {
                lines.push(Line {
                    text: format!("Streik droht: Der Richtquarz-Preis liegt seit {weeks} Wochen unter dem gerechten"),
                    note: Some(format!(
                        "Ab {} Wochen kann die Gilde ihre Tore schließen, wenn mindestens {} ihrer Mitglieder zustimmen.",
                        self.value(Param::OrdalStrikeWeeks),
                        percent(self.value(Param::GatesStrikeQuorum))
                    )),
                    warn: true,
                    buttons: Vec::new(),
                });
            }
        }
        lines
    }

    fn bridges_section(&self) -> Section {
        let full = self.value(Param::GatesFull);
        let mut lines = vec![
            line(format!(
                "Unter {} sind Sprünge langsamer, unter {} sieht man den Verschleiß, unter {} drohen Verluste ({}), bei 0 bricht die Brücke zusammen.",
                self.value(Param::GatesSlowBelow),
                self.value(Param::GatesVisibleBelow),
                self.value(Param::GatesRiskyBelow),
                percent(self.value(Param::GatesLossChance))
            )),
            noted(
                format!(
                    "Jede Seite verschleißt um {} je Woche und um einen Punkt je {} t Fracht, die von ihr abgeht.",
                    self.value(Param::GatesIdleWear),
                    grouped(self.value(Param::GatesFreightPerPoint))
                ),
                format!(
                    "Ein Richtquarz bringt eine Seite um {} zurück; die Gilde wartet unter {} wieder bis {full}.",
                    self.value(Param::GatesQuartzPoints),
                    self.value(Param::GatesTopupBelow)
                ),
            ),
            line(format!(
                "Andere Reiche helfen mit Adamant oder Psikristall, höchstens um {} je Seite und Woche; ohne Richtquarz verdoppelt sich der Preis alle {} Wochen.",
                self.value(Param::GatesHelpPoints),
                self.value(Param::GatesHelpDoublingWeeks)
            )),
        ];
        lines.splice(0..0, self.strike_lines());
        for (id, gate) in &self.world.gates.gates {
            if gate.span.needs_quartz() {
                lines.extend(self.bridge_lines(*id, gate));
            }
        }
        section("BRÜCKEN ZWISCHEN DEN GALAXIEN", lines)
    }

    /// The flight order between two galaxies: the ways the seat may use.
    fn route_text(&self, first: u32, second: u32) -> String {
        let ways = travel::ways(&self.world.gates, first, second, self.seat);
        let named: Vec<String> = ways
            .iter()
            .filter_map(|step| match step {
                travel::Way::Bridge { gate, .. } => {
                    let found = self.world.gates.gates.get(gate)?;
                    let ends: Vec<String> = found.sides.iter().map(|side| side.from.to_string()).collect();
                    Some(format!("Brücke {}", ends.join("–")))
                }
                travel::Way::Stream { first, second } => Some(format!("Dunkle-Materie-Strom Galaxie {first}–{second}")),
            })
            .collect();
        let text = if named.is_empty() {
            "Marschflug".to_owned()
        } else {
            named.join(", ")
        };
        format!("Flugauftrag Galaxie {first} → {second}: {text}")
    }

    fn streams_section(&self) -> Section {
        let pilot_fee = percent(self.value(Param::GatesPilotFee));
        let mut lines = Vec::new();
        for stream in &self.world.gates.streams {
            let name = format!("Dunkle-Materie-Strom Galaxie {}–{}", stream.first, stream.second);
            let (text, note) = if stream.carries() {
                (
                    format!("{name}: noch {} Dunkle Materie", Self::units(stream.matter)),
                    format!(
                        "Die Lotsen führen Flotten hindurch; Passage {pilot_fee} der Fracht. Die Gilde baut {} je Woche ab, dann versiegt er.",
                        self.value(Param::GatesStreamLoss)
                    ),
                )
            } else {
                (
                    format!("{name}: versiegt"),
                    format!(
                        "Er trägt keinen Weg mehr; nur {} Dunkle Materie je Woche rinnt noch.",
                        self.value(Param::GatesStreamTrickle)
                    ),
                )
            };
            lines.push(Line {
                text,
                note: Some(note),
                warn: !stream.carries(),
                buttons: vec![button(
                    "Strom zeigen",
                    "zeigen",
                    format!("strom:{}-{}", stream.first, stream.second),
                    true,
                )],
            });
        }
        let galaxies: Vec<u32> = self.world.universe.galaxies.keys().copied().collect();
        for (at, first) in galaxies.iter().enumerate() {
            for second in &galaxies[at + 1..] {
                lines.push(line(self.route_text(*first, *second)));
            }
        }
        if let Some(near) = drift::known(&self.world.universe, &self.round.settings, self.moment) {
            let when = if near.is_on(self.moment) {
                format!(
                    "jetzt, {}",
                    crate::game::notices::left_label(near.ends.0 - self.moment.0)
                )
            } else {
                format!("in {}", days_label(near.begins.0 - self.moment.0))
            };
            lines.push(noted(
                format!(
                    "Driftkonjunktion: Galaxie {} und {} kommen sich nahe ({when}).",
                    near.first, near.second
                ),
                format!(
                    "Dann verschleißt eine Brücke zwischen ihnen {saving} weniger und braucht {saving} weniger Richtquarz, und der Preis sinkt um {cut}.",
                    saving = percent(self.value(Param::GatesConjunctionSaving)),
                    cut = percent(self.value(Param::GatesConjunctionPriceCut))
                ),
            ));
        }
        section("WEGE ZWISCHEN DEN GALAXIEN", lines)
    }

    fn gates_window(&self) -> Value {
        json!({
            "sections": [
                self.overview(),
                self.near_section(),
                self.bridges_section(),
                self.streams_section(),
                self.commission_section(),
            ]
        })
    }

    fn upkeep_cost(&self, gate: &Gate) -> i64 {
        let points: i64 = gate
            .sides
            .iter()
            .map(|side| self.weekly_wear(gate, side.week_freight()))
            .sum();
        if gate.span.needs_quartz() {
            let spot = ordal::spot_price(&self.world, &self.round.settings, self.moment);
            points * spot / self.value(Param::GatesQuartzPoints).max(1)
        } else {
            points * self.value(Param::GatesMatterPrice) / self.value(Param::GatesMatterPoints).max(1)
        }
    }

    fn upkeep_lines(&self, id: GateId, gate: &Gate) -> Vec<Line> {
        let keeper = gate
            .warden
            .map_or_else(|| self.guild_name(gate), |warden| self.round.name_of(warden));
        let overdue = gate.overdue.map_or_else(String::new, |since| {
            format!(", überfällig seit {}", days_label(self.moment.0 - since.0))
        });
        let material = if gate.span.needs_quartz() {
            "Richtquarz"
        } else {
            "Dunkle Materie"
        };
        let standing = self
            .world
            .gates
            .standing(&self.round.settings, self.moment, gate.keeper, self.seat);
        let mine = gate.warden == Some(self.seat);
        vec![
            noted(
                format!("Wartung: {keeper}{overdue}"),
                format!("Gewartet wird mit {material}."),
            ),
            line(format!("Kosten: {} Adamant je Woche", grouped(self.upkeep_cost(gate)))),
            line("Lohn: Die Torgebühr (Maut) geht an dich, solange du das Tor wartest."),
            Line {
                text: format!(
                    "Laufbahn: Weg der Raumfahrer. Wer Tore wartet, wird Raumfahrer; ohne Tat in {} verfällt es.",
                    days_label(self.value(Param::GatesCareerLapseMs))
                ),
                note: Some(format!(
                    "Dein Ansehen bei der Gilde: {standing} (ab {} darfst du übernehmen).",
                    self.value(Param::GatesStandingNeeded)
                )),
                warn: false,
                buttons: vec![button(
                    "Wartung übernehmen",
                    "warten",
                    id.0.to_string(),
                    gate.is_open() && !mine && standing >= self.value(Param::GatesStandingNeeded),
                )],
            },
        ]
    }

    fn gate_pick(&self, id: GateId, from: SystemRef) -> Option<Value> {
        let gate = self.world.gates.gates.get(&id)?;
        let target = gate.other_end(from)?;
        let condition = gate.side(from)?.condition;
        let tons = self.value(Param::GatesConvoyTons);
        let mut lines = vec![Line {
            text: format!("Zustand: {}", self.state(gate, condition)),
            note: gate.locked.then(|| "Die Gilde hat das Tor gesperrt.".to_owned()),
            warn: condition < milli(self.value(Param::GatesSlowBelow)),
            buttons: Vec::new(),
        }];
        let toll = self.value(Param::GatesToll);
        lines.push(line(format!(
            "Maut {} der Fracht an {}{}",
            percent(toll),
            gate.warden
                .map_or_else(|| self.guild_name(gate), |warden| self.round.name_of(warden)),
            gate.orderer.map_or_else(String::new, |orderer| format!(
                ", ein Viertel an {}",
                self.round.name_of(orderer)
            ))
        )));
        if let Some(passage) = self.passage(gate, from) {
            lines.push(line(format!(
                "Tempo: im System langsam ({} je Weg), zwischen den Toren {}-mal so schnell wie der Marschflug.",
                span_label(self.value(Param::GatesSystemLegMs)),
                self.value(Param::GatesGateSpeed)
            )));
            lines.push(line(format!(
                "Aufladen: {} für {} t{}",
                span_label(passage.charge),
                grouped(tons),
                if condition < milli(self.value(Param::GatesSlowBelow)) {
                    ", länger, weil verschlissen"
                } else {
                    ""
                }
            )));
            lines.push(Line {
                text: format!(
                    "Ohne Tor {}, mit Tor {}",
                    span_label(passage.cruise),
                    span_label(passage.with_gate())
                ),
                note: None,
                warn: false,
                buttons: vec![button(
                    format!("Flotte hindurchschicken ({} t)", grouped(tons)),
                    "springen",
                    format!("{}>{from}>{tons}", id.0),
                    gate.is_open(),
                )],
            });
        }
        let upkeep = self.upkeep_lines(id, gate);
        Some(json!({
            "target": format!("{PICK}:{}:{from}", id.0),
            "name": format!("Tor {from} → {target}"),
            "kind": "Sprungtor",
            "path": format!("{from}"),
            "sections": [section("SPRUNG", lines), section("WARTUNG", upkeep)],
        }))
    }

    fn holder_name(&self, holder: Holder) -> String {
        match holder {
            Holder::Free => "niemand".to_owned(),
            Holder::Realm(player) => self.round.name_of(player),
            Holder::Bund => "Schürferbund von Ordal".to_owned(),
        }
    }

    fn ordal_window(&self) -> Value {
        let state = &self.world.ordal;
        let full = self.value(Param::GatesFull);
        let Some(place) = state.place else {
            return json!({ "sections": [section("ORDAL", vec![line("Ordal ist noch nicht entdeckt.")])] });
        };
        let weekly = ordal::weekly_unrest(state, &self.round.settings, self.moment);
        let mine = state.holder == Holder::Realm(self.seat);
        let mut world_lines = vec![
            noted(
                format!("Herr der Welt: {}", self.holder_name(state.holder)),
                format!(
                    "Ordal, die Glaswelt der Schürfer, System {}. Die einzige Quelle von Richtquarz.",
                    place.system_ref()
                ),
            ),
            Line {
                text: format!(
                    "Unruhe der Schürfer {} von {full} · {} je Woche",
                    Self::points(state.unrest),
                    signed(weekly)
                ),
                note: Some(format!(
                    "Ab {} brodelt es, ab {} erheben sie sich; dann fließt nichts mehr, und nach {} Wochen siegen sie.",
                    self.value(Param::OrdalSeethe),
                    self.value(Param::OrdalRise),
                    self.value(Param::OrdalWinWeeks)
                )),
                warn: state.unrest >= milli(self.value(Param::OrdalSeethe)),
                buttons: Vec::new(),
            },
        ];
        if state.rising.is_some() {
            world_lines.push(Line {
                text: "Die Schürfer haben sich erhoben.".to_owned(),
                note: Some(
                    "Siegen sie, gehört Ordal dem Schürferbund, und jede unzufriedene Welt im Universum wird unruhiger."
                        .to_owned(),
                ),
                warn: true,
                buttons: Vec::new(),
            });
            world_lines.push(Line {
                text: "Kein Richtquarz fließt; die Brücken verlieren ihre Ausrichtung.".to_owned(),
                warn: true,
                ..Line::default()
            });
        }
        if !mine {
            let siege = state.siege;
            let free = state.holder == Holder::Free;
            world_lines.push(Line {
                text: if free {
                    "Ordal ist frei: Besetzt du es, gehört es dir sofort.".to_owned()
                } else {
                    format!(
                        "Besetzen heißt belagern: {}, der Herr wird gewarnt.",
                        span_label(self.value(Param::OrdalSiegeMs))
                    )
                },
                note: Some(format!(
                    "Folge: Unruhe +{}; alle sehen dich als Herrn der einzigen Quelle.",
                    self.value(Param::OrdalOccupyUnrest)
                )),
                warn: false,
                buttons: vec![button("Besetzen", "besetzen", "ordal", siege.is_none())],
            });
        }
        let mut sections = vec![section("ORDAL", world_lines)];
        sections.push(self.quartz_section());
        if mine {
            sections.push(self.mining_section());
            sections.push(self.calm_section());
        }
        json!({ "sections": sections })
    }

    fn quartz_section(&self) -> Section {
        let spot = ordal::spot_price(&self.world, &self.round.settings, self.moment);
        let stock = Self::units(self.world.ordal.stock.get(&self.seat).copied().unwrap_or(0));
        let mut lines = vec![
            line(format!(
                "Nur Raumfahrer können Richtquarz verwenden: für Tore zwischen den Galaxien. Andere kaufen, horten und verkaufen ihn; gehortet verliert er {} je Woche.",
                percent(self.value(Param::OrdalHoardDecay))
            )),
            line(format!(
                "Die Raumfahrergilde hält {} Adamant je Einheit für gerecht{}.",
                grouped(spot),
                if drift::current(&self.world.universe, &self.round.settings, self.moment).is_some() {
                    format!(
                        " (Driftkonjunktion −{})",
                        percent(self.value(Param::GatesConjunctionPriceCut))
                    )
                } else {
                    String::new()
                }
            )),
            line(format!("Dein Lager: {stock} Richtquarz")),
        ];
        let batch = self.value(Param::OrdalBatch);
        let (pilots, pilots_standing) = ordal::bid_of(&self.world, &self.round.settings, self.moment, Buyer::Lotsen);
        let (hoard, hoard_standing) = ordal::bid_of(&self.world, &self.round.settings, self.moment, Buyer::Kaltmark);
        let enough = stock >= batch;
        lines.push(Line {
            text: format!(
                "Andere Käufer für {batch} Einheiten: die Freien Lotsen zahlen {} je Einheit (Raumfahrergilde {}), Kaltmark zahlt {} und hortet (Raumfahrergilde {}, Kaltmark +{}).",
                grouped(pilots),
                signed(-pilots_standing),
                grouped(hoard),
                signed(-hoard_standing),
                self.value(Param::OrdalKaltmarkFavour)
            ),
            note: None,
            warn: false,
            buttons: vec![
                button("An die Freien Lotsen verkaufen", "verkaufen", "lotsen", enough),
                button("An Kaltmark verkaufen", "verkaufen", "kaltmark", enough),
            ],
        });
        section("RICHTQUARZ", lines)
    }

    fn mining_section(&self) -> Section {
        let state = &self.world.ordal;
        let cost = ordal::unit_cost(state, &self.round.settings, self.moment);
        let paces: Vec<Button> = Pace::ALL
            .iter()
            .map(|pace| {
                button(
                    format!(
                        "{} ({} je Woche)",
                        pace.label(),
                        pace.units(&self.round.settings, self.moment)
                    ),
                    "foerdern",
                    pace.label(),
                    *pace != state.pace && !(*pace == Pace::Hard && state.elders),
                )
            })
            .collect();
        let contract = match (state.contract, state.counter) {
            (Some(price), _) => format!(
                "Vertrag: {} Adamant je Einheit; die Gilde kauft, was ihre Tore brauchen.",
                grouped(price)
            ),
            (None, Some(counter)) => format!("Gegenangebot der Gilde: {} Adamant je Einheit.", grouped(counter)),
            (None, None) => "Noch kein Vertrag mit der Raumfahrergilde.".to_owned(),
        };
        let delivery = state.delivered.map(|(amount, paid)| {
            line(format!(
                "Letzte Lieferung an die Gilde: {} Richtquarz für {} Adamant",
                Self::units(amount),
                grouped(paid)
            ))
        });
        let offers = [
            Param::OrdalOfferLow,
            Param::OrdalOfferFair,
            Param::OrdalOfferHigh,
            Param::OrdalOfferTop,
        ];
        let prices: Vec<Button> = offers
            .iter()
            .map(|param| {
                let price = self.value(*param);
                button(grouped(price), "preis", price.to_string(), true)
            })
            .collect();
        let answers: Vec<String> = offers
            .iter()
            .map(|param| {
                let price = self.value(*param);
                let said = match ordal::answer(&self.world, &self.round.settings, self.moment, price) {
                    Answer::Accepted => "nimmt an".to_owned(),
                    Answer::Countered(counter) => format!("bietet {}", grouped(counter)),
                    Answer::Refused => "lehnt ab".to_owned(),
                };
                format!("{}: {said}", grouped(price))
            })
            .collect();
        let mut lines = vec![
            Line {
                text: format!(
                    "Förderung {}: {} je Woche zu {} Adamant je Einheit (Raubbau {})",
                    state.pace.label(),
                    state.pace.units(&self.round.settings, self.moment),
                    grouped(cost),
                    percent(state.raubbau)
                ),
                note: Some(format!(
                    "Harte Förderung treibt die Unruhe und den Raubbau; sanfte nimmt beides zurück.{}",
                    if state.elders {
                        " Der Ältestenrat erlaubt keine harte Förderung."
                    } else {
                        ""
                    }
                )),
                warn: false,
                buttons: paces,
            },
            Line {
                text: contract,
                note: Some(format!(
                    "Ohne Vertrag fließt nichts zur Gilde, und an ihr verdienst du nichts. Die Gilde: {}.",
                    answers.join(" · ")
                )),
                warn: false,
                buttons: prices,
            },
        ];
        lines.extend(delivery);
        if let Some(counter) = state.counter {
            lines.push(Line {
                text: format!("Gegenangebot annehmen: {} Adamant je Einheit", grouped(counter)),
                buttons: vec![button("Annehmen", "annehmen", "ordal", true)],
                ..Line::default()
            });
        }
        section("FÖRDERUNG UND PREIS", lines)
    }

    fn calm_section(&self) -> Section {
        let state = &self.world.ordal;
        let lines = Means::ALL
            .iter()
            .map(|means| {
                let effect = ordal::means_effect(
                    state,
                    &self.round.settings,
                    self.moment,
                    *means,
                    ordal::form_of_holder(&self.world, self.seat),
                );
                let (label, text) = match means {
                    Means::Garrison => ("Garnison", "Gewalt: ein Groll bleibt, der jede Woche Unruhe bringt."),
                    Means::Share => ("Anteil", "Geld: jede Einheit wird teurer."),
                    Means::Elders => (
                        "Ältestenrat",
                        "Mitsprache: keine harte Förderung mehr; kein Gesetz des Reichs.",
                    ),
                    Means::Ringleaders => ("Rädelsführer", "Geheim: kann misslingen und einen Groll säen."),
                    Means::Guild => (
                        "Mission der Gilde",
                        "Gemeinsam mit der Gilde, nur während des Aufstands.",
                    ),
                };
                let tyranny = *means == Means::Elders
                    && ordal::form_of_holder(&self.world, self.seat) == Some(polis_core::politics::Form::Tyranny);
                let note = effect.map_or_else(
                    || {
                        if tyranny {
                            "Unter der Tyrannei gibt es keinen Ältestenrat.".to_owned()
                        } else {
                            "geht jetzt nicht".to_owned()
                        }
                    },
                    |(change, price)| format!("Unruhe {}, {} Adamant", signed(change), grouped(price.adamant)),
                );
                Line {
                    text: text.to_owned(),
                    note: Some(note),
                    warn: false,
                    buttons: vec![button(label, "beruhigen", means_code(*means), effect.is_some())],
                }
            })
            .collect();
        section("DIE SCHÜRFER BERUHIGEN", lines)
    }
}

fn means_code(means: Means) -> &'static str {
    match means {
        Means::Garrison => "garnison",
        Means::Share => "anteil",
        Means::Elders => "aelteste",
        Means::Ringleaders => "raedelsfuehrer",
        Means::Guild => "gilde",
    }
}

fn means_of(code: &str) -> Option<Means> {
    Means::ALL.iter().copied().find(|means| means_code(*means) == code)
}

fn look(viewer: Viewer<'_>) -> Look<'_> {
    Look {
        world: viewer.round.world_now(),
        round: viewer.round,
        seat: viewer.seat,
        moment: viewer.round.game_time(),
    }
}

/// The sections of a window as one part of the map's window `auswahl`: each
/// line with its note, the buttons that can be pressed as its actions.
fn as_part(title: &str, view: &Value) -> Value {
    let mut lines = Vec::new();
    let mut actions = Vec::new();
    for section in view["sections"].as_array().into_iter().flatten() {
        for line in section["lines"].as_array().into_iter().flatten() {
            let text = line["text"].as_str().unwrap_or_default();
            lines.push(match line["note"].as_str() {
                Some(note) => format!("{text} · {note}"),
                None => text.to_owned(),
            });
            for button in line["buttons"].as_array().into_iter().flatten() {
                if button["enabled"].as_bool() == Some(true) {
                    actions.push(json!({
                        "n": button["name"],
                        "a": button["argument"],
                        "label": button["label"],
                    }));
                }
            }
        }
    }
    json!({ "title": title, "lines": lines, "actions": actions })
}

/// What the gates say about a mark picked on the map: a gate's end or Ordal.
#[must_use]
pub fn selection_part(viewer: Viewer<'_>, object: &ChartObject) -> Option<Value> {
    let Kind::Mark(art) = &object.kind else {
        return None;
    };
    let shown = look(viewer);
    if art == ORDAL_MARK {
        return Some(as_part("Ordal", &shown.ordal_window()));
    }
    if art == STREAM_MARK {
        let wanted = format!("{STREAM_MARK}:{}", object.path);
        let lines: Vec<Line> = shown
            .streams_section()
            .lines
            .into_iter()
            .filter(|line| line.buttons.iter().any(|pressed| pressed.argument == wanted))
            .collect();
        return (!lines.is_empty())
            .then(|| as_part("Dunkle-Materie-Strom", &json!({ "sections": [{ "lines": lines }] })));
    }
    if art != GATE_MARK {
        return None;
    }
    let (id, from) = object.path.split_once(':')?;
    let view = shown.gate_pick(GateId(id.parse().ok()?), from.parse().ok()?)?;
    Some(as_part("Sprungtor", &view))
}

/// Parses `tor:<id>:<g>:<s>` into the gate and the side it is seen from.
fn parse_pick(argument: &str) -> Option<(GateId, SystemRef)> {
    let rest = argument.strip_prefix(PICK)?.strip_prefix(':')?;
    let (id, from) = rest.split_once(':')?;
    Some((GateId(id.parse().ok()?), from.parse().ok()?))
}

/// What a window of the gates or of Ordal shows.
#[must_use]
pub fn view(viewer: Viewer<'_>, window_key: &str, argument: Option<&str>) -> Option<Value> {
    let shown = look(viewer);
    match window_key {
        GATES => Some(shown.gates_window()),
        ORDAL => Some(shown.ordal_window()),
        _ => {
            let (id, from) = parse_pick(argument?)?;
            shown.gate_pick(id, from)
        }
    }
}

fn gate_id(text: &str) -> Result<GateId, String> {
    text.parse()
        .map(GateId)
        .map_err(|_| "Dieses Tor gibt es nicht".to_owned())
}

fn system(text: &str) -> Result<SystemRef, String> {
    text.parse().map_err(|_| "Dieses System gibt es nicht".to_owned())
}

fn gate_order(player: PlayerId, action: Action<'_>) -> Option<Result<Order, String>> {
    let mut parts = action.argument.split('>');
    let (first_part, second_part, third_part) = (
        parts.next().unwrap_or_default(),
        parts.next().unwrap_or_default(),
        parts.next().unwrap_or_default(),
    );
    let first = || first_part;
    let second = || second_part;
    let third = || third_part;
    Some(match action.name {
        "helfen" => (|| {
            let good = match third() {
                "adamant" => Good::Adamant,
                "psikristall" => Good::Psikristall,
                _ => return Err("Helfen geht mit Adamant oder Psikristall".to_owned()),
            };
            Ok(Order::Help {
                player,
                gate: gate_id(first())?,
                side: system(second())?,
                good,
            })
        })(),
        "warten" => gate_id(first()).map(|gate| Order::TakeOver { player, gate }),
        "sperren" | "oeffnen" => gate_id(first()).map(|gate| Order::Lock {
            player,
            gate,
            locked: action.name == "sperren",
        }),
        "hacken" => gate_id(first()).map(|gate| Order::Hack { player, gate }),
        "neubau" => gate_id(first()).map(|gate| Order::Rebuild { player, gate }),
        "auftrag" => (|| {
            Ok(Order::Commission {
                player,
                from: system(first())?,
                target: system(second())?,
            })
        })(),
        "abfahrt" => (|| {
            Ok(Order::Exit {
                player,
                bridge: gate_id(first())?,
                target: system(second())?,
            })
        })(),
        "springen" => (|| {
            Ok(Order::Jump {
                player,
                gate: gate_id(first())?,
                from: system(second())?,
                cargo: third().parse().map_err(|_| "Keine Fracht".to_owned())?,
            })
        })(),
        _ => return None,
    })
}

fn ordal_order(player: PlayerId, action: Action<'_>) -> Option<Result<ordal::Order, String>> {
    Some(match action.name {
        "besetzen" => Ok(ordal::Order::Occupy { player }),
        "foerdern" => Pace::ALL
            .iter()
            .copied()
            .find(|pace| pace.label() == action.argument)
            .map(|pace| ordal::Order::Mine { player, pace })
            .ok_or_else(|| "Diese Förderung gibt es nicht".to_owned()),
        "preis" => action
            .argument
            .parse()
            .map(|price| ordal::Order::Offer { player, price })
            .map_err(|_| "Kein Preis".to_owned()),
        "annehmen" => Ok(ordal::Order::Accept { player }),
        "verkaufen" => match action.argument {
            "lotsen" => Ok(ordal::Order::Sell {
                player,
                buyer: Buyer::Lotsen,
            }),
            "kaltmark" => Ok(ordal::Order::Sell {
                player,
                buyer: Buyer::Kaltmark,
            }),
            _ => Err("Diesen Käufer gibt es nicht".to_owned()),
        },
        "beruhigen" => means_of(action.argument)
            .map(|means| ordal::Order::Calm { player, means })
            .ok_or_else(|| "Dieses Mittel gibt es nicht".to_owned()),
        _ => return None,
    })
}

/// The command an action in a window of the gates or of Ordal stands for.
pub fn action(viewer: Viewer<'_>, action: Action<'_>) -> Option<Result<Command, String>> {
    let player = viewer.seat;
    if let Some(order) = gate_order(player, action) {
        return Some(order.map(Command::Gates));
    }
    ordal_order(player, action).map(|order| order.map(Command::Ordal))
}

fn news(notice_key: String, sheet: Sheet, title: String, stake: String, happened: GameMs, window: &str) -> Notice {
    Notice {
        key: notice_key,
        sheet,
        decision: false,
        urgent: false,
        title,
        stake,
        deadline: None,
        happened: Some(happened),
        window: Some(window.to_owned()),
        category: Some("Herold".to_owned()),
        ..Notice::default()
    }
}

fn herold(round: &Round, world: &World, moment: GameMs) -> Vec<Notice> {
    let since = moment.0 - round.settings.value(Param::GatesWeekMs, moment);
    world
        .gates
        .chronicle
        .iter()
        .filter(|entry| entry.happened.0 >= since)
        .filter_map(|entry| {
            let (title, stake, window) = match entry.what {
                What::Seethes => (
                    "Ordal brodelt".to_owned(),
                    "Die Schürfer sind unruhig; bald erheben sie sich.".to_owned(),
                    ORDAL,
                ),
                What::Rises => (
                    "Die Schürfer von Ordal erheben sich".to_owned(),
                    "Kein Richtquarz fließt; die Brücken verlieren ihre Ausrichtung.".to_owned(),
                    ORDAL,
                ),
                What::Strike => (
                    "Die Raumfahrergilde streikt".to_owned(),
                    "Ihre Tore sind geschlossen, bis der Streik endet.".to_owned(),
                    GATES,
                ),
                What::StrikeEnded => (
                    "Der Streik der Raumfahrergilde ist vorbei".to_owned(),
                    "Ihre Tore sind wieder offen.".to_owned(),
                    GATES,
                ),
                What::Won => (
                    "Der Aufstand von Ordal hat gesiegt".to_owned(),
                    "Ordal gehört dem Schürferbund; eine Welle von Aufständen geht aus.".to_owned(),
                    ORDAL,
                ),
                What::Visible { gate, side } => (
                    format!("Verschleiß an Tor {} sichtbar", gate.0),
                    format!("Seite {side}: Sprünge werden langsamer."),
                    GATES,
                ),
                What::Risky { gate, side } => (
                    format!("Tor {} wird riskant", gate.0),
                    format!("Seite {side}: Sprünge können Schiffe kosten."),
                    GATES,
                ),
                What::Collapsed { gate } => (
                    format!("Tor {} ist zusammengebrochen", gate.0),
                    "Es trägt keinen Weg mehr.".to_owned(),
                    GATES,
                ),
                _ => return None,
            };
            Some(news(
                format!("herold:{}:{}", entry.happened.0, title),
                Sheet::Universe,
                title,
                stake,
                entry.happened,
                window,
            ))
        })
        .collect()
}

/// The notices of the gates and of Ordal for `seat`: the Herold for all,
/// a siege of the own Ordal, restless miners and an overdue own gate.
#[must_use]
pub fn notices(round: &Round, seat: PlayerId) -> Vec<Notice> {
    let world = round.world_now();
    let moment = round.game_time();
    let mut found = herold(round, &world, moment);
    let mine = world.ordal.holder == Holder::Realm(seat);
    if mine && let Some(siege) = world.ordal.siege {
        found.push(Notice {
            key: format!("ordal:belagerung:{}", siege.ends.0),
            sheet: Sheet::Needs,
            decision: true,
            urgent: true,
            title: format!("{} belagert Ordal", round.name_of(siege.player)),
            stake: "Sonst fällt Ordal mit allem Richtquarz an den Belagerer.".to_owned(),
            deadline: Some(siege.ends),
            happened: None,
            window: Some(ORDAL.to_owned()),
            category: Some("Ordal".to_owned()),
            ..Notice::default()
        });
    }
    if mine && world.ordal.unrest >= milli(round.settings.value(Param::OrdalSeethe, moment)) {
        found.push(Notice {
            key: "ordal:unruhe".to_owned(),
            sheet: Sheet::Needs,
            decision: true,
            urgent: world.ordal.rising.is_some(),
            title: "Die Schürfer von Ordal sind unruhig".to_owned(),
            stake: "Sonst erheben sie sich, und kein Richtquarz fließt.".to_owned(),
            deadline: None,
            happened: None,
            window: Some(ORDAL.to_owned()),
            category: Some("Ordal".to_owned()),
            ..Notice::default()
        });
    }
    for (id, gate) in &world.gates.gates {
        if gate.warden == Some(seat) && gate.overdue.is_some() {
            found.push(Notice {
                key: format!("tor:{}:wartung", id.0),
                sheet: Sheet::Needs,
                decision: true,
                urgent: false,
                title: format!("Wartung von Tor {} ist überfällig", id.0),
                stake: "Sonst verschleißt es weiter bis zum Wrack.".to_owned(),
                deadline: None,
                happened: None,
                window: Some(GATES.to_owned()),
                category: Some("Sprungtore".to_owned()),
                ..Notice::default()
            });
        }
    }
    if let Some(near) = drift::known(&world.universe, &round.settings, moment)
        && !near.is_on(moment)
    {
        found.push(Notice {
            key: format!("drift:{}", near.begins.0),
            sheet: Sheet::Timeline,
            decision: false,
            urgent: false,
            title: format!("Driftkonjunktion Galaxie {} und {}", near.first, near.second),
            stake: "Brücken zwischen ihnen brauchen dann weniger Richtquarz.".to_owned(),
            deadline: Some(near.begins),
            happened: None,
            window: Some(GATES.to_owned()),
            category: Some("Sprungtore".to_owned()),
            ..Notice::default()
        });
    }
    found
}

/// The action and the German sentence of an event of the gates, for the
/// log and the feed.
#[must_use]
pub fn describe_gates(round: &Round, happening: &Happening) -> (&'static str, String) {
    match happening {
        Happening::Jumped {
            player,
            gate,
            from,
            cargo,
            toll,
            lost,
            ..
        } => (
            "Sprung",
            format!(
                "{} springt von {from} durch Tor {} mit {} t, Maut {}{}",
                round.name_of(*player),
                gate.0,
                grouped(*cargo),
                grouped(*toll),
                if *lost { ", Schiffe verloren" } else { "" }
            ),
        ),
        Happening::Helped {
            player,
            gate,
            side,
            points,
            price,
        } => (
            "Torwartung",
            format!(
                "{} hilft Tor {} an Seite {side} um {points} für {} Adamant und {} Psikristall",
                round.name_of(*player),
                gate.0,
                grouped(price.adamant),
                grouped(price.psikristall)
            ),
        ),
        Happening::TookOver { player, gate } => (
            "Torwartung",
            format!("{} übernimmt die Wartung von Tor {}", round.name_of(*player), gate.0),
        ),
        Happening::Commissioned {
            player,
            gate,
            price,
            quartz,
        } => (
            "Torauftrag",
            format!(
                "{} gibt Tor {} in Auftrag für {} Adamant und {} Richtquarz",
                round.name_of(*player),
                gate.0,
                grouped(*price),
                quartz / PER_MILLE
            ),
        ),
        Happening::Locked { player, gate, locked } => (
            "Torsperre",
            format!(
                "{} {} Tor {}",
                round.name_of(*player),
                if *locked { "sperrt" } else { "öffnet" },
                gate.0
            ),
        ),
        Happening::Hacked {
            player,
            gate,
            standing,
            clash,
        } => (
            "Torsperre",
            format!(
                "{} hackt die Sperre von Tor {} (Ansehen −{standing}){}",
                round.name_of(*player),
                gate.0,
                if *clash { ", Kampf mit der Gilde" } else { "" }
            ),
        ),
    }
}

/// The action and the German sentence of an event of Ordal.
#[must_use]
pub fn describe_ordal(round: &Round, happening: &ordal::Happening) -> (&'static str, String) {
    use ordal::Happening as Did;
    match happening {
        Did::Occupied { player } => ("Ordal", format!("{} besetzt Ordal", round.name_of(*player))),
        Did::Besieged { player, .. } => ("Ordal", format!("{} belagert Ordal", round.name_of(*player))),
        Did::Paced { player, pace } => (
            "Ordal",
            format!("{} fördert auf Ordal {}", round.name_of(*player), pace.label()),
        ),
        Did::Offered { player, price, answer } => (
            "Richtquarz",
            format!(
                "{} bietet Richtquarz zu {} an: {}",
                round.name_of(*player),
                grouped(*price),
                match answer {
                    Answer::Accepted => "Vertrag".to_owned(),
                    Answer::Countered(counter) => format!("Gegenangebot {}", grouped(*counter)),
                    Answer::Refused => "abgelehnt".to_owned(),
                }
            ),
        ),
        Did::Sold {
            player,
            buyer,
            units,
            price,
            ..
        } => (
            "Richtquarz",
            format!(
                "{} verkauft {units} Richtquarz zu {} an {}",
                round.name_of(*player),
                grouped(*price),
                match buyer {
                    Buyer::Lotsen => "die Freien Lotsen",
                    Buyer::Kaltmark => "Kaltmark",
                }
            ),
        ),
        Did::Calmed {
            player, means, change, ..
        } => (
            "Ordal",
            format!(
                "{} beruhigt die Schürfer ({}): Unruhe {}",
                round.name_of(*player),
                means_code(*means),
                signed(*change)
            ),
        ),
    }
}

/// The player behind an event of the gates or of Ordal.
#[must_use]
pub fn actor(happening: &Happening) -> PlayerId {
    match happening {
        Happening::Jumped { player, .. }
        | Happening::Helped { player, .. }
        | Happening::TookOver { player, .. }
        | Happening::Commissioned { player, .. }
        | Happening::Locked { player, .. }
        | Happening::Hacked { player, .. } => *player,
    }
}

/// The player behind an event of Ordal.
#[must_use]
pub fn ordal_actor(happening: &ordal::Happening) -> PlayerId {
    use ordal::Happening as Did;
    match happening {
        Did::Occupied { player }
        | Did::Besieged { player, .. }
        | Did::Paced { player, .. }
        | Did::Offered { player, .. }
        | Did::Sold { player, .. }
        | Did::Calmed { player, .. } => *player,
    }
}

#[cfg(test)]
mod tests {
    use polis_core::EventKind;
    use polis_core::gates::chronicle::{Entry, What};
    use polis_core::gates::{GateId, guild};
    use polis_core::ordal::Happening as Did;
    use polis_core::universe::Price;

    use super::*;
    use crate::game::seeds::gates::tests::staged;

    fn round(scenario: &str) -> Round {
        let mut round = Round::for_tests();
        round.clock.frozen = Some(GameMs(0));
        round.world = staged(scenario);
        round
    }

    fn viewer(round: &Round) -> Viewer<'_> {
        Viewer {
            round,
            seat: PlayerId(1),
        }
    }

    fn shown(round: &Round, key: &str, argument: Option<&str>) -> String {
        view(viewer(round), key, argument).unwrap().to_string()
    }

    fn buttons(value: &Value) -> Vec<(String, String, String, bool)> {
        let mut found = Vec::new();
        for section in value["sections"].as_array().unwrap() {
            for row in section["lines"].as_array().unwrap() {
                for pressed in row.get("buttons").and_then(Value::as_array).into_iter().flatten() {
                    found.push((
                        pressed["label"].as_str().unwrap().to_owned(),
                        pressed["name"].as_str().unwrap().to_owned(),
                        pressed["argument"].as_str().unwrap().to_owned(),
                        pressed["enabled"].as_bool().unwrap(),
                    ));
                }
            }
        }
        found
    }

    fn home(round: &Round) -> SystemRef {
        round.world.players[&PlayerId(1)].capital.unwrap().system_ref()
    }

    fn act(round: &Round, window: &str, name: &str, argument: &str) -> Option<Result<Command, String>> {
        action(viewer(round), Action { window, name, argument })
    }

    #[test]
    fn labels_read_the_german_way() {
        assert_eq!(signed(3), "+3");
        assert_eq!(signed(-4), "−4");
        assert_eq!(signed(0), "0");
        assert_eq!(span_label(2 * 3_600_000 + 5 * 60_000), "2 Std 5 Min");
        assert_eq!(span_label(40 * 60_000), "40 Min");
        assert_eq!(span_label(3 * 3_600_000), "3 Std");
        assert_eq!(days_label(2 * 86_400_000), "2 T");
        assert_eq!(percent(20), "2 %");
        assert_eq!(means_of("garnison"), Some(Means::Garrison));
        assert_eq!(means_of("nichts"), None);
        for means in Means::ALL {
            assert_eq!(means_of(means_code(*means)), Some(*means));
        }
    }

    #[test]
    fn the_strike_threat_names_the_configured_quorum() {
        let mut round = round("kopplung-streik");
        round
            .settings
            .change(Param::GatesStrikeQuorum, 750, GameMs(0), false)
            .unwrap();
        let text = shown(&round, GATES, None);
        assert!(text.contains("Streik droht"), "{text}");
        assert!(
            text.contains("wenn mindestens 75 % ihrer Mitglieder zustimmen"),
            "{text}"
        );
    }

    #[test]
    fn the_gates_window_names_rarity_cost_toll_and_the_guild() {
        let round = round("tor-auftrag");
        let text = shown(&round, GATES, None);
        for fact in [
            "Tore auf 1200 Systeme",
            "Zwischen den Galaxien braucht ein Tor Richtquarz von Ordal.",
            "Die Raumfahrergilde hat 40 Dunkle Materie und 10 Richtquarz.",
            "Maut 2 %",
            "Wrack",
            "gewartet (95 von 100)",
            "mit Tor ",
            "Dunkle-Materie-Strom Galaxie 1–2: noch 60 Dunkle Materie",
            "Ein Tor in einer Galaxie kostet 120.000 Adamant",
        ] {
            assert!(text.contains(fact), "{fact}: {text}");
        }
        let value = view(viewer(&round), GATES, None).unwrap();
        let pressed = buttons(&value);
        let near = pressed.iter().find(|button| button.1 == "sel").unwrap();
        assert!(near.0.starts_with("Tor nach "), "{near:?}");
        assert!(near.2.starts_with("tor:"));
        assert!(pressed.iter().any(|button| button.1 == "auftrag" && button.3));
        assert!(
            pressed
                .iter()
                .any(|button| button.0 == "Strom zeigen" && button.2 == "strom:1-2")
        );
        assert!(pressed.iter().any(|button| button.1 == "open" && button.2 == ORDAL));
    }

    #[test]
    fn a_worn_bridge_shows_each_side_and_who_may_help() {
        let round = round("tor-verschleiss");
        let text = shown(&round, GATES, None);
        assert!(
            text.contains("Seite 1:27 (Richtung 2:11): verschlissen (52 von 100)"),
            "{text}"
        );
        assert!(text.contains("Fracht 35.000 t je Woche, −55 je Woche"), "{text}");
        assert!(text.contains("Fracht 7.000 t je Woche, −15 je Woche"), "{text}");
        assert!(text.contains("Unter 60 sind Sprünge langsamer"), "{text}");
        assert!(text.contains("um 20 zurück"), "{text}");
        assert!(text.contains("höchstens um 10 je Seite und Woche"), "{text}");
        assert!(text.contains("Galaxie 3: "), "{text}");
        let pressed = buttons(&view(viewer(&round), GATES, None).unwrap());
        let help = pressed
            .iter()
            .find(|button| button.0.starts_with("Bei 1:27 helfen"))
            .unwrap();
        assert!(help.0.contains("50.000 Adamant"));
        assert!(help.3);
        let id = help.2.split('>').next().unwrap().to_owned();
        assert_eq!(help.2, format!("{id}>1:27>adamant"));
        assert_eq!(
            act(&round, GATES, "helfen", &help.2),
            Some(Ok(Command::Gates(Order::Help {
                player: PlayerId(1),
                gate: GateId(id.parse().unwrap()),
                side: "1:27".parse().unwrap(),
                good: Good::Adamant
            })))
        );
        assert_eq!(
            act(&round, GATES, "helfen", &format!("{id}>1:27>erz")),
            Some(Err("Helfen geht mit Adamant oder Psikristall".to_owned()))
        );
        assert!(pressed.iter().any(|button| button.2.ends_with(">psikristall")));
    }

    #[test]
    fn a_locked_bridge_can_be_hacked_or_opened_by_its_guild() {
        let mut round = round("tor-verschleiss");
        let id = *round
            .world
            .gates
            .gates
            .iter()
            .find(|(_, gate)| gate.span == Span::Bridge)
            .unwrap()
            .0;
        round.world.gates.gates.get_mut(&id).unwrap().locked = true;
        let text = shown(&round, GATES, None);
        assert!(text.contains("Hacken kostet Ansehen −10"), "{text}");
        let pressed = buttons(&view(viewer(&round), GATES, None).unwrap());
        assert!(
            pressed
                .iter()
                .any(|button| button.1 == "hacken" && button.2 == id.0.to_string())
        );
        round
            .world
            .gates
            .guilds
            .get_mut(&guild::MAIN)
            .unwrap()
            .members
            .insert(PlayerId(1));
        let pressed = buttons(&view(viewer(&round), GATES, None).unwrap());
        assert!(
            pressed
                .iter()
                .any(|button| button.0 == "Öffnen" && button.1 == "oeffnen")
        );
        round.world.gates.gates.get_mut(&id).unwrap().locked = false;
        let pressed = buttons(&view(viewer(&round), GATES, None).unwrap());
        assert!(pressed.iter().any(|button| button.0 == "Sperren"));
        round.world.gates.gates.get_mut(&id).unwrap().stage = Stage::Wreck;
        let text = shown(&round, GATES, None);
        assert!(text.contains("zusammengebrochen"), "{text}");
        let pressed = buttons(&view(viewer(&round), GATES, None).unwrap());
        assert!(pressed.iter().any(|button| button.1 == "neubau"));
    }

    fn object(art: &str, path: &str) -> ChartObject {
        ChartObject {
            kind: Kind::Mark(art.to_owned()),
            path: path.to_owned(),
            parent: None,
            pos_x: 0,
            pos_y: 0,
            radius: 0,
            extent: 0,
            orbit: 0,
            angle_step: 0,
            name: String::new(),
            owned: false,
            known: true,
        }
    }

    #[test]
    fn a_gate_or_ordal_picked_on_the_map_gets_a_part() {
        let round = round("tor-sprung");
        let home = home(&round);
        let id = round.world.gates.between(home, "1:40".parse().unwrap()).unwrap();
        let part = selection_part(viewer(&round), &object(GATE_MARK, &format!("{}:{home}", id.0))).unwrap();
        assert_eq!(part["title"], "Sprungtor");
        let lines: Vec<&str> = part["lines"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert!(lines.iter().any(|line| line.starts_with("Maut 2 %")), "{lines:?}");
        assert!(lines.iter().any(|line| line.contains(" · ")), "notes follow their line");
        let actions = part["actions"].as_array().unwrap();
        assert!(
            actions.iter().any(|action| action["n"] == "springen"
                && action["label"] == "Flotte hindurchschicken (600 t)"
                && action["a"] == format!("{}>{home}>600", id.0)),
            "{actions:?}"
        );
        let ordal = selection_part(viewer(&round), &object(ORDAL_MARK, "ordal")).unwrap();
        assert_eq!(ordal["title"], "Ordal");
        assert!(
            ordal["actions"]
                .as_array()
                .unwrap()
                .iter()
                .any(|action| action["n"] == "besetzen")
        );
        let stream = selection_part(viewer(&round), &object(STREAM_MARK, "1-2")).unwrap();
        assert_eq!(stream["title"], "Dunkle-Materie-Strom");
        let lines = stream["lines"].as_array().unwrap();
        assert_eq!(lines.len(), 1);
        assert!(
            lines[0]
                .as_str()
                .unwrap()
                .starts_with("Dunkle-Materie-Strom Galaxie 1–2"),
            "{lines:?}"
        );
        assert_eq!(selection_part(viewer(&round), &object(STREAM_MARK, "1-9")), None);
        assert_eq!(selection_part(viewer(&round), &object("battle", "1:1")), None);
        assert_eq!(selection_part(viewer(&round), &object(GATE_MARK, "x")), None);
        assert_eq!(selection_part(viewer(&round), &object(GATE_MARK, "999:1:1")), None);
        let mut system = object(GATE_MARK, "1:1");
        system.kind = Kind::System;
        assert_eq!(selection_part(viewer(&round), &system), None);
    }

    #[test]
    fn the_selection_of_a_gate_shows_toll_tempo_charge_and_times() {
        let round = round("tor-sprung");
        let home = home(&round);
        let id = round.world.gates.between(home, "1:40".parse().unwrap()).unwrap();
        let argument = format!("tor:{}:{home}", id.0);
        let text = shown(&round, SELECTION, Some(&argument));
        for fact in [
            "Maut 2 % der Fracht an Raumfahrergilde",
            "gewartet (92 von 100)",
            "im System langsam (1 Std je Weg)",
            "Aufladen: 10 Min für 600 t",
            "Ohne Tor ",
            ", mit Tor ",
            "Wartung: Raumfahrergilde",
            "Richtquarz",
        ] {
            assert!(text.contains(fact), "{fact}: {text}");
        }
        let value = view(viewer(&round), SELECTION, Some(&argument)).unwrap();
        assert_eq!(value["kind"], "Sprungtor");
        let pressed = buttons(&value);
        let jump = pressed.iter().find(|button| button.1 == "springen").unwrap();
        assert_eq!(jump.0, "Flotte hindurchschicken (600 t)");
        assert_eq!(
            act(&round, SELECTION, "springen", &jump.2),
            Some(Ok(Command::Gates(Order::Jump {
                player: PlayerId(1),
                gate: id,
                from: home,
                cargo: 600
            })))
        );
        assert_eq!(view(viewer(&round), SELECTION, Some("tor:999:1:1")), None);
        assert_eq!(view(viewer(&round), SELECTION, Some("tor:x")), None);
        assert_eq!(view(viewer(&round), SELECTION, Some("sys:1:1")), None);
        assert_eq!(view(viewer(&round), SELECTION, None), None);
    }

    #[test]
    fn the_selection_of_an_overdue_gate_offers_the_upkeep() {
        let mut round = round("tor-wartung");
        let home = home(&round);
        let id = round.world.gates.between(home, "1:39".parse().unwrap()).unwrap();
        let argument = format!("tor:{}:{home}", id.0);
        let text = shown(&round, SELECTION, Some(&argument));
        for fact in [
            "verschlissen (41 von 100)",
            "überfällig seit 2 T",
            "Kosten: 43.725 Adamant je Woche",
            "Torgebühr",
            "Weg der Raumfahrer",
            "länger, weil verschlissen",
        ] {
            assert!(text.contains(fact), "{fact}: {text}");
        }
        let pressed = buttons(&view(viewer(&round), SELECTION, Some(&argument)).unwrap());
        assert!(pressed.contains(&(
            "Wartung übernehmen".to_owned(),
            "warten".to_owned(),
            id.0.to_string(),
            true
        )));
        round.world.gates.gates.get_mut(&id).unwrap().warden = Some(PlayerId(1));
        round.world.gates.gates.get_mut(&id).unwrap().orderer = Some(PlayerId(2));
        let text = shown(&round, SELECTION, Some(&argument));
        assert!(text.contains("Wartung: Lea"), "{text}");
        assert!(
            text.contains("Maut 2 % der Fracht an Lea, ein Viertel an Tom"),
            "{text}"
        );
        let pressed = buttons(&view(viewer(&round), SELECTION, Some(&argument)).unwrap());
        assert!(pressed.contains(&(
            "Wartung übernehmen".to_owned(),
            "warten".to_owned(),
            id.0.to_string(),
            false
        )));
    }

    #[test]
    fn the_ordal_window_names_holder_unrest_and_who_uses_richtquarz() {
        let round = round("ordal");
        let text = shown(&round, ORDAL, None);
        for fact in [
            "Herr der Welt: niemand",
            "Unruhe der Schürfer 42 von 100 · 0 je Woche",
            "Unruhe +15",
            "Nur Raumfahrer",
            "25.000 Adamant je Einheit",
            "Ordal ist frei",
        ] {
            assert!(text.contains(fact), "{fact}: {text}");
        }
        let pressed = buttons(&view(viewer(&round), ORDAL, None).unwrap());
        assert!(pressed.contains(&("Besetzen".to_owned(), "besetzen".to_owned(), "ordal".to_owned(), true)));
        assert!(
            pressed.iter().all(|button| button.1 != "preis"),
            "only the holder names a price"
        );
        let mut held = round;
        held.world.ordal.holder = Holder::Realm(PlayerId(2));
        held.world.ordal.siege = Some(polis_core::ordal::Siege {
            player: PlayerId(1),
            ends: GameMs(1),
        });
        let text = shown(&held, ORDAL, None);
        assert!(text.contains("Herr der Welt: Tom"), "{text}");
        assert!(text.contains("Besetzen heißt belagern: 48 Std"), "{text}");
        let pressed = buttons(&view(viewer(&held), ORDAL, None).unwrap());
        assert!(pressed.contains(&("Besetzen".to_owned(), "besetzen".to_owned(), "ordal".to_owned(), false)));
        held.world.ordal.holder = Holder::Bund;
        held.world.ordal.rising = Some(GameMs(0));
        let text = shown(&held, ORDAL, None);
        assert!(text.contains("Herr der Welt: Schürferbund von Ordal"), "{text}");
        assert!(text.contains("Die Schürfer haben sich erhoben."), "{text}");
        held.world.ordal.place = None;
        assert!(shown(&held, ORDAL, None).contains("noch nicht entdeckt"));
    }

    #[test]
    fn the_holder_of_ordal_names_a_price_and_calms_the_miners() {
        let mut round = round("ordal-preis");
        let text = shown(&round, ORDAL, None);
        for fact in [
            "hält 25.000 Adamant je Einheit für gerecht",
            "Noch kein Vertrag",
            "verdienst du nichts",
            "Freien Lotsen",
            "Raumfahrergilde −2",
            "Dein Lager: 14 Richtquarz",
            "32.000: bietet 27.500",
            "40.000: bietet 27.500",
            "20.000: nimmt an",
            "Förderung üblich: 10 je Woche zu 32.000 Adamant je Einheit (Raubbau 0 %)",
            "Unruhe −20, 60.000 Adamant",
            "geht jetzt nicht",
        ] {
            assert!(text.contains(fact), "{fact}: {text}");
        }
        let pressed = buttons(&view(viewer(&round), ORDAL, None).unwrap());
        assert!(pressed.contains(&("32.000".to_owned(), "preis".to_owned(), "32000".to_owned(), true)));
        assert!(pressed.contains(&(
            "An die Freien Lotsen verkaufen".to_owned(),
            "verkaufen".to_owned(),
            "lotsen".to_owned(),
            true
        )));
        assert!(
            pressed
                .iter()
                .any(|button| button.1 == "foerdern" && button.2 == "üblich" && !button.3)
        );
        round.world.ordal.counter = Some(27_500);
        assert!(shown(&round, ORDAL, None).contains("Gegenangebot der Gilde: 27.500 Adamant je Einheit"));
        let pressed = buttons(&view(viewer(&round), ORDAL, None).unwrap());
        assert!(pressed.iter().any(|button| button.1 == "annehmen"));
        round.world.ordal.contract = Some(25_000);
        round.world.ordal.elders = true;
        let text = shown(&round, ORDAL, None);
        assert!(text.contains("Vertrag: 25.000 Adamant je Einheit"), "{text}");
        assert!(
            text.contains("Der Ältestenrat erlaubt keine harte Förderung."),
            "{text}"
        );
        let pressed = buttons(&view(viewer(&round), ORDAL, None).unwrap());
        assert!(
            pressed
                .iter()
                .any(|button| button.1 == "foerdern" && button.2 == "hart" && !button.3)
        );
        round.world.ordal.contract = None;
        round.world.ordal.counter = None;
        round.world.ordal.stock.clear();
        let pressed = buttons(&view(viewer(&round), ORDAL, None).unwrap());
        assert!(
            pressed.iter().any(|button| button.1 == "verkaufen" && !button.3),
            "too little to sell"
        );
    }

    #[test]
    fn actions_of_ordal_become_commands() {
        let round = round("ordal-preis");
        let lea = PlayerId(1);
        let ordal = |order| Some(Ok(Command::Ordal(order)));
        assert_eq!(
            act(&round, ORDAL, "besetzen", "ordal"),
            ordal(ordal::Order::Occupy { player: lea })
        );
        assert_eq!(
            act(&round, ORDAL, "foerdern", "hart"),
            ordal(ordal::Order::Mine {
                player: lea,
                pace: Pace::Hard
            })
        );
        assert!(matches!(act(&round, ORDAL, "foerdern", "wild"), Some(Err(_))));
        assert_eq!(
            act(&round, ORDAL, "preis", "32000"),
            ordal(ordal::Order::Offer {
                player: lea,
                price: 32_000
            })
        );
        assert!(matches!(act(&round, ORDAL, "preis", "viel"), Some(Err(_))));
        assert_eq!(
            act(&round, ORDAL, "annehmen", ""),
            ordal(ordal::Order::Accept { player: lea })
        );
        assert_eq!(
            act(&round, ORDAL, "verkaufen", "kaltmark"),
            ordal(ordal::Order::Sell {
                player: lea,
                buyer: Buyer::Kaltmark
            })
        );
        assert_eq!(
            act(&round, ORDAL, "verkaufen", "lotsen"),
            ordal(ordal::Order::Sell {
                player: lea,
                buyer: Buyer::Lotsen
            })
        );
        assert!(matches!(act(&round, ORDAL, "verkaufen", "niemand"), Some(Err(_))));
        assert_eq!(
            act(&round, ORDAL, "beruhigen", "aelteste"),
            ordal(ordal::Order::Calm {
                player: lea,
                means: Means::Elders
            })
        );
        assert!(matches!(act(&round, ORDAL, "beruhigen", "zauber"), Some(Err(_))));
        assert_eq!(act(&round, ORDAL, "tanzen", ""), None);
    }

    #[test]
    fn actions_of_the_gates_become_commands() {
        let round = round("tor-auftrag");
        let lea = PlayerId(1);
        let gates = |order| Some(Ok(Command::Gates(order)));
        assert_eq!(
            act(&round, GATES, "warten", "3"),
            gates(Order::TakeOver {
                player: lea,
                gate: GateId(3)
            })
        );
        assert_eq!(
            act(&round, GATES, "sperren", "3"),
            gates(Order::Lock {
                player: lea,
                gate: GateId(3),
                locked: true
            })
        );
        assert_eq!(
            act(&round, GATES, "oeffnen", "3"),
            gates(Order::Lock {
                player: lea,
                gate: GateId(3),
                locked: false
            })
        );
        assert_eq!(
            act(&round, GATES, "hacken", "3"),
            gates(Order::Hack {
                player: lea,
                gate: GateId(3)
            })
        );
        assert_eq!(
            act(&round, GATES, "neubau", "3"),
            gates(Order::Rebuild {
                player: lea,
                gate: GateId(3)
            })
        );
        assert_eq!(
            act(&round, GATES, "auftrag", "1:2>1:3"),
            gates(Order::Commission {
                player: lea,
                from: "1:2".parse().unwrap(),
                target: "1:3".parse().unwrap()
            })
        );
        assert_eq!(
            act(&round, GATES, "abfahrt", "2>3:7"),
            gates(Order::Exit {
                player: lea,
                bridge: GateId(2),
                target: "3:7".parse().unwrap()
            })
        );
        assert_eq!(
            act(&round, GATES, "warten", "x"),
            Some(Err("Dieses Tor gibt es nicht".to_owned()))
        );
        assert_eq!(
            act(&round, GATES, "auftrag", "1:2>irgendwo"),
            Some(Err("Dieses System gibt es nicht".to_owned()))
        );
        assert_eq!(
            act(&round, GATES, "springen", "3>1:2>viel"),
            Some(Err("Keine Fracht".to_owned()))
        );
    }

    #[test]
    fn the_herold_tells_everyone_and_the_holder_is_warned() {
        let mut round = round("ordal-preis");
        let moment = GameMs(0);
        for what in [
            What::Seethes,
            What::Rises,
            What::Won,
            What::Strike,
            What::StrikeEnded,
            What::Visible {
                gate: GateId(2),
                side: "1:3".parse().unwrap(),
            },
            What::Risky {
                gate: GateId(2),
                side: "1:3".parse().unwrap(),
            },
            What::Collapsed { gate: GateId(2) },
            What::Calmed,
        ] {
            round.world.gates.chronicle.push(Entry { happened: moment, what });
        }
        round.world.gates.chronicle.push(Entry {
            happened: GameMs(-700_000_000),
            what: What::Seethes,
        });
        let tom = notices(&round, PlayerId(2));
        let titles: Vec<&str> = tom.iter().map(|notice| notice.title.as_str()).collect();
        assert_eq!(
            titles,
            vec![
                "Ordal brodelt",
                "Die Schürfer von Ordal erheben sich",
                "Der Aufstand von Ordal hat gesiegt",
                "Die Raumfahrergilde streikt",
                "Der Streik der Raumfahrergilde ist vorbei",
                "Verschleiß an Tor 2 sichtbar",
                "Tor 2 wird riskant",
                "Tor 2 ist zusammengebrochen",
            ],
            "the last week only"
        );
        assert!(tom.iter().all(|notice| notice.sheet == Sheet::Universe));
        round.world.ordal.siege = Some(polis_core::ordal::Siege {
            player: PlayerId(2),
            ends: GameMs(172_800_000),
        });
        round.world.ordal.unrest = 70_000;
        round.world.ordal.rising = Some(GameMs(0));
        let lea = notices(&round, PlayerId(1));
        let siege = lea.iter().find(|notice| notice.title == "Tom belagert Ordal").unwrap();
        assert!(siege.decision && siege.urgent);
        assert_eq!(siege.deadline, Some(GameMs(172_800_000)));
        let unrest = lea
            .iter()
            .find(|notice| notice.title == "Die Schürfer von Ordal sind unruhig")
            .unwrap();
        assert!(unrest.urgent);
        assert!(
            notices(&round, PlayerId(2))
                .iter()
                .all(|notice| notice.sheet == Sheet::Universe)
        );
    }

    #[test]
    fn a_warden_hears_of_overdue_upkeep_and_all_of_a_coming_conjunction() {
        let mut round = round("tor-wartung");
        let home = home(&round);
        let id = round.world.gates.between(home, "1:39".parse().unwrap()).unwrap();
        assert_eq!(notices(&round, PlayerId(1)), Vec::new());
        round.world.gates.gates.get_mut(&id).unwrap().warden = Some(PlayerId(1));
        let lea = notices(&round, PlayerId(1));
        assert_eq!(lea[0].title, format!("Wartung von Tor {} ist überfällig", id.0));
        round.clock.frozen = Some(GameMs(4 * 86_400_000));
        let later = notices(&round, PlayerId(2));
        let drift = later.iter().find(|notice| notice.sheet == Sheet::Timeline).unwrap();
        assert!(drift.title.starts_with("Driftkonjunktion Galaxie "));
        assert_eq!(drift.deadline, Some(GameMs(864_000_000)));
        round.clock.frozen = Some(GameMs(11 * 86_400_000));
        assert!(
            notices(&round, PlayerId(2))
                .iter()
                .all(|notice| notice.sheet != Sheet::Timeline)
        );
        assert!(shown(&round, GATES, None).contains("Driftkonjunktion: Galaxie"));
    }

    #[test]
    fn every_gate_event_reads_as_a_sentence() {
        let round = round("ordal-preis");
        let lea = PlayerId(1);
        let gate = GateId(2);
        let side: SystemRef = "1:3".parse().unwrap();
        let gate_events = [
            Happening::Jumped {
                player: lea,
                gate,
                from: side,
                cargo: 600,
                toll: 12,
                lost: true,
                arrives: GameMs(0),
            },
            Happening::Helped {
                player: lea,
                gate,
                side,
                points: 10,
                price: Price {
                    adamant: 50_000,
                    psikristall: 0,
                },
            },
            Happening::TookOver { player: lea, gate },
            Happening::Commissioned {
                player: lea,
                gate,
                price: 650_000,
                quartz: 10_000,
            },
            Happening::Locked {
                player: lea,
                gate,
                locked: true,
            },
            Happening::Locked {
                player: lea,
                gate,
                locked: false,
            },
            Happening::Hacked {
                player: lea,
                gate,
                standing: 10,
                clash: true,
            },
        ];
        let sentences: Vec<String> = gate_events
            .iter()
            .map(|happening| {
                assert_eq!(actor(happening), lea);
                describe_gates(&round, happening).1
            })
            .collect();
        assert_eq!(
            sentences,
            vec![
                "Lea springt von 1:3 durch Tor 2 mit 600 t, Maut 12, Schiffe verloren",
                "Lea hilft Tor 2 an Seite 1:3 um 10 für 50.000 Adamant und 0 Psikristall",
                "Lea übernimmt die Wartung von Tor 2",
                "Lea gibt Tor 2 in Auftrag für 650.000 Adamant und 10 Richtquarz",
                "Lea sperrt Tor 2",
                "Lea öffnet Tor 2",
                "Lea hackt die Sperre von Tor 2 (Ansehen −10), Kampf mit der Gilde",
            ]
        );
    }

    #[test]
    fn every_ordal_event_reads_as_a_sentence() {
        let round = round("ordal-preis");
        let lea = PlayerId(1);
        let ordal_events = [
            Did::Occupied { player: lea },
            Did::Besieged {
                player: lea,
                ends: GameMs(0),
            },
            Did::Paced {
                player: lea,
                pace: Pace::Gentle,
            },
            Did::Offered {
                player: lea,
                price: 32_000,
                answer: Answer::Countered(27_500),
            },
            Did::Offered {
                player: lea,
                price: 20_000,
                answer: Answer::Accepted,
            },
            Did::Offered {
                player: lea,
                price: 90_000,
                answer: Answer::Refused,
            },
            Did::Sold {
                player: lea,
                buyer: Buyer::Lotsen,
                units: 10,
                price: 23_750,
                standing: 2,
            },
            Did::Sold {
                player: lea,
                buyer: Buyer::Kaltmark,
                units: 10,
                price: 40_000,
                standing: 4,
            },
            Did::Calmed {
                player: lea,
                means: Means::Garrison,
                change: -20,
                price: Price {
                    adamant: 60_000,
                    psikristall: 0,
                },
            },
        ];
        let sentences: Vec<String> = ordal_events
            .iter()
            .map(|happening| {
                assert_eq!(ordal_actor(happening), lea);
                describe_ordal(&round, happening).1
            })
            .collect();
        assert_eq!(
            sentences,
            vec![
                "Lea besetzt Ordal",
                "Lea belagert Ordal",
                "Lea fördert auf Ordal sanft",
                "Lea bietet Richtquarz zu 32.000 an: Gegenangebot 27.500",
                "Lea bietet Richtquarz zu 20.000 an: Vertrag",
                "Lea bietet Richtquarz zu 90.000 an: abgelehnt",
                "Lea verkauft 10 Richtquarz zu 23.750 an die Freien Lotsen",
                "Lea verkauft 10 Richtquarz zu 40.000 an Kaltmark",
                "Lea beruhigt die Schürfer (garnison): Unruhe −20",
            ]
        );
        let event = polis_core::Event {
            seq: 9,
            happened: GameMs(0),
            settings_version: 0,
            kind: EventKind::Ordal(Did::Occupied { player: lea }),
        };
        assert_eq!(
            crate::game::describe(&round, &event),
            ("Ordal", "Lea besetzt Ordal".to_owned())
        );
    }

    #[test]
    fn a_realm_without_a_capital_sees_no_gates_near() {
        let mut round = round("tor-auftrag");
        round.world.players.get_mut(&PlayerId(1)).unwrap().capital = None;
        let text = shown(&round, GATES, None);
        assert!(text.contains("In deiner Nähe steht kein Tor"), "{text}");
    }
}
