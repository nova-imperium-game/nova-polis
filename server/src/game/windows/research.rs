//! The windows of research and Astronomie, the Kommandozentrale, the tour
//! through the stages and the notices of the universe
//! (okf/features/research-astronomy.md). The texts are German and carry what
//! the player needs for the decision; the frontend only draws them.

use polis_core::research::{
    self, Group, Happened, Order, Project, STAGES, Studies, Swarm, TREE, Tech, astronomy_stage, deepest, sky::Bonds,
};
use polis_core::universe::{Price, SystemRef};
use polis_core::{Command, GameMs, Param, PlayerId, Settings, World};
use serde_json::{Value, json};

use super::universe::{Button, Line, Section, grouped};
use super::{Action, Viewer};
use crate::game::Round;
use crate::game::notices::{Notice, Sheet, largest_unit, left_label};

/// The window keys of research.
pub const KEYS: &[&str] = &["research", "astro", "cmd", "rundgang"];

/// Start a research of the tree (`data-a` = its code).
pub const RESEARCH: &str = "erforschen";
/// Make a research the goal (`data-a` = its code).
pub const GOAL: &str = "ziel";
/// Put a research on the list after the goal (`data-a` = its code).
pub const QUEUE: &str = "vormerken";
/// Empty the research list.
pub const QUEUE_CLEAR: &str = "liste-leeren";
/// Start the next level of Astronomie (`data-a` = the level).
pub const ASTRONOMY: &str = "astro-erforschen";
/// Build the next level of the swarm.
pub const SWARM: &str = "dyson-bauen";
/// Release the swarm to a group or take it back (`data-a` = `gilde`, `freunde`).
pub const SHARE: &str = "beliefern";
/// The shell's action that opens a window.
const OPEN: &str = "open";
/// The button of the next good step; the shell opens its window.
const NEXT_STEP: &str = "nextstep";

/// ‰ in one per cent: a unit, not a number of the game.
const PERMILLE_PER_PERCENT: i64 = 10;

pub(crate) fn percent(permille: i64) -> i64 {
    permille / PERMILLE_PER_PERCENT
}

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

fn price_text(price: Price) -> String {
    format!(
        "{} Adamant · {} Psikristall",
        grouped(price.adamant),
        grouped(price.psikristall)
    )
}

/// What a viewer reads: the world now, its numbers and the realm.
struct Desk {
    world: std::sync::Arc<World>,
    settings: Settings,
    moment: GameMs,
    seat: PlayerId,
    studies: Studies,
    round_number: i64,
}

impl Desk {
    fn open(round: &Round, seat: PlayerId) -> Self {
        let world = round.world_now();
        let studies = world.research.studies_of(seat);
        Self {
            studies,
            world,
            settings: round.settings.clone(),
            moment: round.game_time(),
            seat,
            round_number: round.number,
        }
    }

    fn capital_pays(&self, price: Price) -> bool {
        self.world
            .players
            .get(&self.seat)
            .and_then(|player| player.capital)
            .and_then(|capital| self.world.universe.planets.get(&capital))
            .is_some_and(|planet| planet.affords(price))
    }

    fn capital_name(&self) -> String {
        self.world
            .players
            .get(&self.seat)
            .and_then(|player| player.capital)
            .and_then(|capital| self.world.universe.planets.get(&capital))
            .map_or_else(|| "deiner Hauptwelt".to_owned(), |planet| planet.name.clone())
    }

    fn running_line(&self) -> Option<Line> {
        self.studies.running.map(|running| {
            let auto = if running.auto {
                " · vom Sternennetz gestartet"
            } else {
                ""
            };
            noted(
                format!("Läuft gerade: {}", running.project.label()),
                format!("fertig {}{auto}", left_label(running.finishes.0 - self.moment.0)),
            )
        })
    }

    /// Why the goal does not go on by itself (§57): what is missing, or the
    /// rule against it.
    fn wait_line(&self) -> Option<Line> {
        let wait = self.studies.waits.as_ref()?;
        let what = if let Some(reason) = &wait.blocked {
            reason.clone()
        } else {
            let mut missing = Vec::new();
            if wait.missing.adamant > 0 {
                missing.push(format!("{} Adamant", grouped(wait.missing.adamant)));
            }
            if wait.missing.psikristall > 0 {
                missing.push(format!("{} Psikristall", grouped(wait.missing.psikristall)));
            }
            format!("es fehlen {}", missing.join(" und "))
        };
        Some(noted(
            format!("Ziel wartet: {}, {what}", wait.tech.name()),
            "Das Sternennetz startet nichts, was es nicht bezahlen kann. Starte den Schritt von Hand.",
        ))
    }

    fn cost_note(&self, price: Price, duration: i64, paced: bool) -> String {
        // An astronomer who works less makes research last longer (§87); the
        // swarm is no research and keeps its time.
        let pace = if paced {
            polis_core::politics::research_pace(&self.world, &self.settings, self.moment, self.seat)
        } else {
            polis_core::universe::PER_MILLE
        };
        let slower = pace - polis_core::universe::PER_MILLE;
        let hint = if slower > 0 {
            format!(" (+{} % Astronomin)", slower / 10)
        } else {
            String::new()
        };
        format!(
            "Kosten: {} aus {} · Dauer {}{hint}",
            price_text(price),
            self.capital_name(),
            largest_unit(duration.saturating_mul(pace) / polis_core::universe::PER_MILLE)
        )
    }

    fn can_start(&self, price: Price) -> bool {
        self.studies.running.is_none() && self.capital_pays(price)
    }

    /// The window „Forschung“: the bar with the goal and its next step, then
    /// the tree (section 67).
    fn research(&self) -> Vec<Section> {
        let research = &self.world.research;
        let mut head_lines = Vec::new();
        head_lines.extend(self.running_line());
        head_lines.extend(self.wait_line());
        match self.studies.goal.filter(|goal| !self.studies.knows(*goal)) {
            Some(goal) => {
                let path = research.path(self.seat, goal);
                head_lines.push(noted(
                    format!("Ziel: {} · noch {} Schritte", goal.name(), path.len()),
                    goal.node().opens,
                ));
                let next = path
                    .iter()
                    .copied()
                    .filter(|tech| {
                        self.studies
                            .running
                            .is_none_or(|running| running.project != Project::Tech(*tech))
                    })
                    .find(|tech| research.ready(&self.world.universe, self.seat, *tech).is_ok());
                if let Some(next) = next {
                    let price = next.price(&self.settings, self.moment);
                    head_lines.push(Line {
                        text: format!("Nächster Schritt: {}", next.name()),
                        note: Some(self.cost_note(price, next.duration(&self.settings, self.moment), true)),
                        warn: !self.capital_pays(price),
                        buttons: vec![button(
                            "Nächsten Schritt erforschen",
                            RESEARCH,
                            next.code(),
                            self.can_start(price),
                        )],
                    });
                } else {
                    head_lines.push(line("Nächster Schritt: wartet, bis die laufende Forschung fertig ist."));
                }
            }
            None => head_lines.push(line(
                "Kein Ziel. Klicke eine Forschung an: was bereit ist, startet; alles andere wird dein Ziel.",
            )),
        }
        if !self.studies.list.is_empty() {
            let names: Vec<&str> = self.studies.list.iter().map(|tech| tech.name()).collect();
            head_lines.push(Line {
                text: format!("Danach: {}", names.join(", ")),
                buttons: vec![button("Liste leeren", QUEUE_CLEAR, "", true)],
                ..Line::default()
            });
        }
        let can_plan = self.studies.knows(Tech::StarNet);
        let tree = TREE
            .iter()
            .map(|node| {
                let tech = node.tech;
                let price = tech.price(&self.settings, self.moment);
                let ready = research.ready(&self.world.universe, self.seat, tech);
                let running = self
                    .studies
                    .running
                    .is_some_and(|running| running.project == Project::Tech(tech));
                let (state, mut buttons) = if self.studies.knows(tech) {
                    ("erforscht".to_owned(), Vec::new())
                } else if running {
                    ("läuft".to_owned(), Vec::new())
                } else if ready.is_ok() {
                    (
                        "bereit".to_owned(),
                        vec![button("Erforschen", RESEARCH, tech.code(), self.can_start(price))],
                    )
                } else {
                    (
                        ready.err().map_or_else(String::new, |reason| reason.to_string()),
                        vec![button("Als Ziel", GOAL, tech.code(), true)],
                    )
                };
                let plannable = can_plan
                    && !running
                    && !self.studies.knows(tech)
                    && self.studies.goal != Some(tech)
                    && !self.studies.list.contains(&tech);
                if plannable {
                    buttons.push(button("Vormerken", QUEUE, tech.code(), true));
                }
                Line {
                    text: format!("{} ({}) · {state}", node.name, node.kind.label()),
                    note: Some(format!(
                        "{} {}",
                        node.opens,
                        self.cost_note(price, tech.duration(&self.settings, self.moment), true)
                    )),
                    warn: false,
                    buttons,
                }
            })
            .collect();
        vec![section("FORSCHUNG", head_lines), section("BAUM", tree)]
    }

    /// The window „Astronomie“: the horizon, the ladder, the swarm and the
    /// astrophages.
    fn astro(&self) -> Vec<Section> {
        let level = self.studies.astronomy;
        let here = astronomy_stage(&self.settings, self.moment, level);
        let mut head = vec![noted(
            format!("Astronomie Stufe {level}: {}", here.map_or("", |stage| stage.name)),
            format!("Du siehst: {}", here.map_or("", |stage| stage.reveals)),
        )];
        head.extend(self.running_line());
        let ladder = (1..=deepest())
            .filter_map(|step| astronomy_stage(&self.settings, self.moment, step))
            .map(|stage| {
                let next = stage.level == level + 1;
                let state = if stage.level <= level {
                    "erforscht"
                } else if next {
                    "als Nächstes"
                } else {
                    "später"
                };
                let mut note = format!("{} {}", stage.reveals, stage.brings);
                if next {
                    note = format!("{note} {}", self.cost_note(stage.price, stage.duration_ms, true));
                }
                Line {
                    text: format!("{}. {} · {state}", stage.level, stage.name),
                    note: Some(note),
                    warn: false,
                    buttons: if next {
                        vec![button(
                            "Erforschen",
                            ASTRONOMY,
                            stage.level.to_string(),
                            self.can_start(stage.price),
                        )]
                    } else {
                        Vec::new()
                    },
                }
            })
            .collect();
        vec![
            section("HORIZONT", head),
            section("STUFEN", ladder),
            section("DYSON-SPHÄRE", self.swarm()),
            section("EREIGNIS", self.blight()),
        ]
    }

    fn swarm(&self) -> Vec<Line> {
        if self.studies.astronomy < deepest() {
            return vec![noted(
                "Noch unbekannt",
                format!(
                    "Im Tiefen Raum (Astronomie {}) gibt es Sterne, die nicht mehr leuchten. Wer sie gesehen hat, kann sie nachbauen.",
                    deepest()
                ),
            )];
        }
        if !self.studies.knows(Tech::DysonSwarm) {
            return vec![Line {
                text: "Du hast sie gesehen".to_owned(),
                note: Some("Im Tiefen Raum sind Sterne von Schalen umschlossen. Erforsche den Dyson-Schwarm, dann baust du ihn um deine eigene Sonne.".to_owned()),
                warn: false,
                buttons: vec![button("Forschung öffnen", OPEN, "research", true)],
            }];
        }
        let Some(capital) = self.world.players.get(&self.seat).and_then(|player| player.capital) else {
            return Vec::new();
        };
        let system = capital.system_ref();
        let swarm = self
            .world
            .research
            .swarms
            .get(&system)
            .copied()
            .unwrap_or_else(|| Swarm::new(self.seat));
        if swarm.owner != self.seat {
            return vec![line(format!(
                "Um deine Sonne steht schon das Monument von {}. Es kann nur ein Monument geben.",
                self.name_of(swarm.owner)
            ))];
        }
        let levels = self.settings.value(Param::DysonLevels, self.moment);
        let gain = percent(self.settings.value(Param::DysonEnergyPermille, self.moment));
        let shadow = percent(self.settings.value(Param::DysonShadowPermille, self.moment));
        let mut lines = vec![noted(
            format!("Dyson-Schwarm um deine Sonne: Stufe {} von {levels}", swarm.level),
            format!(
                "Jede Stufe: +{gain} % Energie auf allen deinen Welten im System. Dafür wird die Sonne für alle anderen im System dunkler: Mitspieler im selben System verlieren Solarenergie ({shadow} % je Stufe), außer du gibst ihnen Anteile am Schwarm."
            ),
        )];
        let next = swarm.level + 1;
        if let Some(finishes) = swarm.building {
            lines.push(line(format!(
                "Stufe {next} im Bau, fertig {}",
                left_label(finishes.0 - self.moment.0)
            )));
        } else if next <= levels {
            let price = Swarm::price(&self.settings, self.moment, next);
            lines.push(Line {
                text: format!("Stufe {next} bauen"),
                note: Some(self.cost_note(price, Swarm::duration(&self.settings, self.moment, next), false)),
                warn: !self.capital_pays(price),
                buttons: vec![button("Stufe bauen", SWARM, "", self.capital_pays(price))],
            });
        } else {
            lines.push(line("Die Sphäre ist geschlossen."));
        }
        if swarm.level > 0 {
            lines.extend(self.flows(system, swarm));
        }
        lines
    }

    fn flows(&self, system: SystemRef, swarm: Swarm) -> Vec<Line> {
        let bonds = Bonds::within(&self.world, self.moment);
        let (fed, dark): (Vec<_>, Vec<_>) = self
            .world
            .universe
            .planets
            .iter()
            .filter(|(place, planet)| place.system_ref() == system && planet.owner.is_some())
            .partition(|(_, planet)| planet.owner.is_some_and(|owner| swarm.feeds(system, owner, &bonds)));
        let label = |planet: &polis_core::Planet| match planet.owner {
            Some(owner) if owner == self.seat => format!("{} (du)", planet.name),
            Some(owner) => format!("{} ({})", planet.name, self.name_of(owner)),
            None => planet.name.clone(),
        };
        let shadow = percent(
            self.settings
                .value(Param::DysonShadowPermille, self.moment)
                .saturating_mul(swarm.level),
        );
        let mut receivers = format!(
            "Empfänger: {}.",
            fed.iter()
                .map(|(_, planet)| label(planet))
                .collect::<Vec<_>>()
                .join(", ")
        );
        if !dark.is_empty() {
            receivers = format!(
                "{receivers} Im Schatten, −{shadow} % Solarenergie: {}.",
                dark.iter()
                    .map(|(_, planet)| label(planet))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
        let state = |group: Group| {
            if swarm.shares(group) {
                "beliefert"
            } else {
                "im Schatten"
            }
        };
        vec![
            Line {
                text: "Wohin fließt die Energie?".to_owned(),
                note: Some(format!(
                    "Deine Welten im System bekommen sie immer. Gilde: {}, Freunde: {}. Wer sie nicht bekommt, steht im Schatten des Schwarms und verliert Solarenergie.",
                    state(Group::Guild),
                    state(Group::Friends)
                )),
                warn: false,
                buttons: vec![
                    button("Gilde beliefern", SHARE, Group::Guild.code(), true),
                    button("Freunde beliefern", SHARE, Group::Friends.code(), true),
                ],
            },
            Line {
                text: format!(
                    "Anteile verkaufen: {}",
                    if swarm.shares(Group::Sale) {
                        "angeboten"
                    } else {
                        "nicht angeboten"
                    }
                ),
                note: Some(format!(
                    "Wer eine Welt im System hat, kauft die Energie für {} und zahlt dir {} Adamant.",
                    largest_unit(self.settings.value(Param::DysonShareMs, self.moment)),
                    grouped(swarm.share_price(&self.settings, self.moment).adamant)
                )),
                warn: false,
                buttons: vec![button("Anteile anbieten", SHARE, Group::Sale.code(), true)],
            },
            line(receivers),
            line("Einzigartig: Um diese Sonne kann es nur ein Monument geben. Wer das System erobert, erobert es mit."),
        ]
    }

    fn blight(&self) -> Vec<Line> {
        let eaten = self.world.research.eaten_worlds(&self.world.universe, self.seat);
        let loss = percent(self.settings.value(Param::AstrophageEnergyLossPermille, self.moment));
        if eaten.is_empty() {
            return vec![noted(
                "Astrophagen",
                "Mikroben, die Sternenlicht fressen, befallen in der späten Runde eine Sonne. Sie wird dunkler, betroffen sind alle Welten des Systems.",
            )];
        }
        vec![Line {
            text: "Deine Sonne ist befallen".to_owned(),
            note: Some(format!(
                "Solarenergie im System −{loss} %. Das Gegenmittel endet den Befall: erforschen oder per Mission suchen."
            )),
            warn: true,
            buttons: vec![
                button("Forschung öffnen", OPEN, "research", true),
                button("Missionen öffnen", OPEN, "missionen", true),
            ],
        }]
    }

    fn name_of(&self, seat: PlayerId) -> String {
        self.world
            .players
            .get(&seat)
            .map_or_else(|| format!("Spieler {}", seat.0), |player| player.name.clone())
    }

    fn stage_index(&self) -> usize {
        research::stage(&self.world, self.seat, &self.settings, self.moment)
    }

    /// The Kommandozentrale: where the round stands and the next good step.
    fn command(&self) -> Vec<Section> {
        let ruleset = if self.settings.value(Param::RoundRuleset, self.moment) == 0 {
            "Klassisch"
        } else {
            "Modern"
        };
        let index = self.stage_index();
        let stage = STAGES[index];
        let round = vec![
            line(format!("Runde {} · Regelsatz {ruleset}", self.round_number)),
            Line {
                text: format!("{} · {}", stardate(&self.settings, self.moment), stage.epoch.label()),
                note: Some(format!(
                    "Stadium {} von {}: {}. {}",
                    index + 1,
                    STAGES.len(),
                    stage.name,
                    stage.new
                )),
                warn: false,
                buttons: vec![button("Rundgang", OPEN, "rundgang", true)],
            },
        ];
        let step = research::guide(&self.world, self.seat, &self.settings, self.moment).map_or_else(
            || line("Dein Reich steht auf eigenen Füßen. Was dich braucht, zeigt das Band."),
            |step| Line {
                text: step.what,
                note: Some(step.reason.to_owned()),
                warn: false,
                buttons: vec![button("Öffnen", NEXT_STEP, step.window, true)],
            },
        );
        let mut study = Vec::new();
        study.extend(self.running_line());
        if let Some(goal) = self.studies.goal {
            study.push(line(format!("Ziel: {}", goal.name())));
        }
        study.push(Line {
            text: format!("Astronomie Stufe {}", self.studies.astronomy),
            buttons: vec![
                button("Forschung öffnen", OPEN, "research", true),
                button("Astronomie öffnen", OPEN, "astro", true),
            ],
            ..Line::default()
        });
        vec![
            section("RUNDE", round),
            section("NÄCHSTER GUTER SCHRITT", vec![step]),
            section("FORSCHUNG", study),
        ]
    }

    /// The tour: the twelve stages of a round, and where the realm stands.
    fn tour(&self) -> Vec<Section> {
        let here = self.stage_index();
        let lines = STAGES
            .iter()
            .enumerate()
            .map(|(index, stage)| {
                let mark = if index == here { " · du bist hier" } else { "" };
                noted(
                    format!("{}. {} · {}{mark}", index + 1, stage.name, stage.epoch.label()),
                    stage.new,
                )
            })
            .collect();
        vec![section("ZWÖLF STADIEN EINER RUNDE", lines)]
    }
}

/// „Sternzeit 1.000,0“.
#[must_use]
pub fn stardate(settings: &Settings, moment: GameMs) -> String {
    let tenths = research::stardate_tenths(settings, moment);
    format!(
        "Sternzeit {},{}",
        grouped(tenths / PERMILLE_PER_PERCENT),
        tenths % PERMILLE_PER_PERCENT
    )
}

/// What a window of research shows.
#[must_use]
pub fn view(viewer: Viewer<'_>, window_key: &str, _argument: Option<&str>) -> Option<Value> {
    let desk = Desk::open(viewer.round, viewer.seat);
    let (title, sections) = match window_key {
        "research" => ("Forschung", desk.research()),
        "astro" => ("Astronomie", desk.astro()),
        "cmd" => ("Kommandozentrale", desk.command()),
        "rundgang" => ("Rundgang durch eine Runde", desk.tour()),
        _ => return None,
    };
    Some(json!({ "title": title, "sections": sections }))
}

/// The command of an action in a window of research.
#[must_use]
pub fn action(viewer: Viewer<'_>, action: Action<'_>) -> Option<Result<Command, String>> {
    let player = viewer.seat;
    let tech = || Tech::from_code(action.argument).ok_or_else(|| format!("Unbekannte Forschung: {}", action.argument));
    let order = match action.name {
        RESEARCH => tech().map(|tech| Order::Start {
            player,
            project: Project::Tech(tech),
        }),
        GOAL => tech().map(|tech| Order::Goal {
            player,
            tech: Some(tech),
        }),
        QUEUE => tech().map(|tech| Order::Queue {
            player,
            tech: Some(tech),
        }),
        QUEUE_CLEAR => Ok(Order::Queue { player, tech: None }),
        ASTRONOMY => action
            .argument
            .parse()
            .map(|level| Order::Start {
                player,
                project: Project::Astronomy(level),
            })
            .map_err(|_| format!("Unbekannte Stufe: {}", action.argument)),
        SWARM => Ok(Order::RaiseSwarm { player }),
        SHARE => Group::from_code(action.argument)
            .map(|group| {
                let world = viewer.round.world_now();
                let released = !world
                    .research
                    .swarms
                    .values()
                    .any(|swarm| swarm.owner == player && swarm.shares(group));
                Order::Share {
                    player,
                    group,
                    released,
                }
            })
            .ok_or_else(|| format!("Unbekannte Gruppe: {}", action.argument)),
        _ => return None,
    };
    Some(order.map(Command::Research))
}

/// The name of a star as a player knows it: after an own world there
/// („Aurelias Stern“), else after any world there, else its place.
fn star_name(world: &World, seat: PlayerId, system: SystemRef) -> String {
    let mut there = world
        .universe
        .planets
        .iter()
        .filter(|(place, planet)| place.system_ref() == system && planet.owner.is_some());
    let capital = world.players.get(&seat).and_then(|player| player.capital);
    let home = there.clone().find(|(place, _)| Some(**place) == capital);
    let owned = there.clone().find(|(_, planet)| planet.owner == Some(seat));
    home.or(owned).or_else(|| there.next()).map_or_else(
        || format!("der Stern bei {system}"),
        |(_, planet)| format!("{}s Stern", planet.name),
    )
}

/// The notices of research: the next good step of a new realm, and in the
/// sheet „Universum“ the astrophages and the swarms the player knows.
#[must_use]
pub fn notices(round: &Round, seat: PlayerId) -> Vec<Notice> {
    let desk = Desk::open(round, seat);
    let world = &desk.world;
    let mut found = Vec::new();
    if let Some(step) = research::guide(world, seat, &desk.settings, desk.moment) {
        found.push(Notice {
            key: format!("schritt:{}", step.window),
            title: format!("Erster Schritt: {}", step.what),
            stake: step.reason.to_owned(),
            window: Some(step.window),
            category: Some("Erste Schritte".to_owned()),
            ..Notice::default()
        });
    }
    let loss = percent(desk.settings.value(Param::AstrophageEnergyLossPermille, desk.moment));
    for (system, blight) in &world.research.blights {
        if !world.universe.knows(seat, *system) {
            continue;
        }
        let star = star_name(world, seat, *system);
        let mine: Vec<String> = world
            .universe
            .worlds_of(seat)
            .filter(|(place, _)| place.system_ref() == *system)
            .map(|(_, planet)| planet.name.clone())
            .collect();
        let stake = if mine.is_empty() {
            "Die Welten dort verlieren Ertrag; der Befall kann überspringen.".to_owned()
        } else {
            format!("Deine Welten dort verlieren Ertrag: {}.", mine.join(", "))
        };
        found.push(Notice {
            key: format!("astrophagen:{system}"),
            sheet: Sheet::Universe,
            title: format!("Astrophagen verdunkeln {star}"),
            stake,
            happened: Some(blight.since),
            window: Some("missionen".to_owned()),
            category: Some("Sterne".to_owned()),
            details: vec![
                format!(
                    "Ursache: ein Befall von Mikroben frisst das Licht der Sonne, seit {}.",
                    largest_unit(desk.moment.0 - blight.since.0)
                ),
                format!("Energie: −{loss} % Solarenergie für jede Welt im System."),
                "Was du tun kannst: das Gegenmittel erforschen oder per Mission suchen, gemeinsam mit den anderen im System.".to_owned(),
            ],
            button: Some("Missionen öffnen".to_owned()),
            ..Notice::default()
        });
    }
    let gain = desk.settings.value(Param::DysonEnergyPermille, desk.moment);
    let shadow = desk.settings.value(Param::DysonShadowPermille, desk.moment);
    let bonds = Bonds::within(world, desk.moment);
    for (system, swarm) in &world.research.swarms {
        if swarm.level == 0 || !world.universe.knows(seat, *system) {
            continue;
        }
        let mine = world
            .universe
            .worlds_of(seat)
            .any(|(place, _)| place.system_ref() == *system);
        let meaning = if swarm.feeds(*system, seat, &bonds) && mine {
            format!(
                "Deine Welten dort bekommen +{} % Energie.",
                percent(gain.saturating_mul(swarm.level))
            )
        } else if mine {
            format!(
                "Deine Welten dort stehen im Schatten: −{} % Solarenergie.",
                percent(shadow.saturating_mul(swarm.level))
            )
        } else {
            "Ein Monument: um diese Sonne kann kein zweites stehen.".to_owned()
        };
        found.push(Notice {
            key: format!("dyson:{system}"),
            sheet: Sheet::Universe,
            title: format!(
                "Dyson-Schwarm um {} von {}: Stufe {}",
                star_name(world, seat, *system),
                desk.name_of(swarm.owner),
                swarm.level
            ),
            stake: meaning,
            window: Some("astro".to_owned()),
            category: Some("Monumente".to_owned()),
            ..Notice::default()
        });
    }
    found
}

/// The log line of an event of research.
#[must_use]
pub fn describe(round: &Round, happened: &Happened) -> (&'static str, String) {
    let actor = round.name_of(happened.player());
    match happened {
        Happened::Started { project, price, .. } => (
            "Forschung",
            format!("{actor} beginnt {} für {}", project.label(), price_text(*price)),
        ),
        Happened::GoalSet { tech, .. } => (
            "Forschung",
            tech.map_or_else(
                || format!("{actor} löscht das Forschungsziel"),
                |tech| format!("{actor} setzt das Forschungsziel {}", tech.name()),
            ),
        ),
        Happened::Queued { tech, .. } => (
            "Forschung",
            tech.map_or_else(
                || format!("{actor} leert die Forschungsliste"),
                |tech| format!("{actor} merkt {} vor", tech.name()),
            ),
        ),
        Happened::SwarmRaising {
            system, level, price, ..
        } => (
            "Monument",
            format!(
                "{actor} baut den Dyson-Schwarm bei {system} auf Stufe {level} für {}",
                price_text(*price)
            ),
        ),
        Happened::Shared { group, released, .. } => (
            "Monument",
            format!(
                "{actor} {} die Energie des Dyson-Schwarms für {}",
                if *released { "gibt" } else { "sperrt" },
                match group {
                    Group::Guild => "die Gilde",
                    Group::Friends => "die Freunde",
                    Group::Sale => "den Verkauf",
                }
            ),
        ),
        Happened::Bought {
            system, owner, price, ..
        } => (
            "Monument",
            format!(
                "{actor} kauft einen Anteil am Dyson-Schwarm bei {system} von {} für {}",
                round.name_of(*owner),
                price_text(*price)
            ),
        ),
    }
}

#[cfg(test)]
mod tests {
    use polis_core::universe::{Good, PER_MILLE};
    use polis_core::{EventKind, Place};

    use super::*;
    use crate::game::seeds::research::tests::round_of;

    fn shown(round: &Round, seat: PlayerId, window_key: &str) -> String {
        view(Viewer { round, seat }, window_key, None).unwrap().to_string()
    }

    fn pressed(round: &Round, name: &str, argument: &str) -> Option<Result<Command, String>> {
        action(
            Viewer {
                round,
                seat: PlayerId(1),
            },
            Action {
                window: "research",
                name,
                argument,
            },
        )
    }

    fn play(round: &mut Round, name: &str, argument: &str) -> String {
        let command = pressed(round, name, argument).unwrap().unwrap();
        let events = round
            .world
            .apply(&round.settings.clone(), round.game_time(), &command)
            .unwrap();
        let event = events.last().unwrap();
        assert!(matches!(event.kind, EventKind::Research(_)));
        let (kind, text) = crate::game::describe(round, event);
        format!("{kind}: {text}")
    }

    fn capital(round: &Round) -> Place {
        round.world.players[&PlayerId(1)].capital.unwrap()
    }

    fn titles(round: &Round, seat: PlayerId) -> Vec<String> {
        notices(round, seat).into_iter().map(|notice| notice.title).collect()
    }

    #[test]
    fn every_window_opens_in_every_scenario() {
        for scenario in crate::game::seeds::research::SCENARIOS {
            let round = round_of(scenario);
            for key in KEYS {
                assert!(shown(&round, PlayerId(1), key).contains("sections"), "{scenario} {key}");
            }
            assert!(
                view(
                    Viewer {
                        round: &round,
                        seat: PlayerId(1)
                    },
                    "boerse",
                    None
                )
                .is_none()
            );
        }
    }

    #[test]
    fn the_goal_shows_its_next_step_and_waits_while_one_runs() {
        let mut round = round_of("forschung");
        let text = shown(&round, PlayerId(1), "research");
        assert!(text.contains("Ziel: "), "{text}");
        assert!(text.contains("Nächster Schritt: "), "{text}");
        assert!(text.contains("erforscht"), "{text}");
        assert!(text.contains("Als Ziel"), "{text}");
        let planet = round.world.universe.planets.get_mut(&capital(&round)).unwrap();
        planet.stock.insert(Good::Adamant, i64::MAX / 4);
        planet.stock.insert(Good::Psikristall, i64::MAX / 4);
        let started = play(&mut round, RESEARCH, "warp-theorie");
        assert!(started.starts_with("Forschung: Lea beginnt"), "{started}");
        let text = shown(&round, PlayerId(1), "research");
        assert!(text.contains("Läuft gerade"), "{text}");
        assert!(text.contains("läuft"), "{text}");
        assert!(text.contains("wartet, bis die laufende Forschung fertig ist"), "{text}");
        assert!(shown(&round, PlayerId(1), "cmd").contains("Ziel: "));
        let goal = play(&mut round, GOAL, "dyson");
        assert!(goal.contains("setzt das Forschungsziel"), "{goal}");
    }

    #[test]
    fn without_a_goal_the_window_says_how_to_choose_one() {
        let round = round_of("erster-schritt");
        let text = shown(&round, PlayerId(1), "research");
        assert!(text.contains("Kein Ziel"), "{text}");
        assert!(text.contains("bereit"), "{text}");
        let command = shown(&round, PlayerId(1), "cmd");
        assert!(command.contains("Regelsatz Klassisch"), "{command}");
        assert!(command.contains("Sternzeit"), "{command}");
        let tour = shown(&round, PlayerId(1), "rundgang");
        assert!(tour.contains("du bist hier"), "{tour}");
        assert!(
            titles(&round, PlayerId(1))
                .iter()
                .any(|title| title.starts_with("Erster Schritt"))
        );
    }

    #[test]
    fn a_grown_realm_has_no_next_step() {
        let round = round_of("astronomie");
        let command = shown(&round, PlayerId(1), "cmd");
        assert!(command.contains("auf eigenen Füßen"), "{command}");
    }

    #[test]
    fn the_ladder_marks_what_is_done_next_and_later() {
        let mut round = round_of("forschung");
        let text = shown(&round, PlayerId(1), "astro");
        for state in ["erforscht", "als Nächstes", "später", "Noch unbekannt", "Astrophagen"] {
            assert!(text.contains(state), "{state}: {text}");
        }
        let planet = round.world.universe.planets.get_mut(&capital(&round)).unwrap();
        planet.stock.insert(Good::Adamant, i64::MAX / 4);
        planet.stock.insert(Good::Psikristall, i64::MAX / 4);
        let started = play(&mut round, ASTRONOMY, "3");
        assert!(started.contains("beginnt"), "{started}");
        assert!(shown(&round, PlayerId(1), "astro").contains("Läuft gerade"));
    }

    #[test]
    fn who_saw_the_deep_space_learns_of_the_swarm() {
        let mut round = round_of("forschung");
        round.world.research.realms.get_mut(&PlayerId(1)).unwrap().astronomy = research::deepest();
        let text = shown(&round, PlayerId(1), "astro");
        assert!(text.contains("Du hast sie gesehen"), "{text}");
    }

    #[test]
    fn the_swarm_is_raised_shared_and_closed() {
        let mut round = round_of("astronomie");
        let text = shown(&round, PlayerId(1), "astro");
        assert!(text.contains("Stufe 2 bauen"), "{text}");
        assert!(text.contains("Wohin fließt die Energie?"), "{text}");
        assert!(text.contains("(du)"), "{text}");
        let raised = play(&mut round, SWARM, "");
        assert!(raised.starts_with("Monument: Lea baut den Dyson-Schwarm"), "{raised}");
        assert!(shown(&round, PlayerId(1), "astro").contains("im Bau"));
        let given = play(&mut round, SHARE, "gilde");
        assert!(
            given.contains("gibt die Energie des Dyson-Schwarms für die Gilde"),
            "{given}"
        );
        assert!(shown(&round, PlayerId(1), "astro").contains("Gilde: beliefert"));
        let taken = play(&mut round, SHARE, "gilde");
        assert!(taken.contains("sperrt"), "{taken}");
        let friends = play(&mut round, SHARE, "freunde");
        assert!(friends.contains("die Freunde"), "{friends}");
        let system = capital(&round).system_ref();
        let levels = round.settings.value(Param::DysonLevels, GameMs(0));
        let swarm = round.world.research.swarms.get_mut(&system).unwrap();
        swarm.building = None;
        swarm.level = levels;
        assert!(shown(&round, PlayerId(1), "astro").contains("Die Sphäre ist geschlossen"));
        swarm_of_other(&mut round);
    }

    fn swarm_of_other(round: &mut Round) {
        let system = capital(round).system_ref();
        round.world.research.swarms.get_mut(&system).unwrap().owner = PlayerId(2);
        let text = shown(round, PlayerId(1), "astro");
        assert!(
            text.contains("Um deine Sonne steht schon das Monument von Spieler 2"),
            "{text}"
        );
    }

    #[test]
    fn the_neighbour_sees_the_shadow() {
        let round = round_of("dyson-freigabe");
        let text = shown(&round, PlayerId(1), "astro");
        assert!(text.contains("Im Schatten"), "{text}");
        assert!(text.contains("Brandstatt (Kaltmark)"), "{text}");
        let mine = titles(&round, PlayerId(1));
        assert!(
            mine.iter().any(|title| title.starts_with("Dyson-Schwarm um")),
            "{mine:?}"
        );
        let theirs = notices(&round, PlayerId(2));
        let shadow = theirs.iter().find(|notice| notice.key.starts_with("dyson:")).unwrap();
        assert!(shadow.stake.contains("im Schatten"), "{}", shadow.stake);
        let fed = notices(&round, PlayerId(1));
        let gain = fed.iter().find(|notice| notice.key.starts_with("dyson:")).unwrap();
        assert!(gain.stake.contains("Energie"), "{}", gain.stake);
    }

    #[test]
    fn a_foreign_swarm_is_a_monument_and_a_blight_darkens_the_sun() {
        let round = round_of("schieber-universum");
        let found = notices(&round, PlayerId(1));
        let monument = found.iter().find(|notice| notice.key.starts_with("dyson:")).unwrap();
        assert!(monument.stake.starts_with("Ein Monument"), "{}", monument.stake);
        let blight = found
            .iter()
            .find(|notice| notice.key.starts_with("astrophagen:"))
            .unwrap();
        assert!(blight.stake.starts_with("Deine Welten dort"), "{}", blight.stake);
        let text = shown(&round, PlayerId(1), "astro");
        assert!(text.contains("Deine Sonne ist befallen"), "{text}");
        let rival = notices(&round, PlayerId(2));
        assert!(rival.iter().all(|notice| !notice.key.starts_with("astrophagen:")));
    }

    #[test]
    fn a_blight_seen_from_outside_warns_of_the_jump() {
        let mut round = round_of("schieber-universum");
        let system = capital(&round).system_ref();
        round.world.universe.reveal(PlayerId(2), system);
        let rival = notices(&round, PlayerId(2));
        let blight = rival
            .iter()
            .find(|notice| notice.key.starts_with("astrophagen:"))
            .unwrap();
        assert!(blight.stake.contains("überspringen"), "{}", blight.stake);
    }

    #[test]
    fn a_sun_the_astrophages_jumped_to_is_listed_too() {
        let mut round = round_of("schieber-universum");
        let settings = round.settings.clone();
        let since = round.world.research.blights.values().next().unwrap().since;
        let systems: Vec<SystemRef> = round.world.universe.systems.keys().copied().collect();
        for system in systems {
            round.world.universe.reveal(PlayerId(1), system);
        }
        let due = GameMs(since.0 + settings.value(Param::AstrophageSpreadMs, since));
        round.world.advance(&settings, due);
        round.clock.frozen = Some(due);
        let darkened: Vec<Notice> = notices(&round, PlayerId(1))
            .into_iter()
            .filter(|notice| notice.key.starts_with("astrophagen:"))
            .collect();
        assert_eq!(darkened.len(), 2, "{darkened:?}");
        assert!(
            darkened.iter().any(|notice| notice.happened == Some(due)),
            "{darkened:?}"
        );
    }

    #[test]
    fn wrong_arguments_are_refused_and_other_actions_pass() {
        let round = round_of("forschung");
        assert!(pressed(&round, RESEARCH, "gibt-es-nicht").unwrap().is_err());
        assert!(pressed(&round, ASTRONOMY, "hoch").unwrap().is_err());
        assert!(pressed(&round, SHARE, "alle").unwrap().is_err());
        assert!(pressed(&round, "kaufen", "erz").is_none());
    }

    #[test]
    fn the_goal_can_be_cleared_in_the_log() {
        let round = round_of("forschung");
        let happened = Happened::GoalSet {
            player: PlayerId(1),
            tech: None,
        };
        let (kind, text) = describe(&round, &happened);
        assert_eq!(kind, "Forschung");
        assert!(text.contains("löscht das Forschungsziel"), "{text}");
        assert_eq!(
            star_name(&round.world, PlayerId(1), SystemRef { galaxy: 9, system: 9 }),
            "der Stern bei 9:9"
        );
    }

    // §57 slice 1: the Sternennetz researches the goal through, never silently.

    /// Lea of „forschung“ (goal Plasma-Lehre) with the Sternennetz, Warp-Theorie
    /// started by hand; returns when it ends.
    fn star_net_round() -> (Round, GameMs) {
        let mut round = round_of("forschung");
        research::teach(&mut round.world, PlayerId(1), Tech::StarNet);
        let planet = round.world.universe.planets.get_mut(&capital(&round)).unwrap();
        planet.stock.insert(Good::Adamant, i64::MAX / 4);
        planet.stock.insert(Good::Psikristall, i64::MAX / 4);
        play(&mut round, RESEARCH, "warp-theorie");
        let ended = round.world.research.studies_of(PlayerId(1)).running.unwrap().finishes;
        (round, ended)
    }

    #[test]
    fn a_step_started_by_the_star_net_says_so() {
        let (mut round, ended) = star_net_round();
        round.clock.frozen = Some(GameMs(ended.0 + 1));
        let text = shown(&round, PlayerId(1), "research");
        assert!(text.contains("Läuft gerade: Ionen-Lehre"), "{text}");
        assert!(text.contains("vom Sternennetz gestartet"), "{text}");
        assert!(!text.contains("Ziel wartet:"), "{text}");
    }

    #[test]
    fn a_goal_that_cannot_be_paid_waits_visibly_until_a_start_by_hand() {
        let (mut round, ended) = star_net_round();
        let settings = round.settings.clone();
        round.world.advance(&settings, GameMs(ended.0 - 1));
        let mut manual = settings.clone();
        manual.change(Param::ResearchAutoGoal, 0, GameMs(0), true).unwrap();
        // What the last moment brings, then exactly the plain price at the
        // end: enough by hand, too little with the surcharge.
        let mut probe = round.world.clone();
        probe
            .universe
            .planets
            .get_mut(&capital(&round))
            .unwrap()
            .stock
            .insert(Good::Adamant, 0);
        let gathered = probe.as_of(&manual, ended).universe.planets[&capital(&round)].stock_of(Good::Adamant);
        let price = Tech::IonLore.price(&settings, ended).adamant;
        assert!(
            gathered < price,
            "the realm must be too poor for the test: gathers {gathered}"
        );
        let planet = round.world.universe.planets.get_mut(&capital(&round)).unwrap();
        planet.stock.insert(Good::Adamant, price - gathered);
        let permille = settings.value(Param::ResearchAutoSurchargePermille, ended);
        let missing = (price * (PER_MILLE + permille) + PER_MILLE - 1) / PER_MILLE - price;
        assert!(missing > 0);
        round.world.advance(&settings, ended);
        round.clock.frozen = Some(ended);
        let text = shown(&round, PlayerId(1), "research");
        assert!(!text.contains("Läuft gerade"), "{text}");
        let wait = text
            .split('"')
            .find(|part| part.starts_with("Ziel wartet:"))
            .unwrap_or_else(|| panic!("no line „Ziel wartet:“ in {text}"));
        assert!(wait.contains("Ionen-Lehre"), "{wait}");
        assert!(
            wait.contains(&format!("es fehlen {} Adamant", grouped(missing))),
            "{wait}"
        );
        assert!(!wait.contains("Psikristall"), "{wait}");
        let planet = round.world.universe.planets.get_mut(&capital(&round)).unwrap();
        planet.stock.insert(Good::Adamant, i64::MAX / 4);
        play(&mut round, RESEARCH, "ionen");
        let text = shown(&round, PlayerId(1), "research");
        assert!(text.contains("Läuft gerade: Ionen-Lehre"), "{text}");
        assert!(
            !text.contains("Ziel wartet:"),
            "a start by hand clears the wait: {text}"
        );
        assert!(!text.contains("vom Sternennetz gestartet"), "{text}");
    }

    // §57 slice 2: the list of goals after the goal.

    /// The text of the line that starts with `head`, if the window shows one.
    fn line_of(text: &str, head: &str) -> Option<String> {
        text.split('"').find(|part| part.starts_with(head)).map(str::to_owned)
    }

    #[test]
    fn the_list_actions_have_their_names() {
        assert_eq!(QUEUE, "vormerken");
        assert_eq!(QUEUE_CLEAR, "liste-leeren");
    }

    #[test]
    fn the_list_actions_give_their_orders() {
        let round = round_of("forschung");
        assert_eq!(
            pressed(&round, QUEUE, "kommunikation-2"),
            Some(Ok(Command::Research(Order::Queue {
                player: PlayerId(1),
                tech: Some(Tech::Communication2),
            })))
        );
        assert!(pressed(&round, QUEUE, "gibt-es-nicht").unwrap().is_err());
        assert_eq!(
            pressed(&round, QUEUE_CLEAR, ""),
            Some(Ok(Command::Research(Order::Queue {
                player: PlayerId(1),
                tech: None,
            })))
        );
    }

    #[test]
    fn the_window_shows_what_comes_after_the_goal() {
        let mut round = round_of("forschung");
        research::teach(&mut round.world, PlayerId(1), Tech::StarNet);
        let text = shown(&round, PlayerId(1), "research");
        assert_eq!(line_of(&text, "Danach:"), None, "an empty list shows nothing: {text}");
        let first = play(&mut round, QUEUE, "kommunikation-2");
        assert_eq!(first, "Forschung: Lea merkt Kommunikation 2 vor");
        play(&mut round, QUEUE, "schildkuppel");
        let text = shown(&round, PlayerId(1), "research");
        assert_eq!(
            line_of(&text, "Danach:").as_deref(),
            Some("Danach: Kommunikation 2, Schildkuppel"),
            "{text}"
        );
        let cleared = play(&mut round, QUEUE_CLEAR, "");
        assert_eq!(cleared, "Forschung: Lea leert die Forschungsliste");
        let text = shown(&round, PlayerId(1), "research");
        assert_eq!(line_of(&text, "Danach:"), None, "{text}");
        assert!(text.contains("Ziel: Plasma-Lehre"), "the goal stays: {text}");
    }

    #[test]
    fn the_log_names_what_is_planned_and_the_clearing() {
        let round = round_of("forschung");
        let planned = Happened::Queued {
            player: PlayerId(1),
            tech: Some(Tech::IonLore),
        };
        assert_eq!(
            describe(&round, &planned),
            ("Forschung", "Lea merkt Ionen-Lehre vor".to_owned())
        );
        let cleared = Happened::Queued {
            player: PlayerId(1),
            tech: None,
        };
        assert_eq!(
            describe(&round, &cleared),
            ("Forschung", "Lea leert die Forschungsliste".to_owned())
        );
    }

    #[test]
    fn the_star_date_reads_with_one_decimal() {
        let settings = Settings::defaults();
        let tenth = settings.value(Param::StardateMsPerTenth, GameMs(0));
        assert_eq!(stardate(&settings, GameMs(tenth * 10_004)), "Sternzeit 1.000,4");
        assert_eq!(stardate(&settings, GameMs(0)), "Sternzeit 0,0");
        assert_eq!(percent(PER_MILLE / 5), 20);
    }
}
