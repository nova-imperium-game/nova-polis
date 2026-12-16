//! The free captains in the window of the fleets (`flotten`,
//! okf/features/fleets-battle.md, „Free captains“): how many contracts and
//! bids the realm holds of its cap, one button to hire the next free captain,
//! the own captains with their term and a rival's bid, and the captains of
//! other realms to bid for.

use polis_core::fleets::captains::{Captain, CaptainCommand};
use polis_core::fleets::{FleetCommand, Navy};
use polis_core::{Command, GameMs, Param, PlayerId};

use super::fleets::{Look, button, line, noted, section};
use super::universe::{Line, Section, grouped};
use super::{Action, Viewer};
use crate::game::notices::{largest_unit, left_label};

/// The window key whose actions these are.
pub const KEYS: &[&str] = &["flotten"];

/// Hire a free captain (`data-a` = its index).
pub const HIRE: &str = "kapitaen-anheuern";
/// Bid for a captain of another realm (`data-a` = its index).
pub const BID: &str = "kapitaen-bieten";
/// Renew the contract of an own captain (`data-a` = its index).
pub const RENEW: &str = "kapitaen-verlaengern";

fn ships_of(captain: &Captain) -> i64 {
    captain.ships.values().sum()
}

fn fleet_name(navy: &Navy, fleet: u32) -> String {
    navy.fleets
        .get(&fleet)
        .map_or_else(|| format!("Flotte {fleet}"), |found| found.name.clone())
}

fn left(look: &Look<'_>, until: GameMs) -> String {
    left_label(until.0 - look.moment())
}

fn own_line(look: &Look<'_>, index: u32, captain: &Captain) -> Option<Line> {
    let deal = captain.contract.as_ref().filter(|deal| deal.player == look.seat)?;
    let rival = captain.best_bid.as_ref();
    let price = rival.map_or(deal.wage, |offer| offer.wage.max(deal.wage));
    let mut shown = Line {
        buttons: vec![button(
            format!("Verlängern: {} für {} Adamant", captain.name, grouped(price)),
            RENEW,
            index.to_string(),
            true,
        )],
        ..line(format!(
            "{}: führt {}, Vertrag {}, Sold {} Adamant",
            captain.name,
            fleet_name(look.navy(), deal.fleet),
            left(look, deal.until),
            grouped(deal.wage)
        ))
    };
    if let Some(offer) = rival {
        shown.note = Some(format!(
            "{} bietet {} Adamant für den nächsten Vertrag; ohne Verlängerung wechselt der Kapitän am Ende.",
            look.round.name_of(offer.player),
            grouped(offer.wage)
        ));
        shown.warn = true;
    }
    Some(shown)
}

fn foreign_line(look: &Look<'_>, index: u32, captain: &Captain, room: bool) -> Option<Line> {
    let deal = captain.contract.as_ref().filter(|deal| deal.player != look.seat)?;
    let rules = look.rules();
    let best = captain
        .best_bid
        .as_ref()
        .map_or(deal.wage, |offer| offer.wage.max(deal.wage));
    let next = best.saturating_add(rules.value(Param::FleetsCaptainBidStep));
    let mine = captain.best_bid.as_ref().is_some_and(|offer| offer.player == look.seat);
    let text = format!(
        "{}: dient {}, Vertrag {}, Sold {} Adamant",
        captain.name,
        look.round.name_of(deal.player),
        left(look, deal.until),
        grouped(deal.wage)
    );
    let shown = Line {
        buttons: vec![button(
            format!("Mehr bieten: {} für {} Adamant", captain.name, grouped(next)),
            BID,
            index.to_string(),
            room && !mine,
        )],
        ..line(text)
    };
    Some(if mine {
        Line {
            note: Some("Dein Gebot liegt vor; es zählt am Ende des Vertrags.".to_owned()),
            ..shown
        }
    } else {
        shown
    })
}

/// The section of the free captains for the window of the fleets.
pub(super) fn captains_section(look: &Look<'_>) -> Section {
    let rules = look.rules();
    let navy = look.navy();
    let (held, most) = (navy.engaged(look.seat), rules.value(Param::FleetsCaptainsMax));
    let room = held < most;
    let offers = navy.offers(rules);
    let wage = rules.value(Param::FleetsCaptainWage);
    let free = offers
        .iter()
        .find(|(_, captain)| captain.contract.is_none() && ships_of(captain) > 0);
    let mut summary = noted(
        format!("Freie Kapitäne {} von {}", grouped(held), grouped(most)),
        format!(
            "Ein Vertrag läuft {} und kostet {} Adamant. Verträge und Gebote zählen zusammen. \
             Ein Kapitän wechselt nur am Ende des Vertrags zum höheren Gebot, nie in einer Schlacht oder unterwegs.",
            largest_unit(rules.value(Param::FleetsCaptainTermMs)),
            grouped(wage)
        ),
    );
    if let Some((index, captain)) = free {
        summary.buttons.push(button(
            format!("Kapitän anheuern: {} für {} Adamant", captain.name, grouped(wage)),
            HIRE,
            index.to_string(),
            room,
        ));
    }
    let mut lines = vec![summary];
    for (index, captain) in &offers {
        let shown = own_line(look, *index, captain)
            .or_else(|| foreign_line(look, *index, captain, room))
            .unwrap_or_else(|| {
                if ships_of(captain) > 0 {
                    line(format!(
                        "{}: frei, {} Schiffe",
                        captain.name,
                        grouped(ships_of(captain))
                    ))
                } else {
                    line(format!("{}: ohne Schiffe, nimmt keinen Vertrag mehr", captain.name))
                }
            });
        lines.push(shown);
    }
    section("FREIE KAPITÄNE", lines)
}

/// The line of a fleet that a hired captain leads.
pub(super) fn fleet_line(look: &Look<'_>, fleet: u32) -> Option<Line> {
    let (_, captain) = look.navy().captain_of(fleet)?;
    let deal = captain.contract.as_ref()?;
    Some(line(format!(
        "Freier Kapitän: {}, Vertrag {}; seine Treue ist der Vertrag",
        captain.name,
        left(look, deal.until)
    )))
}

/// The free captains have no window of their own.
#[must_use]
pub fn view(_viewer: Viewer<'_>, _window_key: &str, _argument: Option<&str>) -> Option<serde_json::Value> {
    None
}

/// The actions about free captains.
#[must_use]
pub fn action(viewer: Viewer<'_>, action: Action<'_>) -> Option<Result<Command, String>> {
    let player: PlayerId = viewer.seat;
    let index = || {
        action
            .argument
            .parse::<u32>()
            .map_err(|_| format!("Unbekannte Angabe: {}", action.argument))
    };
    let command = match action.name {
        HIRE => index().map(|captain| CaptainCommand::Hire { player, captain }),
        BID => index().map(|captain| CaptainCommand::Bid { player, captain }),
        RENEW => index().map(|captain| CaptainCommand::Renew { player, captain }),
        _ => return None,
    };
    Some(command.map(|order| Command::Fleet(FleetCommand::Captain(order))))
}

#[cfg(test)]
mod tests {
    use polis_core::fleets::captains::Bid;
    use polis_core::{GameMs, Settings};

    use super::*;
    use crate::game::Round;
    use crate::game::seeds::fleets::{captains, data, stage};

    const LEA: PlayerId = PlayerId(1);
    const KALTMARK: PlayerId = PlayerId(2);

    fn round(hired: bool) -> Round {
        let mut round = Round::for_tests();
        round.clock.frozen = Some(GameMs(0));
        for name in ["Lea", "Haus Kaltmark"] {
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
        if hired {
            captains(&mut round.world, LEA, KALTMARK, &data);
        }
        round
    }

    fn shown(round: &Round, seat: PlayerId) -> String {
        crate::game::windows::view(Viewer { round, seat }, "flotten", None)
            .unwrap()
            .to_string()
    }

    fn act(round: &Round, name: &str, argument: &str) -> Option<Result<Command, String>> {
        action(
            Viewer { round, seat: LEA },
            Action {
                window: "flotten",
                name,
                argument,
            },
        )
    }

    #[test]
    fn a_realm_without_captains_may_hire_the_first_free_one() {
        let round = round(false);
        let text = shown(&round, LEA);
        for fact in [
            "FREIE KAPITÄNE",
            "Freie Kapitäne 0 von 2",
            "Ein Vertrag läuft 28 T und kostet 6.000 Adamant.",
            "Kapitän anheuern: Vask Orrin für 6.000 Adamant",
            "Mira Teld: frei, 16 Schiffe",
        ] {
            assert!(text.contains(fact), "{fact} in {text}");
        }
        assert!(text.contains("\"argument\":\"0\",\"enabled\":true"), "{text}");
    }

    #[test]
    fn at_the_cap_the_realm_sees_its_captains_and_cannot_hire_more() {
        let mut round = round(true);
        let text = shown(&round, LEA);
        for fact in [
            "Freie Kapitäne 2 von 2",
            "Kapitän anheuern: Ises Brand für 6.000 Adamant",
            "Vask Orrin: führt Kompanie Vask Orrin, Vertrag noch 28 T, Sold 6.000 Adamant",
            "Verlängern: Vask Orrin für 6.000 Adamant",
            "Juno Karr: dient Haus Kaltmark, Vertrag noch 28 T, Sold 6.000 Adamant",
            "Mehr bieten: Juno Karr für 7.000 Adamant",
            "KOMPANIE MIRA TELD",
            "Freier Kapitän: Mira Teld, Vertrag noch 28 T; seine Treue ist der Vertrag",
        ] {
            assert!(text.contains(fact), "{fact} in {text}");
        }
        assert!(text.contains("\"argument\":\"3\",\"enabled\":false"), "{text}");
        assert!(text.contains("\"argument\":\"2\",\"enabled\":false"), "{text}");
        // Kaltmark has room and bids for Vask Orrin
        let other = shown(&round, KALTMARK);
        assert!(other.contains("Freie Kapitäne 1 von 2"), "{other}");
        assert!(other.contains("\"argument\":\"0\",\"enabled\":true"), "{other}");
        let home = round.world.players[&KALTMARK].capital.unwrap();
        round.world.navy.captains.get_mut(&0).unwrap().best_bid = Some(Bid {
            player: KALTMARK,
            wage: 7_000,
            home,
        });
        let text = shown(&round, LEA);
        assert!(
            text.contains("Haus Kaltmark bietet 7.000 Adamant für den nächsten Vertrag"),
            "{text}"
        );
        assert!(text.contains("Verlängern: Vask Orrin für 7.000 Adamant"), "{text}");
        let other = shown(&round, KALTMARK);
        assert!(other.contains("Dein Gebot liegt vor"), "{other}");
        assert!(other.contains("Mehr bieten: Vask Orrin für 8.000 Adamant"), "{other}");
        let mut gone = round.world.navy.offers(polis_core::fleets::design::Rules {
            settings: &round.settings,
            moment: GameMs(0),
        });
        gone[3].1.ships.clear();
        round.world.navy.captains.insert(3, gone[3].1.clone());
        let text = shown(&round, LEA);
        assert!(
            text.contains("Ises Brand: ohne Schiffe, nimmt keinen Vertrag mehr"),
            "{text}"
        );
        assert!(text.contains("Kapitän anheuern: Taro Fenn"), "{text}");
    }

    #[test]
    fn actions_become_commands_about_captains() {
        let round = round(false);
        let order = |order| Some(Ok(Command::Fleet(FleetCommand::Captain(order))));
        assert_eq!(
            act(&round, HIRE, "3"),
            order(CaptainCommand::Hire {
                player: LEA,
                captain: 3
            })
        );
        assert_eq!(
            act(&round, BID, "3"),
            order(CaptainCommand::Bid {
                player: LEA,
                captain: 3
            })
        );
        assert_eq!(
            act(&round, RENEW, "3"),
            order(CaptainCommand::Renew {
                player: LEA,
                captain: 3
            })
        );
        assert!(matches!(act(&round, HIRE, "x"), Some(Err(_))));
        assert_eq!(act(&round, "senden", "3"), None);
        assert_eq!(
            view(
                Viewer {
                    round: &round,
                    seat: LEA
                },
                "flotten",
                None
            ),
            None
        );
    }
}
