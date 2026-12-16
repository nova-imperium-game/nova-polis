//! The window of the joint attack (`verband`, okf/features/fleets-battle.md,
//! „Joint attack“): the lobby of the player's joint attack with who sends
//! what, the own strength, the arrival, the strength of the target and a
//! forecast, the other joint attacks to join, and the button „Im Verband“
//! in the window of an attack (`angriff:<g:s:p>`) that opens one.

use std::collections::BTreeMap;

use polis_core::fleets::union::{Union, UnionCommand};
use polis_core::fleets::{Fleet, FleetCommand, Task};
use polis_core::universe::PER_MILLE;
use polis_core::{Command, Param, Place, PlayerId};
use serde_json::{Value, json};

use super::fleets::{Look, button, line, noted, outcome_label, percent, section, sighting_lines};
use super::universe::{Line, grouped};
use super::{Action, Viewer};
use crate::game::notices::{largest_unit, left_label};

/// The window keys: the lobby and the attack window, where one is opened.
pub const KEYS: &[&str] = &["verband", "angriff:"];

/// The key of the lobby.
const WINDOW: &str = "verband";
/// Open a joint attack with a fleet (`data-a` = fleet), in `angriff:<g:s:p>`.
pub const FORM: &str = "verband-bilden";
/// Add a fleet (`data-a` = `<union>:<fleet>`).
pub const JOIN: &str = "verband-beitreten";
/// Report ready or take it back (`data-a` = `<union>:ja|nein`).
pub const READY: &str = "verband-bereit";
/// Start (`data-a` = union).
pub const START: &str = "verband-starten";
/// Leave (`data-a` = union).
pub const LEAVE: &str = "verband-verlassen";
/// The code of ready in `data-a`.
const YES: &str = "ja";
/// The code of not ready in `data-a`.
const NO: &str = "nein";

/// The joint attack `seat` is part of.
fn own_union<'look>(look: &'look Look<'_>) -> Option<(u32, &'look Union)> {
    look.navy()
        .unions
        .iter()
        .find(|(_, union)| union.members.contains_key(&look.seat))
        .map(|(id, union)| (*id, union))
}

/// All fleets of a joint attack as one, for the forecast and the totals.
fn merged(look: &Look<'_>, union: &Union) -> Option<Fleet> {
    let navy = look.navy();
    let mut fleets = union.fleets().filter_map(|id| navy.fleets.get(&id));
    let mut whole = fleets.next()?.clone();
    for fleet in fleets {
        for (model, many) in &fleet.ships {
            *whole.ships.entry(*model).or_default() += many;
        }
    }
    Some(whole)
}

fn member_attack(look: &Look<'_>, union: &Union, player: PlayerId) -> i64 {
    let navy = look.navy();
    union
        .members
        .get(&player)
        .into_iter()
        .flat_map(|member| member.fleets.iter())
        .filter_map(|id| navy.fleets.get(id))
        .map(|fleet| navy.attack(fleet, look.rules()))
        .sum()
}

/// The time until the slowest fleet arrives, if it left now.
fn slowest(look: &Look<'_>, union: &Union) -> i64 {
    let navy = look.navy();
    union
        .fleets()
        .filter_map(|id| navy.fleets.get(&id))
        .map(|fleet| navy.flight(fleet, union.target, &look.world.universe, look.rules()).0)
        .max()
        .unwrap_or_default()
}

fn member_lines(look: &Look<'_>, union: &Union) -> Vec<Line> {
    let navy = look.navy();
    let total: i64 = union
        .members
        .keys()
        .map(|player| member_attack(look, union, *player))
        .sum();
    union
        .members
        .iter()
        .map(|(player, member)| {
            let names: Vec<String> = member
                .fleets
                .iter()
                .filter_map(|id| navy.fleets.get(id))
                .map(|fleet| format!("{} ({} Schiffe)", fleet.name, grouped(fleet.size())))
                .collect();
            let attack = member_attack(look, union, *player);
            let speaker = if *player == look.seat {
                "Du".to_owned()
            } else {
                look.round.name_of(*player)
            };
            let state = if union.arrive.is_some() {
                "unterwegs"
            } else if member.ready {
                "bereit"
            } else {
                "wartet"
            };
            let role = if *player == union.leader { ", Leitung" } else { "" };
            noted(
                format!("{speaker}{role}: {}", names.join(", ")),
                format!(
                    "Angriff {} · Anteil {} · {state}",
                    grouped(attack),
                    percent(attack.saturating_mul(PER_MILLE) / total.max(1))
                ),
            )
        })
        .collect()
}

fn target_lines(look: &Look<'_>, union: &Union) -> Vec<Line> {
    let navy = look.navy();
    let rules = look.rules();
    let seen = navy
        .sightings
        .get(&look.seat)
        .and_then(|known| known.get(&union.target));
    let ours = member_attack(look, union, look.seat);
    let whole = merged(look, union);
    let total = whole.as_ref().map_or(0, |fleet| navy.attack(fleet, rules));
    let ships = whole.as_ref().map_or(0, Fleet::size);
    let mut lines = vec![
        line(format!("Eigene Stärke: Angriff {}", grouped(ours))),
        line(format!(
            "Verband gesamt: Angriff {}, {} Schiffe, {} von {} Flotten",
            grouped(total),
            grouped(ships),
            union.fleets().count(),
            rules.value(Param::FleetsUnionFleetsMax)
        )),
        line(match union.arrive {
            Some(arrive) => format!("Ankunft am Ziel {}", left_label(arrive.0 - look.moment())),
            None => format!(
                "Ankunft in {} nach dem Start: die langsamste Flotte bestimmt sie",
                largest_unit(slowest(look, union))
            ),
        }),
    ];
    lines.extend(sighting_lines(look, union.target, seen));
    lines.push(line(match (seen, whole.as_ref()) {
        (Some(seen), Some(all)) => {
            let guess = navy.forecast(all, seen, rules);
            format!(
                "Prognose: {} nach {} Runden, {} Schiffe verloren",
                outcome_label(guess.outcome),
                guess.rounds,
                grouped(guess.lost)
            )
        }
        _ => "Prognose: offen, ohne Bericht über das Ziel".to_owned(),
    }));
    lines
}

fn action_line(look: &Look<'_>, id: u32, union: &Union) -> Line {
    let mut buttons = Vec::new();
    if union.arrive.is_none() {
        let ready = union.members.get(&look.seat).is_some_and(|member| member.ready);
        buttons.push(if ready {
            button("Bereitschaft zurücknehmen", READY, format!("{id}:{NO}"), true)
        } else {
            button("Bereit melden", READY, format!("{id}:{YES}"), true)
        });
        if union.leader == look.seat {
            buttons.push(button("Verband starten", START, id.to_string(), union.all_ready()));
        }
        buttons.push(button("Verlassen", LEAVE, id.to_string(), true));
    }
    let waiting: Vec<String> = union
        .members
        .iter()
        .filter(|(_, member)| !member.ready)
        .map(|(player, _)| look.round.name_of(*player))
        .collect();
    Line {
        text: if union.arrive.is_some() {
            "Der Verband ist unterwegs.".to_owned()
        } else if waiting.is_empty() {
            "Alle sind bereit.".to_owned()
        } else {
            format!("Warte auf {}", waiting.join(", "))
        },
        note: None,
        warn: false,
        buttons,
    }
}

/// Own idle fleets that are free for a joint attack on `target`.
fn free_fleets<'look>(look: &'look Look<'_>, target: Place) -> Vec<(u32, &'look Fleet)> {
    let navy = look.navy();
    navy.fleets_of(look.seat)
        .filter(|(id, fleet)| {
            fleet.task == Task::Idle
                && fleet.size() > 0
                && fleet.place != target
                && !navy
                    .unions
                    .values()
                    .any(|union| union.fleets().any(|in_union| in_union == **id))
        })
        .map(|(id, fleet)| (*id, fleet))
        .collect()
}

fn browse_lines(look: &Look<'_>) -> Vec<Line> {
    let others: Vec<Line> = look
        .navy()
        .unions
        .iter()
        .filter(|(_, union)| union.arrive.is_none() && union.leader != look.seat)
        .filter(|(_, union)| {
            look.world
                .universe
                .planets
                .get(&union.target)
                .is_some_and(|planet| planet.owner != Some(look.seat))
        })
        .map(|(id, union)| Line {
            text: format!(
                "„{}“ gegen {} [{}] · Leitung {}",
                union.name,
                look.world_name(union.target),
                union.target,
                look.round.name_of(union.leader)
            ),
            note: Some(format!(
                "{} Spieler, {} Flotten",
                union.members.len(),
                union.fleets().count()
            )),
            warn: false,
            buttons: free_fleets(look, union.target)
                .into_iter()
                .map(|(fleet, found)| {
                    button(
                        format!("Beitreten mit {}", found.name),
                        JOIN,
                        format!("{id}:{fleet}"),
                        true,
                    )
                })
                .collect(),
        })
        .collect();
    if others.is_empty() {
        vec![line("Kein anderer Verband sammelt sich gerade.")]
    } else {
        others
    }
}

fn lobby(look: &Look<'_>) -> Value {
    let mut sections = Vec::new();
    let title = if let Some((id, union)) = own_union(look) {
        let leader = if union.leader == look.seat {
            "dir".to_owned()
        } else {
            look.round.name_of(union.leader)
        };
        sections.push(section(
            "VERBAND",
            vec![
                line(format!(
                    "Sturmangriff auf {} [{}] · Leitung bei {leader}",
                    look.world_name(union.target),
                    union.target
                )),
                line(format!(
                    "{} von {} Spielern",
                    union.members.len(),
                    look.rules().value(Param::FleetsUnionPlayersMax)
                )),
            ],
        ));
        sections.push(section("TEILNEHMER – WER SCHICKT WAS", member_lines(look, union)));
        sections.push(section("ZIEL", target_lines(look, union)));
        sections.push(section("START", vec![action_line(look, id, union)]));
        format!("Verband „{}“", union.name)
    } else {
        sections.push(section(
            "VERBAND",
            vec![line(
                "Du bist in keinem Verband. Öffne einen im Fenster eines Angriffs mit „Im Verband“ oder tritt unten einem bei.",
            )],
        ));
        "Verbandsangriff".to_owned()
    };
    sections.push(section("VERBÄNDE DURCHSTÖBERN", browse_lines(look)));
    json!({ "title": title, "sections": sections })
}

/// The lobby; the attack window belongs to the fleets.
#[must_use]
pub fn view(viewer: Viewer<'_>, window_key: &str, _argument: Option<&str>) -> Option<Value> {
    (window_key == WINDOW).then(|| lobby(&Look::new(viewer)))
}

/// The button „Im Verband“ for each fleet of the attack window.
#[must_use]
pub(super) fn form_buttons(look: &Look<'_>, target: Place) -> BTreeMap<u32, super::universe::Button> {
    free_fleets(look, target)
        .into_iter()
        .map(|(id, _)| (id, button("Im Verband", FORM, id.to_string(), true)))
        .collect()
}

fn pair(argument: &str) -> Option<(u32, &str)> {
    let (union, rest) = argument.split_once(':')?;
    Some((union.parse().ok()?, rest))
}

/// The actions of the joint attack.
#[must_use]
pub fn action(viewer: Viewer<'_>, action: Action<'_>) -> Option<Result<Command, String>> {
    let player = viewer.seat;
    let unknown = || format!("Unbekannte Angabe: {}", action.argument);
    let number = || action.argument.parse::<u32>().map_err(|_| unknown());
    let command = match action.name {
        FORM => {
            let target: Place = action.window.strip_prefix("angriff:")?.parse().ok()?;
            let name = format!(
                "Sturm auf {}",
                viewer
                    .round
                    .world
                    .universe
                    .planets
                    .get(&target)
                    .map_or_else(|| target.to_string(), |planet| planet.name.clone())
            );
            number().map(|fleet| UnionCommand::Form {
                player,
                name,
                target,
                fleet,
            })
        }
        JOIN => pair(action.argument)
            .and_then(|(union, fleet)| Some((union, fleet.parse().ok()?)))
            .map(|(union, fleet)| UnionCommand::Join { player, union, fleet })
            .ok_or_else(unknown),
        READY => pair(action.argument)
            .and_then(|(union, code)| match code {
                YES => Some((union, true)),
                NO => Some((union, false)),
                _ => None,
            })
            .map(|(union, ready)| UnionCommand::Ready { player, union, ready })
            .ok_or_else(unknown),
        START => number().map(|union| UnionCommand::Start { player, union }),
        LEAVE => number().map(|union| UnionCommand::Leave { player, union }),
        _ => return None,
    };
    Some(command.map(|order| Command::Fleet(FleetCommand::Union(order))))
}

#[cfg(test)]
mod tests {
    use polis_core::{GameMs, Settings};

    use super::*;
    use crate::game::Round;
    use crate::game::seeds::fleets::{data, stage, union};

    const LEA: PlayerId = PlayerId(1);
    const KALTMARK: PlayerId = PlayerId(2);
    const GORRIM: PlayerId = PlayerId(3);

    fn round(joint: bool) -> Round {
        let mut round = Round::for_tests();
        round.clock.frozen = Some(GameMs(0));
        for name in ["Lea", "Haus Kaltmark", "Gorrim"] {
            round
                .world
                .apply(
                    &Settings::defaults(),
                    GameMs(0),
                    &Command::Join { name: name.to_owned() },
                )
                .unwrap();
        }
        let data = data().unwrap();
        stage(&mut round.world, LEA, KALTMARK, &data, false);
        if joint {
            union(&mut round.world, LEA, GORRIM, &data);
        }
        round
    }

    fn shown(round: &Round, seat: PlayerId, key: &str) -> String {
        view(Viewer { round, seat }, key, None).unwrap().to_string()
    }

    fn act(round: &Round, seat: PlayerId, window: &str, name: &str, argument: &str) -> Option<Result<Command, String>> {
        action(Viewer { round, seat }, Action { window, name, argument })
    }

    fn union_id(round: &Round) -> u32 {
        *round.world.navy.unions.keys().next().unwrap()
    }

    #[test]
    fn the_lobby_shows_who_sends_what_strength_arrival_target_and_forecast() {
        let round = round(true);
        let id = union_id(&round);
        let text = shown(&round, LEA, "verband");
        for fact in [
            "Verband „Sturm auf Kaltmark“",
            "Sturmangriff auf Kaltmark [1:29:7] · Leitung bei dir",
            "2 von 5 Spielern",
            "TEILNEHMER – WER SCHICKT WAS",
            "Du, Leitung: Sturmgeschwader (350 Schiffe)",
            "Gorrim: Speerspitze Gorrim (20 Schiffe)",
            "Angriff 16.000 · Anteil 78,1 % · bereit",
            "Eigene Stärke: Angriff 16.000",
            "Verband gesamt: Angriff 20.480, 370 Schiffe, 2 von 16 Flotten",
            "Ankunft in ",
            "nach dem Start: die langsamste Flotte bestimmt sie",
            "Verteidigung des Ziels",
            "Prognose: Sieg nach",
            "Alle sind bereit.",
            "Verband starten",
            "Bereitschaft zurücknehmen",
            "Kein anderer Verband sammelt sich gerade.",
        ] {
            assert!(text.contains(fact), "{fact} in {text}");
        }
        assert!(
            text.contains(&format!("\"argument\":\"{id}\",\"enabled\":true")),
            "{text}"
        );
        let ally = shown(&round, GORRIM, "verband");
        assert!(ally.contains("Leitung bei Lea"), "{ally}");
        assert!(!ally.contains("Verband starten"), "{ally}");
    }

    #[test]
    fn a_waiting_player_blocks_the_start_and_others_can_join() {
        let mut round = round(true);
        let id = union_id(&round);
        round
            .world
            .navy
            .unions
            .get_mut(&id)
            .unwrap()
            .members
            .get_mut(&GORRIM)
            .unwrap()
            .ready = false;
        let text = shown(&round, LEA, "verband");
        assert!(text.contains("Warte auf Gorrim"), "{text}");
        assert!(
            text.contains(&format!("\"argument\":\"{id}\",\"enabled\":false")),
            "{text}"
        );
        assert!(text.contains("Angriff 4.480 · Anteil 21,8 % · wartet"), "{text}");
        let other = shown(&round, KALTMARK, "verband");
        assert!(other.contains("Du bist in keinem Verband"), "{other}");
        assert!(
            !other.contains("„Sturm auf Kaltmark“ gegen"),
            "the target does not join: {other}"
        );
    }

    #[test]
    fn a_player_without_a_union_browses_and_joins() {
        let mut round = round(true);
        let id = union_id(&round);
        let home = round.world.players[&KALTMARK].capital.unwrap();
        round.world.navy.unions.get_mut(&id).unwrap().target = home;
        let text = shown(&round, LEA, "verband");
        assert!(text.contains("Sturmangriff auf"), "{text}");
        let started = round.world.navy.unions.get_mut(&id).unwrap();
        started.arrive = Some(GameMs(7_200_000));
        let text = shown(&round, LEA, "verband");
        assert!(text.contains("Der Verband ist unterwegs."), "{text}");
        assert!(text.contains("Ankunft am Ziel noch 2 h"), "{text}");
        assert!(text.contains("· unterwegs"), "{text}");
        assert!(!text.contains("Verband starten"), "{text}");
        let mut fresh = self::round(false);
        let lobby = shown(&fresh, LEA, "verband");
        assert!(lobby.contains("Du bist in keinem Verband"), "{lobby}");
        union(&mut fresh.world, GORRIM, KALTMARK, &data().unwrap());
        let lea_home = fresh.world.players[&LEA].capital.unwrap();
        let joint = *fresh.world.navy.unions.keys().next().unwrap();
        fresh.world.navy.unions.get_mut(&joint).unwrap().target = lea_home;
        let target = shown(&fresh, LEA, "verband");
        assert!(
            target.contains("Kein anderer Verband"),
            "the own world is no target: {target}"
        );
        let third = fresh.world.players[&GORRIM].capital.unwrap();
        fresh.world.navy.unions.get_mut(&joint).unwrap().target = third;
        let browse = shown(&fresh, LEA, "verband");
        assert!(browse.contains("Leitung Gorrim"), "{browse}");
        assert!(browse.contains("Beitreten mit Heimatflotte Aurelia"), "{browse}");
        assert_eq!(
            view(
                Viewer {
                    round: &fresh,
                    seat: LEA
                },
                "angriff:1:29:7",
                None
            ),
            None
        );
    }

    #[test]
    fn the_attack_window_offers_im_verband_for_each_free_fleet() {
        let round = round(false);
        let text = view(
            Viewer {
                round: &round,
                seat: LEA,
            },
            "angriff:1:29:7",
            None,
        );
        assert!(text.is_none());
        let attack = crate::game::windows::view(
            Viewer {
                round: &round,
                seat: LEA,
            },
            "angriff:1:29:7",
            None,
        )
        .unwrap()
        .to_string();
        assert!(attack.contains("Im Verband"), "{attack}");
        assert!(attack.contains(FORM), "{attack}");
    }

    #[test]
    fn actions_become_commands_of_the_joint_attack() {
        let round = round(true);
        let fleet = |order| Some(Ok(Command::Fleet(FleetCommand::Union(order))));
        assert_eq!(
            act(&round, LEA, "angriff:1:29:7", FORM, "4"),
            fleet(UnionCommand::Form {
                player: LEA,
                name: "Sturm auf Kaltmark".to_owned(),
                target: "1:29:7".parse().unwrap(),
                fleet: 4
            })
        );
        assert_eq!(
            act(&round, LEA, "angriff:1:99:7", FORM, "4"),
            fleet(UnionCommand::Form {
                player: LEA,
                name: "Sturm auf 1:99:7".to_owned(),
                target: "1:99:7".parse().unwrap(),
                fleet: 4
            })
        );
        assert_eq!(act(&round, LEA, "verband", FORM, "4"), None);
        assert!(matches!(act(&round, LEA, "angriff:1:29:7", FORM, "x"), Some(Err(_))));
        assert_eq!(
            act(&round, GORRIM, "verband", JOIN, "9:4"),
            fleet(UnionCommand::Join {
                player: GORRIM,
                union: 9,
                fleet: 4
            })
        );
        assert!(matches!(act(&round, LEA, "verband", JOIN, "9"), Some(Err(_))));
        assert!(matches!(act(&round, LEA, "verband", JOIN, "9:x"), Some(Err(_))));
        assert!(matches!(act(&round, LEA, "verband", JOIN, "x:4"), Some(Err(_))));
        assert_eq!(
            act(&round, LEA, "verband", READY, "9:ja"),
            fleet(UnionCommand::Ready {
                player: LEA,
                union: 9,
                ready: true
            })
        );
        assert_eq!(
            act(&round, LEA, "verband", READY, "9:nein"),
            fleet(UnionCommand::Ready {
                player: LEA,
                union: 9,
                ready: false
            })
        );
        assert!(matches!(
            act(&round, LEA, "verband", READY, "9:vielleicht"),
            Some(Err(_))
        ));
        assert_eq!(
            act(&round, LEA, "verband", START, "9"),
            fleet(UnionCommand::Start { player: LEA, union: 9 })
        );
        assert_eq!(
            act(&round, LEA, "verband", LEAVE, "9"),
            fleet(UnionCommand::Leave { player: LEA, union: 9 })
        );
        assert!(matches!(act(&round, LEA, "verband", START, "x"), Some(Err(_))));
        assert_eq!(act(&round, LEA, "verband", "anderes", "9"), None);
    }
}
