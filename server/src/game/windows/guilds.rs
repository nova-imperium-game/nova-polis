//! The windows of the guild (okf/features/missions-guilds.md): the guild
//! with its tabs „Überblick“, „Politik“ and „Missionen“, the detail window of
//! a call for help (`ruf:<id>`, opened with `dtopen`) and the small window
//! „Gildenabgabe“ that the band opens when the fee is due (section 69).

use laravel::time::{SignedDuration, Span, SpanRound, Unit};
use polis_core::guilds::{
    Answer, Consequence, Doctrine, Fee, Guild, GuildId, Happened, Order, Rank, Reply, Rule, Sanction, Share,
    answer_effect, covered, guild_of,
};
use polis_core::missions::{self, capital_adamant};
use polis_core::{Command, GameMs, Param, PlayerId, World};
use serde_json::{Value, json};

use super::missions::{line_of, press, section, tabs};
use super::universe::{Line, grouped};
use super::{Action, Viewer};
use crate::game::Round;
use crate::game::notices::{self, Notice, Sheet};

/// The window keys of the guild.
pub const KEYS: &[&str] = &["gilde", "gilde:", "ruf:", "gabgabe"];

const TABS: &[(&str, &str)] = &[
    ("gilde", "Überblick"),
    ("gilde:pol", "Politik"),
    ("gilde:mis", "Missionen"),
];

/// The window of the fee.
pub const FEE_WINDOW: &str = "gabgabe";

fn guild(world: &World, seat: PlayerId) -> Option<(GuildId, &Guild)> {
    let id = guild_of(world, seat)?;
    world.guilds.get(&id).map(|found| (id, found))
}

fn left(round: &Round, moment: GameMs) -> String {
    notices::left_label(moment.0 - round.game_time().0)
}

/// „47:12“: hours and minutes until `moment`, for the time line.
fn countdown(round: &Round, moment: GameMs) -> String {
    let length = SignedDuration::from_millis((moment.0 - round.game_time().0).max(0));
    let rounding = SpanRound::new().largest(Unit::Hour).smallest(Unit::Minute);
    Span::try_from(length)
        .and_then(|span| span.round(rounding))
        .map_or_else(
            |_| String::new(),
            |span| format!("{}:{:02}", span.get_hours(), span.get_minutes()),
        )
}

fn rank_label(rank: Rank) -> &'static str {
    match rank {
        Rank::Leader => "Leitung",
        Rank::Member => "Mitglied",
        Rank::Candidate => "Anwärter",
    }
}

fn open_calls(round: &Round, found: &Guild, seat: PlayerId) -> Vec<Line> {
    let moment = round.game_time();
    found
        .calls
        .iter()
        .filter(|call| call.caller != seat && call.until > moment)
        .map(|call| {
            let state = call.answers.get(&seat).map_or_else(
                || format!("Erbeten: {} · {}", call.request, left(round, call.until)),
                |answer| answer_label(*answer).to_owned(),
            );
            Line {
                warn: !call.answers.contains_key(&seat),
                buttons: vec![press("Öffnen", "dtopen", format!("ruf:{}", call.id), true)],
                ..line_of(
                    call.title.clone(),
                    format!("Gerufen von {}. {state}", round.name_of(call.caller)),
                )
            }
        })
        .collect()
}

fn answer_label(answer: Answer) -> &'static str {
    match answer {
        Answer::Yes => "Zugesagt.",
        Answer::ForPrice => "Zugesagt gegen Bezahlung.",
        Answer::No => "Abgesagt.",
    }
}

fn head(round: &Round, found: &Guild, seat: PlayerId) -> Line {
    let standing = found.members.get(&seat).map_or(0, |member| member.standing);
    line_of(
        format!("[{}] {}", found.sigil, found.name),
        format!(
            "Lehre: {} · Gildenkasse: {} Adamant · dein Ansehen: {standing} · verlangt {}",
            found.doctrine.label(),
            grouped(found.treasury),
            found.levy.label(&round.settings, round.game_time())
        ),
    )
}

fn overview(world: &World, round: &Round, seat: PlayerId) -> Value {
    let Some((_, found)) = guild(world, seat) else {
        let open = polis_core::research::knows(world, seat, polis_core::research::Tech::Communication3);
        let closed = (!open).then(|| Line {
            buttons: vec![press("Gilde gründen", "gfound", "", false)],
            ..line_of(
                "Gilden öffnen sich erst mit Kommunikation 3",
                "Erst die Satelliten bringen die Stimmen der anderen Reiche.",
            )
        });
        let lines = closed
            .into_iter()
            .chain(world.guilds.iter().map(|(id, other)| Line {
                buttons: vec![press("Beitreten", "gjoin", id.0.to_string(), open)],
                ..line_of(
                    format!("[{}] {}", other.sigil, other.name),
                    format!("Lehre: {} · {} Mitglieder", other.doctrine.label(), other.members.len()),
                )
            }))
            .collect();
        return json!({
            "title": "Gilde",
            "intro": "Du bist in keiner Gilde.",
            "sections": [section("GILDEN DER RUNDE", lines)],
        });
    };
    let members = found
        .members
        .iter()
        .map(|(member_seat, member)| {
            line_of(
                round.name_of(*member_seat),
                format!("{} · Ansehen {}", rank_label(member.rank), member.standing),
            )
        })
        .collect();
    let mut sections = vec![
        section(
            "GILDE",
            vec![Line {
                buttons: vec![press("Austreten", "gleave", "", true)],
                ..head(round, found, seat)
            }],
        ),
        section("RUFE AN DICH", open_calls(round, found, seat)),
        section("MITGLIEDER", members),
    ];
    let league = super::hanse::league(world, round, seat);
    if !league.is_empty() {
        sections.push(section("LIGA", league));
    }
    json!({
        "title": format!("Gilde [{}]", found.sigil),
        "tabs": tabs(TABS, "gilde"),
        "sections": sections,
    })
}

#[expect(clippy::too_many_lines, reason = "one section after the other, as the window reads")]
fn politics(world: &World, round: &Round, seat: PlayerId) -> Option<Value> {
    let (_, found) = guild(world, seat)?;
    let lead = found.leads(seat);
    let moment = round.game_time();
    let doctrines = vec![Line {
        buttons: Doctrine::ALL
            .iter()
            .map(|doctrine| {
                press(
                    doctrine.label(),
                    "gdoc",
                    doctrine.code(),
                    lead && *doctrine != found.doctrine,
                )
            })
            .collect(),
        ..line_of(
            format!("Lehre: {}. {}", found.doctrine.label(), found.doctrine.motto()),
            found.doctrine.text(),
        )
    }];
    let labels: Vec<&str> = Consequence::ALL.iter().map(|consequence| consequence.label()).collect();
    let mut rules = vec![line_of(
        "Das Spiel erzwingt nichts, es zeigt der Gilde nur, was sie sehen kann.",
        format!("Mögliche Folgen: {}.", labels.join(", ")),
    )];
    rules.extend(Rule::ALL.iter().map(|rule| {
        let setting = found.rule(*rule);
        Line {
            buttons: vec![
                press(
                    if setting.holds { "Aufheben" } else { "Einführen" },
                    "grule",
                    rule.code(),
                    lead,
                ),
                press(
                    format!("Folge für {}: {}", rule.label(), setting.consequence.label()),
                    "gcons",
                    rule.code(),
                    lead && setting.holds,
                ),
            ],
            ..line_of(
                format!(
                    "{}: {}",
                    rule.label(),
                    if setting.holds { "gilt" } else { "gilt nicht" }
                ),
                rule.text(),
            )
        }
    }));
    let fees = vec![Line {
        buttons: Fee::ALL
            .iter()
            .map(|levy| {
                press(
                    levy.label(&round.settings, moment),
                    "gfee",
                    levy.code(),
                    lead && *levy != found.levy,
                )
            })
            .collect(),
        ..line_of(
            format!("Die Gilde verlangt {}", found.levy.label(&round.settings, moment)),
            "Angekündigt und fällig gemeldet wird die Abgabe im Band am unteren Rand. Dort entscheidet jedes Mitglied, wie viel es abführt.",
        )
    }];
    let mut book = vec![line_of(
        "Das Kassenbuch zeigt, was ankam, nicht was jemand schuldet.",
        "Ob einer zu wenig zahlt, findet ihr selbst heraus: an seinen Punkten, an seinem Handel, im Gespräch.",
    )];
    book.extend(found.members.iter().map(|(member_seat, member)| {
        let mut paid: Vec<i64> = member.dues.values().rev().filter_map(|owed| owed.paid).collect();
        paid.truncate(1 + 1);
        let shown: Vec<String> = paid.iter().map(|amount| grouped(*amount)).collect();
        line_of(
            round.name_of(*member_seat),
            if shown.is_empty() {
                "noch nichts abgeführt".to_owned()
            } else {
                format!("zuletzt angekommen: {}", shown.join(", davor "))
            },
        )
    }));
    let mut sections = vec![
        section("LEHRE", doctrines),
        section("REGELN UND WAS GESCHIEHT, WENN JEMAND SIE BRICHT", rules),
        section("GILDENABGABE", fees),
        section("KASSENBUCH", book),
    ];
    let flagged: Vec<Line> = found
        .flagged
        .iter()
        .map(|member| {
            let mut buttons: Vec<_> = Consequence::ALL
                .iter()
                .map(|consequence| {
                    press(
                        consequence.label(),
                        "gsan",
                        format!("{}:{}", member.0, consequence.code()),
                        lead,
                    )
                })
                .collect();
            buttons.push(press("Ruhen lassen", "gsan", format!("{}:weg", member.0), lead));
            Line {
                warn: true,
                buttons,
                ..line_of(
                    format!("Die Gildenkasse stimmt nicht: {}", round.name_of(*member)),
                    "Es gibt kein Gericht. Ihr klärt es im Funk, die Leitung entscheidet.",
                )
            }
        })
        .collect();
    if !flagged.is_empty() {
        sections.insert(0, section("IM GILDENFUNK", flagged));
    }
    sections.push(section(
        "WAS DIE GILDE SICH MERKT",
        found
            .memory
            .iter()
            .map(|entry| {
                let whom = entry
                    .about
                    .map_or_else(String::new, |about| format!("{}: ", round.name_of(about)));
                line_of(format!("{whom}{}", entry.text), "")
            })
            .collect(),
    ));
    Some(
        json!({ "title": format!("Gilde [{}]: Politik", found.sigil), "tabs": tabs(TABS, "gilde:pol"), "sections": sections }),
    )
}

fn carried(world: &World, round: &Round, seat: PlayerId) -> Option<Value> {
    let (_, found) = guild(world, seat)?;
    let shared: Vec<Line> = found
        .members
        .keys()
        .flat_map(|member| {
            world.journals.get(member).into_iter().flat_map(move |journal| {
                journal
                    .open
                    .iter()
                    .filter(|(_, open)| open.shared)
                    .map(move |(code, open)| (*member, code.clone(), open.history.len()))
            })
        })
        .map(|(member, code, steps)| Line {
            buttons: if member == seat {
                vec![press("Zur Mission", "dtopen", format!("mis:{code}"), true)]
            } else {
                Vec::new()
            },
            ..line_of(
                missions::mission(&code).map_or(code.as_str(), |mission| mission.title),
                format!("angetragen von {} · Schritt {}", round.name_of(member), steps + 1),
            )
        })
        .collect();
    Some(json!({
        "title": format!("Gilde [{}]: Missionen", found.sigil),
        "tabs": tabs(TABS, "gilde:mis"),
        "sections": [
            section("RUFE AN DICH", open_calls(round, found, seat)),
            section("WAS DIE GILDE GEMEINSAM TRÄGT", shared),
        ],
    }))
}

fn call_window(world: &World, round: &Round, seat: PlayerId, id: u32) -> Option<Value> {
    let (_, found) = guild(world, seat)?;
    let call = found.calls.iter().find(|call| call.id == id)?;
    let moment = round.game_time();
    let caller = round.name_of(call.caller);
    let mut sections = vec![section(
        "RUF DER GILDE",
        vec![
            line_of(
                call.text.clone(),
                format!(
                    "von {caller} · Lehre: {} · {}",
                    found.doctrine.label(),
                    left(round, call.until)
                ),
            ),
            line_of(
                format!("Erbeten von dir: {}", call.request),
                format!("Lohn: {}", call.reward),
            ),
        ],
    )];
    let help = found.rule(Rule::Help);
    let hanse = found.doctrine == Doctrine::Hanse;
    if let Some(answer) = call.answers.get(&seat) {
        sections.push(section(
            "DEINE ANTWORT",
            vec![line_of(answer_label(*answer), "Steht im Gildenfunk und im Protokoll.")],
        ));
    } else if call.caller != seat && call.until > moment {
        let mut choices = vec![Line {
            buttons: vec![press("Zusagen", "gcall", format!("{id}:ja"), true)],
            ..line_of(
                "Zusagen",
                format!("Du schickst, was erbeten ist. {caller} merkt es sich, dein Ansehen steigt."),
            )
        }];
        if hanse {
            choices.push(Line {
                buttons: vec![press("Zusagen gegen Bezahlung", "gcall", format!("{id}:preis"), true)],
                ..line_of(
                    "Gegen Bezahlung",
                    "Du hilfst und nennst deinen Preis. In der Hanse ist das üblich.",
                )
            });
        }
        choices.push(Line {
            buttons: vec![press("Absagen", "gcall", format!("{id}:nein"), true)],
            ..line_of(
                "Absagen",
                if help.holds {
                    format!(
                        "Das bricht eure Regel „{}“. Vorgesehen ist: {}. Ob sie verhängt wird, entscheidet die Leitung.",
                        Rule::Help.label(),
                        help.consequence.label()
                    )
                } else {
                    format!("Niemand muss helfen. {caller} merkt es sich trotzdem.")
                },
            )
        });
        sections.push(section("DEINE MÖGLICHKEITEN", choices));
    }
    let mine = found.members.get(&seat).map_or(0, |member| member.standing);
    let theirs = found.members.get(&call.caller).map_or(0, |member| member.standing);
    let most = round.value(Param::GuildsStandingMax);
    let after = |now: i64, change: i64| {
        let then = (now + change).clamp(0, most);
        format!("{then} ({}{})", if change < 0 { "−" } else { "+" }, change.abs())
    };
    let mut stakes = vec![line_of(
        "Heute",
        format!("{mine} dein Ansehen in der Gilde · {theirs} bei {caller}"),
    )];
    let answers: &[(Answer, &str)] = if hanse {
        &[
            (Answer::Yes, "Zusagen"),
            (Answer::ForPrice, "Gegen Bezahlung"),
            (Answer::No, "Absagen"),
        ]
    } else {
        &[(Answer::Yes, "Zusagen"), (Answer::No, "Absagen")]
    };
    for (answer, label) in answers {
        let (own, other) = answer_effect(found, &round.settings, moment, *answer);
        stakes.push(line_of(
            *label,
            format!(
                "{} dein Ansehen in der Gilde · {} bei {caller}",
                after(mine, own),
                after(theirs, other)
            ),
        ));
    }
    sections.push(section("WAS AUF DEM SPIEL STEHT", stakes));
    Some(json!({ "title": call.title, "sections": sections }))
}

#[expect(clippy::too_many_lines, reason = "one section after the other, as the window reads")]
fn fee_window(world: &World, round: &Round, seat: PlayerId) -> Value {
    let Some((_, found)) = guild(world, seat) else {
        return json!({
            "title": "Gildenabgabe",
            "sections": [section("GILDENABGABE", vec![line_of("Du bist in keiner Gilde. Niemand verlangt eine Abgabe.", "")])],
        });
    };
    let moment = round.game_time();
    let mut sections = vec![section("GILDE", vec![head(round, found, seat)])];
    let Some(member) = found.members.get(&seat) else {
        return json!({ "title": "Gildenabgabe", "sections": sections });
    };
    if member.asked {
        let short = grouped(member.short);
        sections.push(section(
            "IM GILDENFUNK",
            vec![
                Line {
                    warn: true,
                    ..line_of(
                        "„In der Kasse fehlt dein Anteil. Was ist los?“",
                        "Alle Mitglieder lesen mit. Ein Gericht gibt es nicht: Was du jetzt sagst, entscheidet, was die Gilde tut.",
                    )
                },
                Line {
                    buttons: vec![press("Nachzahlen", "greply", "nach", true)],
                    ..line_of("Nachzahlen", format!("{short} Adamant gehen in die Kasse. Die Sache ist erledigt, dein Ansehen erholt sich."))
                },
                Line {
                    buttons: vec![press("Erklären: Meine Routen wurden geplündert", "greply", "erkl", true)],
                    ..line_of(
                        "Erklären",
                        if member.excused {
                            "Das hast du schon einmal gesagt. Man wird dir kaum glauben."
                        } else {
                            "Einmal nimmt die Gilde das hin. Sie schaut danach genauer hin."
                        },
                    )
                },
                Line {
                    buttons: vec![press("Schweigen", "greply", "schw", true)],
                    ..line_of("Schweigen", "Die Gilde wertet das als Eingeständnis. Die Leitung entscheidet über eine Sanktion.")
                },
            ],
        ));
    }
    let rule = found.rule(Rule::Fee);
    let consequence = if rule.holds {
        format!("Wer zu wenig zahlt und auffällt: {}.", rule.consequence.label())
    } else {
        "Es gibt keine Regel, die das Zahlen verlangt. Die Gilde merkt es sich trotzdem.".to_owned()
    };
    let current = member.dues.values().rev().find(|owed| owed.paid.is_none());
    match current {
        Some(owed) if owed.from <= moment => {
            let amount = owed.amount;
            let half = Share::Half.portion(amount, &round.settings, moment);
            sections.push(section(
                "FÄLLIG",
                vec![line_of(
                    format!("Fällig: {} Adamant", grouped(amount)),
                    format!(
                        "{} · Die Gilde sieht nur, was in ihrer Kasse ankommt. Was du schuldest, weißt nur du. {consequence}",
                        left(round, owed.until)
                    ),
                )],
            ));
            sections.push(section(
                "DEINE MÖGLICHKEITEN",
                vec![
                    Line {
                        buttons: vec![press("Alles abführen", "gpay", Share::Full.code(), true)],
                        ..line_of(
                            "Alles abführen",
                            format!("{} Adamant gehen in die Gildenkasse. Niemand hat etwas gegen dich in der Hand, dein Ansehen bleibt.", grouped(amount)),
                        )
                    },
                    Line {
                        buttons: vec![press("Die Hälfte abführen", "gpay", Share::Half.code(), true)],
                        ..line_of(
                            "Die Hälfte abführen",
                            format!("Du behältst {} Adamant. Auf Dauer fällt das auf: eine Frage im Gildenfunk, danach Verwarnung oder Strafzahlung, wie die Leitung entscheidet.", grouped(amount - half)),
                        )
                    },
                    Line {
                        buttons: vec![press("Nichts abführen", "gpay", Share::Nothing.code(), true)],
                        ..line_of(
                            "Nichts abführen",
                            "Du behältst alles. Das fällt schnell auf. Rechne mit einer Frage im Gildenfunk und weniger Ansehen.",
                        )
                    },
                ],
            ));
        }
        Some(owed) => sections.push(section(
            "ANGEKÜNDIGT",
            vec![line_of(
                format!("Angekündigt: {} Adamant", grouped(owed.amount)),
                format!(
                    "fällig in {} h · Sorge dafür, dass genug auf der Hauptwelt liegt. Wenn die Abgabe fällig wird, meldet es das Band, und du entscheidest hier. {consequence}",
                    countdown(round, owed.from)
                ),
            )],
        )),
        None => sections.push(section(
            "GILDENABGABE",
            vec![line_of("Gerade ist nichts angekündigt.", consequence)],
        )),
    }
    json!({ "title": "Gildenabgabe", "sections": sections })
}

/// What a window of the guild shows.
#[must_use]
pub fn view(viewer: Viewer<'_>, window_key: &str, _argument: Option<&str>) -> Option<Value> {
    let world = viewer.round.world_now();
    let (round, seat) = (viewer.round, viewer.seat);
    match window_key {
        "gilde" => Some(overview(&world, round, seat)),
        "gilde:pol" => politics(&world, round, seat),
        "gilde:mis" => carried(&world, round, seat),
        FEE_WINDOW => Some(fee_window(&world, round, seat)),
        _ => {
            let id = window_key.strip_prefix("ruf:")?.parse().ok()?;
            call_window(&world, round, seat, id)
        }
    }
}

/// The command of an action in a guild window.
#[must_use]
pub fn action(viewer: Viewer<'_>, action: Action<'_>) -> Option<Result<Command, String>> {
    let player = viewer.seat;
    let argument = action.argument;
    let unknown = || format!("Unbekannt: {argument}");
    let order = match action.name {
        "gjoin" => argument
            .parse()
            .map(|id| Order::Join {
                player,
                guild: GuildId(id),
            })
            .map_err(|_| unknown()),
        "gleave" => Ok(Order::Leave { player }),
        "gdoc" => Doctrine::from_code(argument)
            .map(|doctrine| Order::SetDoctrine { player, doctrine })
            .ok_or_else(unknown),
        "grule" => Rule::from_code(argument)
            .map(|rule| {
                let holds = !current_guild(viewer).is_some_and(|found| found.rule(rule).holds);
                Order::SetRule { player, rule, holds }
            })
            .ok_or_else(unknown),
        "gcons" => Rule::from_code(argument)
            .map(|rule| {
                let consequence =
                    current_guild(viewer).map_or(Consequence::Warning, |found| found.rule(rule).consequence.next());
                Order::SetConsequence {
                    player,
                    rule,
                    consequence,
                }
            })
            .ok_or_else(unknown),
        "gfee" => Fee::from_code(argument)
            .map(|levy| Order::SetFee { player, levy })
            .ok_or_else(unknown),
        "gpay" => Share::from_code(argument)
            .map(|share| Order::Pay { player, share })
            .ok_or_else(unknown),
        "greply" => match argument {
            "nach" => Ok(Reply::PayRest),
            "erkl" => Ok(Reply::Explain),
            "schw" => Ok(Reply::Silence),
            _ => Err(unknown()),
        }
        .map(|reply| Order::Reply { player, reply }),
        "gsan" => sanction(player, argument).ok_or_else(unknown),
        "gcall" => call_answer(player, argument).ok_or_else(unknown),
        _ => return None,
    };
    Some(order.map(Command::Guild))
}

fn current_guild(viewer: Viewer<'_>) -> Option<&Guild> {
    let id = guild_of(&viewer.round.world, viewer.seat)?;
    viewer.round.world.guilds.get(&id)
}

fn sanction(player: PlayerId, argument: &str) -> Option<Order> {
    let (member, what) = argument.split_once(':')?;
    let member = PlayerId(member.parse().ok()?);
    let sanction = if what == "weg" {
        Sanction::LookAway
    } else {
        Sanction::Apply(Consequence::from_code(what)?)
    };
    Some(Order::Sanction {
        player,
        member,
        sanction,
    })
}

fn call_answer(player: PlayerId, argument: &str) -> Option<Order> {
    let (call, what) = argument.split_once(':')?;
    let answer = match what {
        "ja" => Answer::Yes,
        "preis" => Answer::ForPrice,
        "nein" => Answer::No,
        _ => return None,
    };
    Some(Order::Answer {
        player,
        call: call.parse().ok()?,
        answer,
    })
}

fn notice(notice_key: String, sheet: Sheet, decision: bool, title: String, stake: String, window: &str) -> Notice {
    Notice {
        key: notice_key,
        sheet,
        decision,
        urgent: false,
        title,
        stake,
        deadline: None,
        happened: None,
        window: Some(window.to_owned()),
        category: Some("Gilde".to_owned()),
        ..Notice::default()
    }
}

/// What the guild tells a player in the band: the fee announced and due,
/// the question in the radio, calls for help, members the leadership must
/// decide about, and what the guild did.
#[must_use]
#[expect(clippy::too_many_lines, reason = "one section after the other, as the window reads")]
pub fn notices(round: &Round, seat: PlayerId) -> Vec<Notice> {
    // Only a command makes a member; without a guild there is nothing to
    // show, and copying the world costs milliseconds at 2,000 players.
    if guild_of(&round.world, seat).is_none() {
        return Vec::new();
    }
    let world = round.world_now();
    let Some((_, found)) = guild(&world, seat) else {
        return Vec::new();
    };
    let moment = round.game_time();
    let mut shown = Vec::new();
    if let Some(member) = found.members.get(&seat) {
        for (period, owed) in &member.dues {
            let amount = grouped(owed.amount);
            match owed.paid {
                None if owed.from <= moment => shown.push(Notice {
                    deadline: Some(owed.until),
                    ..notice(
                        format!("gilde:abgabe:{period}"),
                        Sheet::Needs,
                        true,
                        format!("Gildenabgabe fällig: {amount} Adamant"),
                        format!(
                            "[{}] erwartet deinen Anteil. Du entscheidest, wie viel ankommt",
                            found.sigil
                        ),
                        FEE_WINDOW,
                    )
                }),
                None => shown.push(Notice {
                    deadline: Some(owed.from),
                    ..notice(
                        format!("gilde:angekuendigt:{period}"),
                        Sheet::Timeline,
                        false,
                        format!("Gildenabgabe wird fällig: {amount} Adamant"),
                        format!(
                            "[{}] verlangt {} · fällig in {} · {}",
                            found.sigil,
                            found.levy.label(&round.settings, moment),
                            countdown(round, owed.from),
                            if covered(&world, seat, owed.amount) {
                                "gedeckt: genug Adamant auf der Hauptwelt".to_owned()
                            } else {
                                format!(
                                    "nicht gedeckt: auf der Hauptwelt liegen nur {} Adamant",
                                    grouped(capital_adamant(&world, seat))
                                )
                            }
                        ),
                        FEE_WINDOW,
                    )
                }),
                Some(paid) => shown.push(Notice {
                    happened: Some(owed.until.min(moment)),
                    ..notice(
                        format!("gilde:abgefuehrt:{period}"),
                        Sheet::Timeline,
                        false,
                        if paid > 0 {
                            format!("Gildenabgabe abgeführt: {} Adamant", grouped(paid))
                        } else {
                            "Gildenabgabe nicht abgeführt".to_owned()
                        },
                        if paid < owed.amount {
                            format!("Fällig waren {amount}. Die Gilde sieht nur, was ankam")
                        } else {
                            format!("In die Kasse von [{}]", found.sigil)
                        },
                        FEE_WINDOW,
                    )
                }),
            }
        }
        if member.asked {
            shown.push(Notice {
                urgent: true,
                ..notice(
                    "gilde:frage".to_owned(),
                    Sheet::Needs,
                    true,
                    "Die Gilde fragt im Funk nach deiner Abgabe".to_owned(),
                    "Alle lesen mit. Zahl nach, erkläre dich oder schweig".to_owned(),
                    FEE_WINDOW,
                )
            });
        }
    }
    if found.leads(seat) {
        for member in &found.flagged {
            shown.push(notice(
                format!("gilde:verdacht:{}", member.0),
                Sheet::Needs,
                true,
                format!("Die Gildenkasse stimmt nicht: {}", round.name_of(*member)),
                "Die Leitung muss entscheiden".to_owned(),
                "gilde:pol",
            ));
        }
    }
    for call in found
        .calls
        .iter()
        .filter(|call| call.caller != seat && call.until > moment && !call.answers.contains_key(&seat))
    {
        shown.push(Notice {
            deadline: Some(call.until),
            ..notice(
                format!("gilde:ruf:{}", call.id),
                Sheet::Needs,
                true,
                format!("{} ruft die Gilde: {}", round.name_of(call.caller), call.title),
                format!("Erbeten von dir: {}", call.request),
                &format!("ruf:{}", call.id),
            )
        });
    }
    for entry in found.memory.iter().filter(|entry| entry.about == Some(seat)) {
        shown.push(Notice {
            happened: Some(entry.moment),
            ..notice(
                format!("gilde:funk:{}:{}", entry.moment.0, entry.text),
                Sheet::Radio,
                false,
                "Aus der Gilde".to_owned(),
                entry.text.clone(),
                FEE_WINDOW,
            )
        });
    }
    shown
}

/// Who acted in a guild event.
#[must_use]
pub fn actor(happened: &Happened) -> PlayerId {
    match happened {
        Happened::Founded { player, .. }
        | Happened::Joined { player, .. }
        | Happened::Left { player, .. }
        | Happened::Politics { player, .. }
        | Happened::Paid { player, .. }
        | Happened::Replied { player, .. }
        | Happened::Sanctioned { player, .. }
        | Happened::Called { player, .. }
        | Happened::Answered { player, .. } => *player,
    }
}

/// The German sentence of a guild event, for the log.
#[must_use]
pub fn describe(round: &Round, happened: &Happened) -> String {
    let name = round.name_of(actor(happened));
    let guild_name = |id: &GuildId| {
        round
            .world
            .guilds
            .get(id)
            .map_or_else(|| format!("Gilde {}", id.0), |found| found.name.clone())
    };
    match happened {
        Happened::Founded { name: title, .. } => format!("{name} gründet die Gilde {title}"),
        Happened::Joined { guild, .. } => format!("{name} tritt {} bei", guild_name(guild)),
        Happened::Left { guild, .. } => format!("{name} verlässt {}", guild_name(guild)),
        Happened::Politics { text, .. } => format!("{name} (Gildenleitung): {text}"),
        Happened::Paid { owed, paid, .. } => format!(
            "{name} führt {} von {} Adamant Gildenabgabe ab",
            grouped(*paid),
            grouped(*owed)
        ),
        Happened::Replied { reply, .. } => format!(
            "{name} antwortet im Gildenfunk: {}",
            match reply {
                Reply::PayRest => "zahlt nach",
                Reply::Explain => "erklärt sich",
                Reply::Silence => "schweigt",
            }
        ),
        Happened::Sanctioned { member, sanction, .. } => format!(
            "{name} entscheidet über {}: {}",
            round.name_of(*member),
            match sanction {
                Sanction::Apply(consequence) => consequence.label(),
                Sanction::LookAway => "ruhen lassen",
            }
        ),
        Happened::Called { title, .. } => format!("{name} ruft die Gilde: {title}"),
        Happened::Answered { call, answer, .. } => {
            format!("{name} antwortet auf Ruf {call}: {}", answer_label(*answer))
        }
    }
}

#[cfg(test)]
mod tests {
    use polis_core::{Event, EventKind, GameMs, Settings};

    use super::*;

    fn round() -> Round {
        let mut round = Round::for_tests();
        round.clock.frozen = Some(GameMs(0));
        let settings = Settings::defaults();
        for name in ["Lea", "Gorrim"] {
            round
                .world
                .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        for seat in 1..=3 {
            polis_core::research::teach(
                &mut round.world,
                PlayerId(seat),
                polis_core::research::Tech::Communication3,
            );
        }
        let found = Order::Found {
            player: PlayerId(1),
            name: "Eisenbund".to_owned(),
            sigil: "EIS".to_owned(),
            doctrine: Doctrine::Schwurbund,
        };
        round.world.apply(&settings, GameMs(0), &Command::Guild(found)).unwrap();
        let join = Order::Join {
            player: PlayerId(2),
            guild: GuildId(1),
        };
        round.world.apply(&settings, GameMs(0), &Command::Guild(join)).unwrap();
        let call = Order::Call {
            player: PlayerId(2),
            title: "Der Kaltmark-Konvoi".to_owned(),
            text: "Gorrim will einen Konvoi abfangen.".to_owned(),
            request: "Abfangjäger".to_owned(),
            reward: "Beute".to_owned(),
        };
        round.world.apply(&settings, GameMs(0), &Command::Guild(call)).unwrap();
        round
    }

    #[test]
    fn politics_names_doctrine_rules_consequences_and_fee() {
        let round = round();
        let viewer = Viewer {
            round: &round,
            seat: PlayerId(1),
        };
        let text = view(viewer, "gilde:pol", None).unwrap().to_string();
        for fact in [
            "Lehre: Schwurbund",
            "Hilferufen folgen",
            "Verwarnung, Strafzahlung, Rangverlust, Ausschluss",
            "1 % aller Einnahmen",
            "Das Spiel erzwingt nichts",
            "Folge für Hilferufen folgen: Rangverlust",
        ] {
            assert!(text.contains(fact), "{fact}");
        }
        let action = Action {
            window: "gilde:pol",
            name: "gcons",
            argument: "hilfe",
        };
        assert_eq!(
            super::action(viewer, action),
            Some(Ok(Command::Guild(Order::SetConsequence {
                player: PlayerId(1),
                rule: Rule::Help,
                consequence: Consequence::Expulsion,
            })))
        );
    }

    #[test]
    fn a_realm_without_kommunikation_3_cannot_found_or_join() {
        let mut round = round();
        let settings = Settings::defaults();
        round
            .world
            .apply(
                &settings,
                GameMs(0),
                &Command::Join {
                    name: "Torvik".to_owned(),
                },
            )
            .unwrap();
        let first = view(
            Viewer {
                round: &round,
                seat: PlayerId(4),
            },
            "gilde",
            None,
        )
        .unwrap()
        .to_string();
        assert!(first.contains("Gilden öffnen sich erst mit Kommunikation 3"), "{first}");
        assert!(first.contains("Gilde gründen"), "{first}");
        let flags = |text: &str| text.matches("\"enabled\":false").count();
        assert!(flags(&first) >= 2, "found and join are disabled: {first}");
        polis_core::research::teach(
            &mut round.world,
            PlayerId(4),
            polis_core::research::Tech::Communication3,
        );
        let open = view(
            Viewer {
                round: &round,
                seat: PlayerId(4),
            },
            "gilde",
            None,
        )
        .unwrap()
        .to_string();
        assert!(!open.contains("Gilden öffnen sich erst"), "{open}");
        assert_eq!(flags(&open), 0, "{open}");
    }

    #[test]
    fn a_call_shows_what_each_answer_does() {
        let round = round();
        let viewer = Viewer {
            round: &round,
            seat: PlayerId(1),
        };
        let text = view(viewer, "ruf:1", None).unwrap().to_string();
        assert!(text.contains("Erbeten von dir: Abfangjäger"), "{text}");
        assert!(text.contains("66 (+6) dein Ansehen"), "{text}");
        assert!(text.contains("noch 2 T"));
        let found = notices(&round, PlayerId(1));
        assert_eq!(found[0].window.as_deref(), Some("ruf:1"));
        assert!(notices(&round, PlayerId(2)).is_empty(), "no call to oneself");
    }

    /// Presses a button of a guild window and plays its command; the refusal
    /// or the reason, empty when it was played.
    fn press_button(round: &mut Round, seat: u32, button: (&str, &str, &str), events: &mut Vec<Event>) -> String {
        let (window, name, argument) = button;
        let viewer = Viewer {
            round: &*round,
            seat: PlayerId(seat),
        };
        let command = super::action(viewer, Action { window, name, argument }).expect("a guild action");
        let moment = round.game_time();
        match command {
            Ok(command) => match round.world.apply(&round.settings, moment, &command) {
                Ok(mut new) => {
                    events.append(&mut new);
                    String::new()
                }
                Err(refusal) => refusal.to_string(),
            },
            Err(reason) => reason,
        }
    }

    fn show_everything(round: &Round) -> usize {
        let mut shown = 0;
        for seat in 1..=3 {
            let viewer = Viewer {
                round,
                seat: PlayerId(seat),
            };
            for key in ["gilde", "gilde:pol", "gilde:mis", "gabgabe", "ruf:1", "ruf:9", "ruf:x"] {
                shown += usize::from(view(viewer, key, None).is_some());
            }
            shown += notices(round, PlayerId(seat)).len();
        }
        shown
    }

    #[test]
    #[expect(clippy::too_many_lines, reason = "one long story, step after step")]
    fn two_weeks_of_a_guild_are_shown_played_and_logged() {
        let mut round = round();
        let settings = Settings::defaults();
        round
            .world
            .apply(
                &settings,
                GameMs(0),
                &Command::Join {
                    name: "Torvik".to_owned(),
                },
            )
            .unwrap();
        let mut events = Vec::new();
        let outsider = view(
            Viewer {
                round: &round,
                seat: PlayerId(3),
            },
            "gilde",
            None,
        )
        .unwrap();
        assert!(outsider.to_string().contains("Du bist in keiner Gilde"));
        assert!(
            view(
                Viewer {
                    round: &round,
                    seat: PlayerId(3)
                },
                "gilde:pol",
                None
            )
            .is_none()
        );
        assert_eq!(press_button(&mut round, 3, ("gilde", "gjoin", "1"), &mut events), "");
        for unknown in [
            ("gdoc", "x"),
            ("grule", "x"),
            ("gcons", "x"),
            ("gfee", "x"),
            ("gpay", "x"),
            ("greply", "x"),
            ("gsan", "x"),
            ("gsan", "2:x"),
            ("gcall", "x"),
            ("gcall", "1:x"),
            ("gjoin", "x"),
        ] {
            let reason = press_button(&mut round, 1, ("gilde", unknown.0, unknown.1), &mut events);
            assert!(reason.starts_with("Unbekannt"), "{unknown:?} {reason}");
        }
        let viewer = Viewer {
            round: &round,
            seat: PlayerId(1),
        };
        assert!(
            super::action(
                viewer,
                Action {
                    window: "gilde",
                    name: "nix",
                    argument: ""
                }
            )
            .is_none()
        );
        for (seat, button) in [
            (1, ("gilde:pol", "gdoc", "frei")),
            (1, ("gilde:pol", "gdoc", "bund")),
            (1, ("gilde:pol", "grule", "meld")),
            (1, ("gilde:pol", "grule", "meld")),
            (1, ("gilde:pol", "gcons", "abgabe")),
            (1, ("gilde:pol", "gfee", "tausch")),
            (1, ("gilde:pol", "gfee", "ein")),
            (3, ("ruf:1", "gcall", "1:ja")),
            (1, ("ruf:1", "gcall", "1:nein")),
        ] {
            assert_eq!(press_button(&mut round, seat, button, &mut events), "", "{button:?}");
        }
        let step = i64::try_from(SignedDuration::from_hours(3).as_millis()).unwrap();
        let mut shown = 0;
        for steps in 0..=16 * 8 {
            round.clock.frozen = Some(GameMs(steps * step));
            shown += show_everything(&round);
            for (seat, share, reply) in [(1, "alles", "nach"), (2, "nichts", "schw"), (3, "haelfte", "erkl")] {
                press_button(&mut round, seat, (FEE_WINDOW, "gpay", share), &mut events);
                press_button(&mut round, seat, (FEE_WINDOW, "greply", reply), &mut events);
            }
            let flagged: Vec<PlayerId> = round.world.guilds[&GuildId(1)].flagged.iter().copied().collect();
            for member in flagged {
                let what = if member == PlayerId(2) { "straf" } else { "weg" };
                press_button(
                    &mut round,
                    1,
                    ("gilde:pol", "gsan", &format!("{}:{what}", member.0)),
                    &mut events,
                );
            }
        }
        assert!(shown > 0);
        let kinds: Vec<String> = events
            .iter()
            .filter_map(|event| match &event.kind {
                EventKind::Guild(happened) => {
                    let sentence = describe(&round, happened);
                    assert!(sentence.starts_with(&round.name_of(actor(happened))), "{sentence}");
                    sentence.split_whitespace().nth(1).map(str::to_owned)
                }
                _ => None,
            })
            .collect();
        for verb in ["tritt", "führt", "antwortet", "entscheidet"] {
            assert!(kinds.iter().any(|kind| kind == verb), "{verb} in {kinds:?}");
        }
        assert_eq!(press_button(&mut round, 3, ("gilde", "gleave", ""), &mut events), "");
        assert_eq!(press_button(&mut round, 1, ("gilde", "gleave", ""), &mut events), "");
        assert_eq!(round.world.guilds[&GuildId(1)].members.len(), 1);
        shown = show_everything(&round);
        assert!(shown > 0);
    }

    #[test]
    fn the_countdown_reads_hours_and_minutes() {
        let mut round = Round::for_tests();
        round.clock.frozen = Some(GameMs(0));
        let hours = SignedDuration::from_hours(47) + SignedDuration::from_mins(5);
        let moment = GameMs(i64::try_from(hours.as_millis()).unwrap());
        assert_eq!(countdown(&round, moment), "47:05");
    }
}
