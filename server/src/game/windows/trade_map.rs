//! What trade says in the window `auswahl` about its marks on the map
//! (okf/features/trade-convoys-pirates.md, „Auf der Karte“): a pirate area
//! with the routes it threatens and what helps, a convoy and the flow of
//! goods of a route. The actions go to the windows of trade (key `auswahl`).

use polis_core::chart::{ChartObject, Kind};
use polis_core::trade::marks::{self, CONVOY, FLIGHT_CONVOY, FLOW, PIRATES, ROUTE_CONVOY};
use polis_core::trade::raid;
use polis_core::trade::routes::{self, route_risk, target_name};
use polis_core::trade::{Errand, Leg, PirateArea, Route, Terms};
use polis_core::universe::PER_MILLE;
use polis_core::{Param, PlayerId, World};
use serde_json::{Value, json};

use super::Viewer;
use super::trade::{DETOUR, ESCORT, RAID, RECALL, percent};
use crate::game::Round;
use crate::game::notices::left_label;

/// Opens a window by key (the shell's own action).
const OPEN: &str = "open";

fn action(name: &str, argument: &str, label: &str) -> Value {
    json!({ "n": name, "a": argument, "label": label })
}

fn part(title: &str, lines: &[String], actions: &[Value]) -> Value {
    json!({ "title": title, "lines": lines, "actions": actions })
}

/// The part of trade for a picked object, if it is one of its marks.
#[must_use]
pub fn selection(viewer: Viewer<'_>, object: &ChartObject) -> Option<Value> {
    let Kind::Mark(art) = &object.kind else {
        return None;
    };
    let round = viewer.round;
    let world = round.world_now();
    let terms = Terms::new(&round.settings, round.game_time());
    let seen = Seen {
        round,
        world: &world,
        terms: &terms,
        seat: viewer.seat,
    };
    match art.as_str() {
        PIRATES => {
            let id = marks::id_of(&object.path, &format!("{PIRATES}-"))?;
            Some(seen.area(id, world.trade.areas.get(&id)?))
        }
        CONVOY => {
            if let Some(id) = marks::id_of(&object.path, ROUTE_CONVOY) {
                Some(seen.route_convoy(id, seen.own_route(id)?))
            } else {
                seen.flight(marks::id_of(&object.path, FLIGHT_CONVOY)?)
            }
        }
        FLOW => {
            let id = marks::id_of(&object.path, &format!("{FLOW}-"))?;
            Some(seen.flow(id, seen.own_route(id)?))
        }
        _ => None,
    }
}

struct Seen<'view> {
    round: &'view Round,
    world: &'view World,
    terms: &'view Terms<'view>,
    seat: PlayerId,
}

impl Seen<'_> {
    fn own_route(&self, id: u32) -> Option<&Route> {
        self.world
            .trade
            .routes
            .get(&id)
            .filter(|route| route.owner == self.seat)
    }

    fn whole_percent(permille: i64) -> i64 {
        permille.saturating_mul(polis_core::trade::PERCENT) / PER_MILLE
    }

    fn area(&self, id: u32, area: &PirateArea) -> Value {
        let mut lines = vec![match area.patron {
            Some(patron) if patron == self.seat => format!(
                "Du hältst die Hand über sie: {} der Beute gehen an dich.",
                percent(self.round.value(Param::TradePatronSharePermille))
            ),
            Some(patron) => format!(
                "Plünderer unter dem Schutz von {}; nehmen bis {} der Fracht.",
                self.round.name_of(patron),
                percent(area.pressure)
            ),
            None => format!(
                "Freie Plünderer, niemand hält die Hand über sie; nehmen bis {} der Fracht.",
                percent(area.pressure)
            ),
        }];
        let mut actions = Vec::new();
        let threatened: Vec<(u32, &Route)> = self
            .world
            .trade
            .routes
            .iter()
            .filter(|(_, route)| route.owner == self.seat)
            .filter(|(_, route)| route_risk(self.world, self.terms, route).1 == Some(id))
            .map(|(number, route)| (*number, route))
            .collect();
        if threatened.is_empty() {
            lines.push("Bedroht keine deiner Routen.".to_owned());
        }
        let free_escorts = self.world.trade.free_escorts(self.seat);
        for (number, route) in threatened {
            let (now_risk, _) = route_risk(self.world, self.terms, route);
            lines.push(format!(
                "Bedroht {}. Dort gehen jetzt {} der Fracht verloren.",
                route.name,
                percent(now_risk)
            ));
            if route.escorted {
                continue;
            }
            let mut escorted = route.clone();
            escorted.escorted = true;
            let (with_escort, _) = route_risk(self.world, self.terms, &escorted);
            lines.push(format!(
                "Geleit für „{}“: Verlust sinkt von {} auf {} % der Fracht; Geleitschiffe frei: {free_escorts}.",
                route.name,
                Self::whole_percent(now_risk),
                Self::whole_percent(with_escort),
            ));
            if free_escorts > 0 {
                actions.push(action(
                    ESCORT,
                    &number.to_string(),
                    &format!("Geleit für „{}“ stellen", route.name),
                ));
            }
            lines.push(format!(
                "Umweg für „{}“: kein Verlust, der Weg wird {} so lang.",
                route.name,
                percent(self.round.value(Param::TradeDetourPermille))
            ));
            actions.push(action(
                DETOUR,
                &number.to_string(),
                &format!("„{}“ umlegen", route.name),
            ));
        }
        let fighters = raid::fighters_needed(self.terms, area.pressure);
        let (have, tired) = raid::ready(self.world, self.terms, self.seat, id);
        let worn = if tired > 0 {
            format!(", {tired} erschöpft vom letzten Ausheben")
        } else {
            String::new()
        };
        lines.push(format!(
            "Nest ausheben braucht {fighters} Jäger in Reichweite des Nests (bereit: {have}{worn}); danach ist das Gebiet fort."
        ));
        lines.extend(self.raid_consequence(area));
        actions.push(action(RAID, &id.to_string(), "Nest ausheben"));
        lines.push("Einfluss in der Nähe senkt die Überfälle hier nicht; Geleit, Umweg und Jäger helfen.".to_owned());
        part("Piratengebiet", &lines, &actions)
    }

    /// What raiding the nest does to the regard of its patron and to the
    /// standing with the guild of the gates.
    fn raid_consequence(&self, area: &PirateArea) -> Vec<String> {
        let thanks = self.round.value(Param::TradeRaidGuildStanding);
        let (settings, moment) = (&self.round.settings, self.round.game_time());
        match area.patron.filter(|patron| *patron != self.seat) {
            Some(patron) => {
                let name = self.round.name_of(patron);
                let before = raid::regard(self.world, settings, moment, patron, self.seat);
                let later = (before - self.round.value(Param::TradeRaidPatronRegard)).max(0);
                vec![
                    format!("Schutzherr: {name} · dein Ansehen dort: {before} von {}", raid::FULL),
                    format!(
                        "Folge: Ansehen bei {name} sinkt von {before} auf {later}, bei der Raumfahrergilde +{thanks}"
                    ),
                ]
            }
            None => vec![format!(
                "Folge: Ansehen bei der Raumfahrergilde +{thanks}, sonst nimmt es niemand übel"
            )],
        }
    }

    fn world_name(&self, place: polis_core::Place) -> String {
        self.world
            .universe
            .planets
            .get(&place)
            .map_or_else(|| place.to_string(), |planet| planet.name.clone())
    }

    fn route_convoy(&self, id: u32, route: &Route) -> Value {
        let target = target_name(self.world, &route.target);
        let current = self.round.game_time().0;
        let (risk, _) = route_risk(self.world, self.terms, route);
        let lines = match route.stage {
            Leg::Outbound { arrives, cargo } => vec![
                format!(
                    "{cargo} {} von {} nach {target}, kommt {} an.",
                    route.good.label(),
                    self.world_name(route.from),
                    left_label(arrives.0 - current)
                ),
                format!("Verlust auf dem Weg: {}.", percent(risk)),
            ],
            Leg::Inbound { returns, proceeds, .. } => vec![format!(
                "Auf dem Rückweg von {target} mit {proceeds} Adamant, zurück {}.",
                left_label(returns.0 - current)
            )],
        };
        part(
            &format!("Konvoi der Route „{}“", route.name),
            &lines,
            &[action(OPEN, &format!("route:{id}"), "Route ansehen")],
        )
    }

    fn flight(&self, id: u32) -> Option<Value> {
        let flight = self
            .world
            .trade
            .flights
            .get(&id)
            .filter(|flight| flight.owner == self.seat)?;
        let left = left_label(flight.arrives.0 - self.round.game_time().0);
        let mut lines = vec![format!(
            "{} {} von {} nach {}.",
            flight.amount,
            flight.good.label(),
            self.world_name(flight.from),
            self.world_name(flight.abandoned.unwrap_or(flight.destination))
        )];
        let mut actions = Vec::new();
        if flight.recalled {
            lines.push(format!("Zurückgerufen, wieder daheim {left}."));
        } else {
            lines.push(format!("Kommt {left} an."));
            if flight.errand != Errand::Exchange {
                actions.push(action(RECALL, &id.to_string(), "Zurückrufen"));
            }
        }
        Some(part("Konvoi", &lines, &actions))
    }

    fn flow(&self, id: u32, route: &Route) -> Value {
        let per_day = routes::expected_per_day(self.world, self.terms, route, route.load);
        part(
            "Rohstoffstrom",
            &[
                format!(
                    "{} {} je Fahrt über die Route „{}“.",
                    route.load,
                    route.good.label(),
                    route.name
                ),
                format!("Kommen etwa {per_day} je Tag an."),
            ],
            &[action(OPEN, &format!("route:{id}"), "Route ansehen")],
        )
    }
}
