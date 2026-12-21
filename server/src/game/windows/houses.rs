//! The windows of the houses and the succession (okf/features/houses-succession.md):
//! the tab „Thronfolge“ (`politik:thron`) and „Häuser“ (`politik:haeuser`) of the
//! politics window, the window of one house (`politik:haus:<id>`) and the window
//! of the dispute (`erbstreit`). The texts are German; the frontend draws them.

use laravel::time::SignedDuration;
use polis_core::houses::{
    self, Alarm, Candidate, Deal, HouseCommand, HouseId, Realm, Relation, Reunion, Stance, claimant, danger, sides,
};
use polis_core::politics::Law;
use polis_core::republic;
use polis_core::universe::{Good, Rates};
use polis_core::{Command, GameMs, Param, PlayerId, World};
use serde_json::{Value, json};

use super::universe::{Button, Line, Section, grouped};
use super::{Action, Viewer};
use crate::game::Round;
use crate::game::notices::{self, Notice, Sheet};

/// The window keys of the houses.
pub const KEYS: &[&str] = &[THRONE, HOUSES, HOUSE, DISPUTE];

/// The tab „Thronfolge“ of the politics window.
pub const THRONE: &str = "politik:thron";
/// The tab „Häuser“.
pub const HOUSES: &str = "politik:haeuser";
/// The window of one house: `politik:haus:<id>`.
pub const HOUSE: &str = "politik:haus:";
/// The window of the succession dispute.
pub const DISPUTE: &str = "erbstreit";

/// Name the heir (`data-a` = the candidate).
pub const NAME_HEIR: &str = "poheir";
/// A deal with a house (`data-a` = `<house>:<deal>`).
pub const DEAL: &str = "hsdo";
/// Answer the envoys (`data-a` = `<house>:ja` or `<house>:nein`).
pub const ANSWER: &str = "hsask";
/// Make the realm one again (`data-a` = the way).
pub const REUNITE: &str = "hsback";

/// The window of politics, owned by the politics of the game.
const POLITICS_WORLDS: &str = "politik:welten";

fn button(label: impl Into<String>, name: &str, argument: impl Into<String>, enabled: bool) -> Button {
    Button {
        label: label.into(),
        name: name.to_owned(),
        argument: argument.into(),
        enabled,
        amount: None,
    }
}

fn opener(label: impl Into<String>, window_key: impl Into<String>) -> Button {
    button(label, "open", window_key, true)
}

fn line(text: impl Into<String>, note: impl Into<String>) -> Line {
    let note = note.into();
    Line {
        text: text.into(),
        note: (!note.is_empty()).then_some(note),
        ..Line::default()
    }
}

fn section(heading: &str, lines: Vec<Line>) -> Section {
    Section {
        heading: heading.to_owned(),
        lines,
    }
}

/// What a viewer needs from the round, read once.
struct Court<'view> {
    world: std::sync::Arc<World>,
    round: &'view Round,
    seat: PlayerId,
    moment: GameMs,
}

impl Court<'_> {
    fn realm(&self) -> Option<&Realm> {
        self.world.houses.realms.get(&self.seat)
    }

    fn value(&self, param: Param) -> i64 {
        self.round.settings.value(param, self.moment)
    }

    fn signed(&self, param: Param, raise: bool) -> String {
        let change = self.value(param);
        if raise {
            format!("+{change}")
        } else {
            format!("−{change}")
        }
    }

    fn left(&self, until: GameMs) -> String {
        notices::left_label(until.0 - self.moment.0)
    }

    fn adamant_per_hour(&self, places: &[polis_core::Place]) -> i64 {
        let valid = Rates::valid_at(&self.round.settings, self.moment);
        let tick = self.value(Param::ClockTickMs).max(1);
        let hour = i64::try_from(SignedDuration::from_hours(1).as_millis()).unwrap_or(i64::MAX);
        places
            .iter()
            .filter_map(|place| Some((place, self.world.universe.planets.get(place)?)))
            .map(|(place, planet)| {
                let kept = polis_core::politics::output_share(&self.world, &self.round.settings, self.moment, *place);
                planet
                    .output(Good::Adamant, &valid.kept(kept))
                    .saturating_mul(hour / tick)
            })
            .sum()
    }

    fn danger_line(&self) -> Line {
        let peril = danger(&self.world, &self.round.settings, self.moment, self.seat);
        let mut shown = line(
            format!(
                "{} · Gefahr {} von {}",
                level_text(peril.level),
                peril.value,
                self.value(Param::HousesDangerMax)
            ),
            if peril.reasons.is_empty() {
                "Thronfolge geregelt, die Bürger sind zufrieden.".to_owned()
            } else {
                format!("{}.", peril.reasons.join(". "))
            },
        );
        shown.warn = peril.level == Alarm::Dispute;
        shown.buttons = vec![opener("Erbstreit öffnen", DISPUTE)];
        shown
    }
}

fn court(viewer: Viewer<'_>) -> Court<'_> {
    Court {
        world: viewer.round.world_now(),
        round: viewer.round,
        seat: viewer.seat,
        moment: viewer.round.game_time(),
    }
}

fn level_text(level: Alarm) -> &'static str {
    match level {
        Alarm::Calm => "Das Reich steht fest.",
        Alarm::Talk => "Es wird geredet.",
        Alarm::Dispute => "Erbstreit droht.",
    }
}

/// What a deal does, as the player reads it before the choice.
fn deal_effect(court: &Court<'_>, house: HouseId, deal: Deal) -> String {
    let standing = |param, raise| format!("Ansehen {}", court.signed(param, raise));
    match deal {
        Deal::Greet => format!(
            "Du bietest Gastrecht und tauschst Geschenke. {}.",
            standing(Param::HousesGreetGain, true)
        ),
        Deal::Hear => "Du hörst zu und versprichst nichts. Das Haus merkt sich den ersten Eindruck.".to_owned(),
        Deal::Rebuff => format!(
            "Du zeigst, wer hier herrscht. {}, bei allen anderen Häusern {}.",
            standing(Param::HousesRebuffLoss, false),
            court.signed(Param::HousesRebuffOthersLoss, false)
        ),
        Deal::Fief => format!(
            "Sie schwören dir den Eid, zahlen {} Adamant je Woche und stellen Truppen. Sie nehmen nur an, wenn ihr Ansehen mindestens {} ist.",
            grouped(court.value(Param::HousesTributeAdamant)),
            court.value(Param::HousesFiefMinStanding)
        ),
        Deal::Marriage => format!(
            "Ein Bündnis mit Erbanspruch auf beiden Seiten. {}; ab Ansehen {} wird es ein Bündnis.",
            standing(Param::HousesMarriageGain, true),
            court.value(Param::HousesMarriageMinStanding)
        ),
        Deal::Tribute => format!(
            "Einmalig {} Adamant. Sie zahlen und vergessen es nicht: {}.",
            grouped(court.value(Param::HousesTributeDemandAdamant)),
            standing(Param::HousesTributeDemandLoss, false)
        ),
        Deal::Grant => format!(
            "Du gibst ihnen, was sie wollen: {}. {}{}.",
            house.wish(),
            standing(Param::HousesGrantGain, true),
            if house.claims() { ", ihr Anspruch erlischt" } else { "" }
        ),
        Deal::Seat => format!(
            "Das Haus redet in deinem Rat mit. {}.",
            standing(Param::HousesSeatGain, true)
        ),
        Deal::Levy => format!(
            "+{} ‰ Abgabe. Der Eid hält, die Zuneigung nicht: {}.",
            court.value(Param::HousesLevyPermille),
            standing(Param::HousesLevyLoss, false)
        ),
        Deal::Release => format!(
            "Sie sind frei und bleiben dir gewogen. Abgabe und Truppen entfallen. {}.",
            standing(Param::HousesReleaseGain, true)
        ),
        Deal::Pact => format!(
            "Ihre Waren kommen auf deine Märkte, deine auf ihre. {}.",
            standing(Param::HousesPactGain, true)
        ),
    }
}

fn plea_section(court: &Court<'_>, house: HouseId, plea: houses::Plea) -> Section {
    let (verb, text) = plea.stance.plea();
    section(
        &format!("{} {verb} etwas", house.name()).to_uppercase(),
        vec![
            line(
                text,
                format!(
                    "Antwort {}. Ohne Antwort ziehen die Gesandten ab, und das Haus merkt es sich: Ansehen {}.",
                    court.left(plea.deadline),
                    court.signed(Param::HousesPleaLapseLoss, false)
                ),
            ),
            Line {
                text: "Zustimmen".to_owned(),
                note: Some(format!(
                    "Das geschieht: Du gibst, worum sie gekommen sind. Das Haus rückt näher an dich, Ansehen {}.",
                    court.signed(Param::HousesPleaYesGain, true)
                )),
                warn: false,
                buttons: vec![button("Zustimmen", ANSWER, format!("{}:ja", house.code()), true)],
            },
            Line {
                text: "Ablehnen".to_owned(),
                note: Some(format!(
                    "Das geschieht: Die Gesandten ziehen ab. Man wird es dir vorhalten, Ansehen {}.",
                    court.signed(Param::HousesPleaNoLoss, false)
                )),
                warn: false,
                buttons: vec![button("Ablehnen", ANSWER, format!("{}:nein", house.code()), true)],
            },
        ],
    )
}

fn house_window(court: &Court<'_>, house: HouseId) -> Option<Value> {
    let relation: &Relation = court.realm()?.houses.get(&house)?;
    let title = if relation.greeted {
        house.name().to_owned()
    } else {
        "Ein fremdes Haus".to_owned()
    };
    let mut head = vec![line(
        if relation.greeted {
            format!("{} · geführt vom Spiel · {}", relation.stance.label(), house.leader())
        } else {
            "unbekannt · geführt vom Spiel".to_owned()
        },
        if relation.greeted {
            house.description()
        } else {
            "Am Rand deines Raumes ist ein Haus aufgetaucht, das nicht von Spielern geführt wird. Wie du es empfängst, merkt es sich."
        },
    )];
    if relation.greeted {
        head.push(line(
            format!(
                "Ansehen bei {}: {} von {}",
                house.name(),
                relation.standing,
                court.value(Param::HousesStandingMax)
            ),
            format!("Sie wollen: {}.", house.wish()),
        ));
        if let Some(place) = relation.claim {
            let mut claim = line(
                format!("Anspruch auf {}", houses::world_name(&court.world, place)),
                "Im Erbstreit folgt ihnen diese Welt, wenn sie murrt.",
            );
            claim.warn = true;
            head.push(claim);
        }
    }
    let mut sections = vec![section("DAS HAUS", head)];
    if let Some(plea) = relation.plea.filter(|_| relation.greeted) {
        sections.push(plea_section(court, house, plea));
    }
    let options: Vec<Line> = Deal::open_to(relation)
        .iter()
        .map(|deal| Line {
            text: deal.label().to_owned(),
            note: Some(deal_effect(court, house, *deal)),
            warn: false,
            buttons: vec![button(
                deal.label(),
                DEAL,
                format!("{}:{}", house.code(), deal.code()),
                true,
            )],
        })
        .collect();
    if !options.is_empty() {
        sections.push(section("DEINE MÖGLICHKEITEN", options));
    }
    if relation.greeted && relation.stance == Stance::Vassal {
        sections.push(section(
            "WAS DAS HAUS WIEGT",
            vec![line(
                format!(
                    "Abgabe an dich: {} Adamant alle {}",
                    grouped(court.value(Param::HousesTributeAdamant)),
                    notices::left_label(court.value(Param::HousesTributeEveryMs)).replacen("noch ", "", 1)
                ),
                if relation.council_seat {
                    "Sitzt in deinem Rat."
                } else {
                    ""
                },
            )],
        ));
    }
    sections.push(section(
        "WEITER",
        vec![Line {
            text: "Alle Häuser und die Thronfolge".to_owned(),
            buttons: vec![opener("Alle Häuser", HOUSES), opener("Thronfolge", THRONE)],
            ..Line::default()
        }],
    ));
    Some(json!({ "title": title, "sections": sections }))
}

fn houses_window(court: &Court<'_>) -> Option<Value> {
    let realm = court.realm()?;
    let mut known = Vec::new();
    for (house, relation) in &realm.houses {
        let mut entry = if relation.greeted {
            line(
                house.name(),
                format!(
                    "{} · Ansehen {} · will: {}",
                    relation.stance.label(),
                    relation.standing,
                    house.wish()
                ),
            )
        } else {
            let mut fresh = line(
                "Ein fremdes Haus schickt Gesandte",
                "Du kennst es noch nicht. Empfange die Gesandten.",
            );
            fresh.warn = true;
            fresh
        };
        if relation.plea.is_some() && relation.greeted {
            entry.text = format!("{} · Gesandte warten", entry.text);
            entry.warn = true;
        }
        entry.buttons = vec![opener("Öffnen", format!("{HOUSE}{}", house.code()))];
        known.push(entry);
    }
    if known.is_empty() {
        known.push(line(
            "Noch kennst du kein Haus.",
            "Das erste zeigt sich in den ersten Tagen deines Reiches.",
        ));
    }
    let total = HouseId::ALL.len();
    Some(json!({
        "title": "Häuser",
        "intro": format!("Neben den Spielern leben wenige Häuser im Raum, die das Spiel führt: {total} im ganzen Raum. Sie schwören Eide, erheben Ansprüche und vergessen nichts."),
        "sections": [section("ERBFOLGE", vec![court.danger_line()]), section("HÄUSER, DIE DU KENNST", known)],
    }))
}

fn throne_window(court: &Court<'_>) -> Option<Value> {
    let realm = court.realm()?;
    let settings = &court.round.settings;
    let ruler_years = realm.ruler_years(settings, court.moment);
    let mut ruler = line(
        format!("{} {} ist {ruler_years}", realm.ruler.name, realm.family),
        format!(
            "Lebenserwartung {} Jahre. Stirbt der Herrscher, folgt der Erbe. Ist die Thronfolge dann nicht geregelt, droht der Erbstreit.",
            court.value(Param::HousesLifespanYears)
        ),
    );
    if let Some(until) = realm.regency_until {
        ruler.note = Some(format!(
            "{} Regentschaft: Der Hof entscheidet mit, {}.",
            ruler.note.unwrap_or_default(),
            court.left(until)
        ));
    }
    let claimants: Vec<&str> = realm
        .houses
        .iter()
        .filter(|(house, relation)| house.claims() && relation.greeted && relation.stance != Stance::Ally)
        .map(|(house, _)| house.name())
        .collect();
    let passed = if claimants.is_empty() {
        "Kein Haus mit Anspruch wird übergangen.".to_owned()
    } else {
        format!(
            "Ein Testament übergeht {}: Ansehen {} je Haus mit Anspruch.",
            claimants.join(" und "),
            court.signed(Param::HousesWillPassedLoss, false)
        )
    };
    let elects = republic::elects_ruler(&court.world, court.seat);
    let candidates: Vec<Line> = Candidate::ALL
        .iter()
        .map(|candidate| {
            let name = realm.candidate_name(court.seat, *candidate);
            let years = realm
                .candidate_years(settings, court.moment, *candidate)
                .map_or_else(String::new, |years| format!(" · {years} Jahre"));
            let young = realm
                .candidate_years(settings, court.moment, *candidate)
                .is_some_and(|years| years < court.value(Param::HousesMajorityYears));
            let folge = match candidate {
                Candidate::Council => {
                    "Folge: kein Erbstreit um die Krone; die Welten mit Statthalter murren.".to_owned()
                }
                _ => format!(
                    "Folge: {passed}{}",
                    if young {
                        " Noch nicht volljährig: erbt sie jetzt, regiert eine Regentschaft mit."
                    } else {
                        ""
                    }
                ),
            };
            let chosen = realm.heir == Some(*candidate);
            Line {
                text: format!("{name} · {}{years}", candidate.role()),
                note: Some(format!("{} · {}. {folge}", candidate.gain(), candidate.price())),
                warn: false,
                buttons: vec![button(
                    if chosen { "Ist Erbe" } else { "Zum Erben bestimmen" },
                    NAME_HEIR,
                    candidate.code(),
                    !chosen && !elects,
                )],
            }
        })
        .collect();
    Some(json!({
        "title": "Thronfolge",
        "sections": [
            section("HERRSCHER", vec![ruler, court.danger_line()]),
            section("NACHFOLGE", succession_lines(court, realm, elects)),
            section("ANWÄRTER", candidates),
        ],
    }))
}

/// How the next ruler is found: by the heir and the will, or under the law
/// „Republik“ by the votes of the houses (§91).
fn succession_lines(court: &Court<'_>, realm: &Realm, elects: bool) -> Vec<Line> {
    let mut statute = line(
        if elects {
            "Nachfolge: Wahl der Häuser"
        } else {
            "Nachfolge: Erbfolge"
        },
        if elects {
            "Gesetz Republik: Stirbt der Herrscher, wählen die Häuser den nächsten. Jedes Haus stimmt mit seinem Ansehen; ein Testament gilt nicht."
        } else {
            "Der Erbe folgt, ein Testament bestimmt ihn. Unter dem Gesetz Republik wählen stattdessen die Häuser."
        },
    );
    statute.buttons = vec![opener("Gesetz Republik", format!("gz:{}", Law::Republic.code()))];
    if !elects {
        return vec![statute];
    }
    let (leader, votes) = republic::elected(&court.world, court.seat);
    let mut lines = vec![
        statute,
        line(
            format!(
                "Vorn liegt {} mit {votes} Stimmen",
                realm.candidate_name(court.seat, leader)
            ),
            "Bei Gleichstand folgt der Händler.",
        ),
    ];
    let ballots = republic::electors(&court.world, court.seat);
    for (candidate, total) in republic::tally(&court.world, court.seat) {
        let houses: Vec<String> = ballots
            .iter()
            .filter(|vote| republic::favours(vote.house) == Some(candidate))
            .map(|vote| format!("{} {}", vote.house.name(), vote.votes))
            .collect();
        lines.push(line(
            format!("{}: {total} Stimmen", realm.candidate_name(court.seat, candidate)),
            if houses.is_empty() {
                "Kein Haus stimmt für diesen Anwärter.".to_owned()
            } else {
                houses.join(" · ")
            },
        ));
    }
    lines
}

fn split_sections(court: &Court<'_>, realm: &Realm, rival: Option<HouseId>) -> Vec<Section> {
    let lost: Vec<String> = realm
        .seceded
        .iter()
        .map(|(place, house)| {
            format!(
                "{} folgt {}",
                houses::world_name(&court.world, *place),
                house.map_or("einem eigenen Herrn", HouseId::name)
            )
        })
        .collect();
    let mut head = line(
        "Das Reich ist gespalten",
        format!("{}. Ihre Förderung fehlt dir, bis du sie zurückholst.", lost.join(". ")),
    );
    head.warn = true;
    let ways = vec![
        Line {
            text: "Den Bürgern Mitsprache geben".to_owned(),
            note: Some("Die Welten kehren als freie Welten zurück; ihre Stimmung steigt.".to_owned()),
            warn: false,
            buttons: vec![button("Mitsprache geben", REUNITE, Reunion::Voice.code(), true)],
        },
        Line {
            text: "Einen Erbvertrag schließen".to_owned(),
            note: Some(rival.map_or_else(
                || "Kein Haus erhebt Anspruch.".to_owned(),
                |house| format!("{} erkennt deinen Erben an und wird dein Verbündeter.", house.name()),
            )),
            warn: false,
            buttons: vec![button(
                "Erbvertrag schließen",
                REUNITE,
                Reunion::Contract.code(),
                rival.is_some(),
            )],
        },
        Line {
            text: "Mit der Flotte zurückholen".to_owned(),
            note: Some(format!(
                "{} Adamant. Jedes Haus sieht zu: Ansehen {}.",
                grouped(court.round.price(&court.world, court.seat, Param::HousesForceAdamant)),
                court.signed(Param::HousesForceLoss, false)
            )),
            warn: false,
            buttons: vec![button("Zurückholen", REUNITE, Reunion::Force.code(), true)],
        },
    ];
    vec![
        section("DAS REICH IST GESPALTEN", vec![head]),
        section("DEINE MÖGLICHKEITEN", ways),
    ]
}

fn warning_sections(court: &Court<'_>, realm: &Realm, rival: Option<HouseId>, peril: &houses::Danger) -> Vec<Section> {
    let settings = &court.round.settings;
    let mut head = line(
        format!(
            "{} Gefahr {} von {}",
            level_text(peril.level),
            peril.value,
            court.value(Param::HousesDangerMax)
        ),
        format!(
            "Stirbt dein Herrscher, während die Bürger murren und ein fremdes Haus einen Anspruch hält, folgen unzufriedene Welten dem Gegenerben. Das Reich spaltet sich ab Gefahr {}. {} Der Herrscher stirbt voraussichtlich {}.",
            court.value(Param::HousesDangerSplit),
            if peril.reasons.is_empty() {
                "Im Augenblick gibt es dafür keinen Anlass.".to_owned()
            } else {
                format!("Im Augenblick: {}.", peril.reasons.join(". "))
            },
            court.left(realm.death(settings))
        ),
    );
    head.warn = peril.level == Alarm::Dispute;
    let mut ways = vec![
        Line {
            text: "Die Thronfolge regeln".to_owned(),
            note: Some("Ein anerkannter Erbe nimmt dem Streit den Boden.".to_owned()),
            warn: false,
            buttons: vec![opener("Die Thronfolge regeln", THRONE)],
        },
        Line {
            text: "Auf die Bürger eingehen".to_owned(),
            note: Some(format!(
                "Welten mit Stimmung ab {} bleiben beim Reich.",
                court.value(Param::HousesMoodLoyal)
            )),
            warn: false,
            buttons: vec![opener("Auf die Bürger eingehen", POLITICS_WORLDS)],
        },
    ];
    if let Some(house) = rival {
        ways.push(Line {
            text: format!("Mit {} reden", house.name()),
            note: Some("Ein Bündnis oder ein gewährter Wunsch nimmt dem Anspruch die Spitze.".to_owned()),
            warn: false,
            buttons: vec![opener(
                format!("Mit {} reden", house.name()),
                format!("{HOUSE}{}", house.code()),
            )],
        });
    }
    vec![section("LAGE", vec![head]), section("WAS DU TUN KANNST", ways)]
}

fn dispute_window(court: &Court<'_>) -> Option<Value> {
    let realm = court.realm()?;
    let settings = &court.round.settings;
    let peril = danger(&court.world, settings, court.moment, court.seat);
    let rival = claimant(realm);
    let split = !realm.seceded.is_empty();
    let mut sections = Vec::new();
    if split {
        sections.extend(split_sections(court, realm, rival));
    } else {
        sections.extend(warning_sections(court, realm, rival, &peril));
    }
    let shown = sides(&court.world, settings, court.moment, court.seat);
    let falling: Vec<polis_core::Place> = shown.iter().filter(|side| side.falls).map(|side| side.place).collect();
    let mut rows: Vec<Line> = shown
        .iter()
        .map(|side| {
            let mut entry = line(
                format!(
                    "{} · Stimmung {}",
                    houses::world_name(&court.world, side.place),
                    side.mood
                ),
                if side.falls {
                    format!("folgt {}", side.follows.map_or("einem eigenen Herrn", HouseId::name))
                } else {
                    "bleibt bei dir".to_owned()
                },
            );
            entry.warn = side.falls;
            entry
        })
        .collect();
    rows.push(line(
        format!(
            "Was du verlierst: {} Adamant je Stunde",
            grouped(court.adamant_per_hour(&falling))
        ),
        "Deine Hauptwelt bleibt immer. Abgefallene Welten liefern nichts, bis das Reich wieder eins ist.",
    ));
    sections.push(section("WER IM ERNSTFALL WOHIN GEHT", rows));
    Some(json!({
        "title": if split { "Das Reich ist gespalten" } else { "Erbstreit" },
        "sections": sections,
    }))
}

/// What a window of the houses shows.
#[must_use]
pub fn view(viewer: Viewer<'_>, window_key: &str, _argument: Option<&str>) -> Option<Value> {
    let court = court(viewer);
    match window_key {
        THRONE => throne_window(&court),
        HOUSES => houses_window(&court),
        DISPUTE => dispute_window(&court),
        _ => house_window(&court, HouseId::from_code(window_key.strip_prefix(HOUSE)?)?),
    }
}

/// The command of an action in a window of the houses.
#[must_use]
pub fn action(viewer: Viewer<'_>, action: Action<'_>) -> Option<Result<Command, String>> {
    let player = viewer.seat;
    let unknown = || format!("Unbekannte Wahl: {}", action.argument);
    let command = match action.name {
        NAME_HEIR => Candidate::from_code(action.argument)
            .map(|candidate| HouseCommand::NameHeir { player, candidate })
            .ok_or_else(unknown),
        DEAL => action
            .argument
            .split_once(':')
            .and_then(|(house, deal)| Some((HouseId::from_code(house)?, Deal::from_code(deal)?)))
            .map(|(house, deal)| HouseCommand::Deal { player, house, deal })
            .ok_or_else(unknown),
        ANSWER => action
            .argument
            .split_once(':')
            .and_then(|(house, said)| Some((HouseId::from_code(house)?, said == "ja")))
            .map(|(house, agree)| HouseCommand::Answer { player, house, agree })
            .ok_or_else(unknown),
        REUNITE => Reunion::from_code(action.argument)
            .map(|reunion| HouseCommand::Reunite { player, reunion })
            .ok_or_else(unknown),
        _ => return None,
    };
    Some(command.map(Command::Houses))
}

fn notice(notice_key: String, title: String, stake: String, window: String, deadline: Option<GameMs>) -> Notice {
    Notice {
        key: notice_key,
        sheet: Sheet::Needs,
        decision: true,
        urgent: false,
        title,
        stake,
        deadline,
        happened: None,
        window: Some(window),
        category: Some("Häuser".to_owned()),
        ..Notice::default()
    }
}

/// The notices of the houses: envoys waiting, a dispute that threatens, a split.
#[must_use]
pub fn notices(round: &Round, seat: PlayerId) -> Vec<Notice> {
    let world = round.world_now();
    let moment = round.game_time();
    let Some(realm) = world.houses.realms.get(&seat) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for (house, relation) in &realm.houses {
        let window = format!("{HOUSE}{}", house.code());
        if !relation.greeted {
            found.push(notice(
                format!("haus:{}:gesandte", house.code()),
                "Ein fremdes Haus schickt Gesandte".to_owned(),
                "Sie warten vor deinem Tor. Wie du sie empfängst, merkt sich das Haus.".to_owned(),
                window,
                None,
            ));
        } else if let Some(plea) = relation.plea {
            let (verb, _) = plea.stance.plea();
            found.push(notice(
                format!("haus:{}:bitte:{}", house.code(), plea.asked.0),
                format!("{} {verb} etwas", house.name()),
                "Gesandte warten an deinem Hof auf Antwort. Sonst: das Haus nimmt es übel.".to_owned(),
                window,
                Some(plea.deadline),
            ));
        }
    }
    if !realm.seceded.is_empty() {
        let mut split = notice(
            "erbstreit:gespalten".to_owned(),
            "Das Reich ist gespalten".to_owned(),
            "Abgefallene Welten folgen einem Gegenerben. Hol sie zurück oder einige dich.".to_owned(),
            DISPUTE.to_owned(),
            None,
        );
        split.urgent = true;
        found.push(split);
    } else if danger(&world, &round.settings, moment, seat).level == Alarm::Dispute {
        found.push(notice(
            format!("erbstreit:{}", realm.generation),
            "Erbstreit droht".to_owned(),
            "Sonst: stirbt dein Herrscher, fallen unzufriedene Welten ab.".to_owned(),
            DISPUTE.to_owned(),
            Some(realm.death(&round.settings)),
        ));
    }
    found
}

/// The action and the German sentence of an event of the houses.
#[must_use]
pub fn describe(round: &Round, event: &houses::HouseEvent) -> (&'static str, String) {
    use houses::HouseEvent;
    let name = round.name_of(event.player());
    match event {
        HouseEvent::Appeared { house, .. } => ("Haus", format!("{} schickt Gesandte zu {name}", house.name())),
        HouseEvent::Dealt {
            house,
            deal,
            accepted,
            standing,
            ..
        } => (
            "Haus",
            format!(
                "{name}: {} bei {} ({}), Ansehen jetzt {standing}",
                deal.label(),
                house.name(),
                if *accepted { "angenommen" } else { "abgelehnt" }
            ),
        ),
        HouseEvent::Pleaded { house, .. } => (
            "Haus",
            format!("{} schickt Gesandte mit einer Bitte zu {name}", house.name()),
        ),
        HouseEvent::Answered { house, agree, .. } => (
            "Haus",
            format!(
                "{name} {} der Bitte von {}",
                if *agree { "stimmt" } else { "widerspricht" },
                house.name()
            ),
        ),
        HouseEvent::Lapsed { house, .. } => (
            "Haus",
            format!("Die Gesandten von {} ziehen unbeantwortet ab ({name})", house.name()),
        ),
        HouseEvent::Tribute { house, adamant, .. } => (
            "Haus",
            format!("{} zahlt {name} {} Adamant Abgabe", house.name(), grouped(*adamant)),
        ),
        HouseEvent::HeirNamed { candidate, .. } => {
            ("Thronfolge", format!("{name} bestimmt den Erben: {}", candidate.role()))
        }
        HouseEvent::Succeeded {
            ruler,
            successor,
            seceded,
            ..
        } => (
            "Thronfolge",
            format!(
                "{ruler} ist tot, {successor} folgt im Reich von {name}{}",
                if seceded.is_empty() {
                    String::new()
                } else {
                    format!("; {} Welten sagen sich los", seceded.len())
                }
            ),
        ),
        HouseEvent::RegencyEnded { .. } => ("Thronfolge", format!("Die Regentschaft im Reich von {name} endet")),
        HouseEvent::Reunited { worlds, .. } => (
            "Thronfolge",
            format!("Das Reich von {name} ist wieder eins ({} Welten zurück)", worlds.len()),
        ),
    }
}

#[cfg(test)]
mod tests {
    use polis_core::Settings;
    use polis_core::houses::Plea;

    use super::*;

    pub(crate) fn round_with_realm() -> Round {
        let mut round = Round::for_tests();
        round.clock.frozen = Some(GameMs(0));
        round
            .world
            .apply(
                &Settings::defaults(),
                GameMs(0),
                &Command::Join { name: "Lea".to_owned() },
            )
            .unwrap();
        round.world = round.world.as_of(&Settings::defaults(), GameMs(0));
        round
    }

    fn text(round: &Round, key: &str) -> String {
        view(
            Viewer {
                round,
                seat: PlayerId(1),
            },
            key,
            None,
        )
        .unwrap()
        .to_string()
    }

    #[test]
    fn the_throne_names_the_candidates_and_what_follows() {
        let round = round_with_realm();
        let shown = text(&round, THRONE);
        assert!(shown.contains("Ilse Vael · Tochter · Feldherrin"), "{shown}");
        assert!(shown.contains("Corvin Vael · Neffe · Händler"), "{shown}");
        assert!(shown.contains("Zum Erben bestimmen"), "{shown}");
        assert!(shown.contains("Gefahr 30 von 100"), "{shown}");
        let viewer = Viewer {
            round: &round,
            seat: PlayerId(1),
        };
        let pressed = action(
            viewer,
            Action {
                window: THRONE,
                name: NAME_HEIR,
                argument: "tochter",
            },
        );
        assert!(matches!(
            pressed,
            Some(Ok(Command::Houses(HouseCommand::NameHeir {
                candidate: Candidate::Daughter,
                ..
            })))
        ));
    }

    #[test]
    fn envoys_show_what_they_want_and_until_when() {
        let mut round = round_with_realm();
        let relation = Relation {
            appeared: GameMs(0),
            greeted: true,
            stance: Stance::Vassal,
            standing: 56,
            claim: None,
            plea: Some(Plea {
                asked: GameMs(0),
                deadline: GameMs(5 * 3_600_000),
                stance: Stance::Vassal,
            }),
            last_plea: GameMs(0),
            last_tribute: GameMs(0),
            council_seat: false,
            levied: false,
        };
        round
            .world
            .houses
            .realms
            .get_mut(&PlayerId(1))
            .unwrap()
            .houses
            .insert(HouseId::Askar, relation);
        let shown = text(&round, "politik:haus:askar");
        assert!(shown.contains("GLUTSIPPE ASKAR BITTET ETWAS"), "{shown}");
        assert!(shown.contains("Ansehen bei Glutsippe Askar: 56"), "{shown}");
        assert!(shown.contains("noch 5 h"), "{shown}");
        assert!(shown.contains("rückt näher an dich"), "{shown}");
        let found = notices(&round, PlayerId(1));
        assert_eq!(found[0].title, "Glutsippe Askar bittet etwas");
        assert_eq!(found[0].window.as_deref(), Some("politik:haus:askar"));
        assert!(
            view(
                Viewer {
                    round: &round,
                    seat: PlayerId(1)
                },
                "politik:haus:x",
                None
            )
            .is_none()
        );
    }

    fn relation_of(stance: Stance, greeted: bool) -> Relation {
        Relation {
            appeared: GameMs(0),
            greeted,
            stance,
            standing: 30,
            claim: None,
            plea: None,
            last_plea: GameMs(0),
            last_tribute: GameMs(0),
            council_seat: true,
            levied: false,
        }
    }

    fn with_houses(round: &mut Round) {
        let nox = *round
            .world
            .universe
            .planets
            .keys()
            .find(|place| round.world.universe.planets[place].owner.is_none())
            .unwrap();
        round.world.universe.grant(nox, Some(PlayerId(1)));
        let realm = round.world.houses.realms.get_mut(&PlayerId(1)).unwrap();
        realm.houses.insert(HouseId::Veyr, relation_of(Stance::Rival, false));
        realm.houses.insert(HouseId::Thal, relation_of(Stance::Neutral, true));
        realm.houses.insert(HouseId::Askar, relation_of(Stance::Vassal, true));
        let mut nekh = relation_of(Stance::Rival, true);
        nekh.standing = 10;
        nekh.claim = Some(nox);
        nekh.plea = Some(Plea {
            asked: GameMs(0),
            deadline: GameMs(3_600_000),
            stance: Stance::Rival,
        });
        realm.houses.insert(HouseId::Nekh, nekh);
    }

    #[test]
    fn under_the_law_republic_the_houses_elect_and_no_will_is_made() {
        let mut round = round_with_realm();
        with_houses(&mut round);
        let shown = text(&round, THRONE);
        assert!(shown.contains("Nachfolge: Erbfolge"), "{shown}");
        assert!(!shown.contains("Vorn liegt"), "{shown}");
        polis_core::politics::realm_mut(&mut round.world, PlayerId(1))
            .laws
            .insert(Law::Republic, 1);
        let shown = text(&round, THRONE);
        assert!(shown.contains("Nachfolge: Wahl der Häuser"), "{shown}");
        assert!(shown.contains("Vorn liegt Ilse Vael mit 40 Stimmen"), "{shown}");
        assert!(shown.contains("Corvin Vael: 30 Stimmen"), "{shown}");
        assert!(shown.contains("Hain von Thal 30"), "{shown}");
        assert!(shown.contains("gz:republik"), "{shown}");
        let value = view(
            Viewer {
                round: &round,
                seat: PlayerId(1),
            },
            THRONE,
            None,
        )
        .unwrap();
        let wills: Vec<bool> = value["sections"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|section| section["lines"].as_array().cloned().unwrap_or_default())
            .flat_map(|entry| entry["buttons"].as_array().cloned().unwrap_or_default())
            .filter(|pressed| pressed["name"] == NAME_HEIR)
            .map(|pressed| pressed["enabled"].as_bool().unwrap_or(true))
            .collect();
        assert!(!wills.is_empty() && wills.iter().all(|enabled| !enabled), "{wills:?}");
    }

    #[test]
    fn every_house_window_names_its_options_and_effects() {
        let mut round = round_with_realm();
        with_houses(&mut round);
        let unmet = text(&round, "politik:haus:veyr");
        assert!(unmet.contains("Ein fremdes Haus"), "{unmet}");
        assert!(unmet.contains("Vor dem Tor stehen lassen"), "{unmet}");
        let rival = text(&round, "politik:haus:nekh");
        assert!(rival.contains("Anspruch auf"), "{rival}");
        assert!(rival.contains("fordert"), "{rival}");
        for deal in [
            "Das Lehen anbieten",
            "Eine Ehe vorschlagen",
            "Tribut fordern",
            "ihr Anspruch erlischt",
        ] {
            assert!(rival.contains(deal), "{deal}: {rival}");
        }
        let vassal = text(&round, "politik:haus:askar");
        for deal in [
            "Einen Sitz im Rat geben",
            "Die Abgabe erhöhen",
            "Aus dem Eid entlassen",
            "WAS DAS HAUS WIEGT",
            "Sitzt in deinem Rat",
        ] {
            assert!(vassal.contains(deal), "{deal}: {vassal}");
        }
        let neutral = text(&round, "politik:haus:thal");
        assert!(neutral.contains("Einen Handelspakt schließen"), "{neutral}");
        let list = text(&round, HOUSES);
        assert!(list.contains("Ein fremdes Haus schickt Gesandte"), "{list}");
        assert!(list.contains("Gesandte warten"), "{list}");
        let found = notices(&round, PlayerId(1));
        let titles: Vec<&str> = found.iter().map(|notice| notice.title.as_str()).collect();
        assert!(titles.contains(&"Ein fremdes Haus schickt Gesandte"), "{titles:?}");
        assert!(titles.contains(&"Dynastie Nekh-Amun fordert etwas"), "{titles:?}");
        assert!(titles.contains(&"Erbstreit droht"), "{titles:?}");
    }

    #[test]
    fn the_dispute_shows_the_danger_and_after_a_split_the_ways_back() {
        let mut round = round_with_realm();
        with_houses(&mut round);
        let warned = text(&round, DISPUTE);
        assert!(warned.contains("Erbstreit droht."), "{warned}");
        assert!(warned.contains("Die Thronfolge regeln"), "{warned}");
        assert!(warned.contains("Mit Dynastie Nekh-Amun reden"), "{warned}");
        assert!(warned.contains("Was du verlierst"), "{warned}");
        let lost = round.world.houses.realms[&PlayerId(1)].houses[&HouseId::Nekh]
            .claim
            .unwrap();
        round
            .world
            .houses
            .realms
            .get_mut(&PlayerId(1))
            .unwrap()
            .seceded
            .insert(lost, Some(HouseId::Nekh));
        let split = text(&round, DISPUTE);
        assert!(split.contains("Das Reich ist gespalten"), "{split}");
        assert!(split.contains("folgt Dynastie Nekh-Amun"), "{split}");
        assert!(split.contains("Erbvertrag schließen"), "{split}");
        assert!(notices(&round, PlayerId(1)).iter().any(|notice| notice.urgent));
        let throne = text(&round, THRONE);
        assert!(
            throne.contains("Ein Testament übergeht Glutsippe Askar und Dynastie Nekh-Amun"),
            "{throne}"
        );
    }

    #[test]
    fn every_action_becomes_its_command() {
        let round = round_with_realm();
        let viewer = Viewer {
            round: &round,
            seat: PlayerId(1),
        };
        let press = |name, argument| {
            action(
                viewer,
                Action {
                    window: DISPUTE,
                    name,
                    argument,
                },
            )
        };
        assert!(matches!(
            press(DEAL, "askar:sitz"),
            Some(Ok(Command::Houses(HouseCommand::Deal { deal: Deal::Seat, .. })))
        ));
        assert!(matches!(
            press(ANSWER, "askar:nein"),
            Some(Ok(Command::Houses(HouseCommand::Answer { agree: false, .. })))
        ));
        assert!(matches!(
            press(REUNITE, "vertrag"),
            Some(Ok(Command::Houses(HouseCommand::Reunite { .. })))
        ));
        assert!(matches!(press(DEAL, "askar"), Some(Err(_))));
        assert!(matches!(press(NAME_HEIR, "kaiser"), Some(Err(_))));
        assert!(press("anderes", "").is_none());
    }

    #[test]
    fn every_event_reads_as_a_sentence() {
        use houses::HouseEvent;
        let round = round_with_realm();
        let player = PlayerId(1);
        let house = HouseId::Askar;
        let events = [
            HouseEvent::Appeared { player, house },
            HouseEvent::Dealt {
                player,
                house,
                deal: Deal::Fief,
                accepted: false,
                standing: 3,
                stance: Stance::Rival,
            },
            HouseEvent::Pleaded {
                player,
                house,
                deadline: GameMs(1),
            },
            HouseEvent::Answered {
                player,
                house,
                agree: true,
            },
            HouseEvent::Lapsed { player, house },
            HouseEvent::Tribute {
                player,
                house,
                adamant: 9000,
            },
            HouseEvent::HeirNamed {
                player,
                candidate: Candidate::Nephew,
            },
            HouseEvent::Succeeded {
                player,
                ruler: "A".to_owned(),
                successor: "B".to_owned(),
                danger: 60,
                seceded: vec!["1:2:3".parse().unwrap()],
                regency_until: None,
            },
            HouseEvent::RegencyEnded { player },
            HouseEvent::Reunited {
                player,
                reunion: Reunion::Voice,
                worlds: Vec::new(),
            },
        ];
        for event in &events {
            let (kind, sentence) = describe(&round, event);
            assert!(!kind.is_empty() && sentence.contains("Lea"), "{sentence}");
        }
    }
}
