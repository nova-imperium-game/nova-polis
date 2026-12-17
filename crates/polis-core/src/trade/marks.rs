//! What trade adds to the map (okf/features/trade-convoys-pirates.md, „Auf
//! der Karte“): the pirate areas, the own convoys on their way and one mark
//! of the flow of goods per own route. They lie in the galaxy of their
//! start, so they show once it is open, as deep as its systems; the
//! kartenfilter of the browser hides them. The nest of a pirate area sits
//! half its radius east of the centre (as the orbit of the mark), so it is
//! no system's double.

use polis_config::{GameMs, Param, Settings};

use super::{Leg, Terms, routes};
use crate::chart::{ChartObject, Kind};
use crate::universe::{Place, SystemRef};
use crate::world::{PlayerId, World};

/// The kind of a pirate area on the map.
pub const PIRATES: &str = "piraten";
/// The kind of a convoy on the map.
pub const CONVOY: &str = "konvoi";
/// The kind of the flow of goods of a route on the map.
pub const FLOW: &str = "strom";

/// The prefix of the path of a convoy of a route; a flight has `flight-`.
pub const ROUTE_CONVOY: &str = "route-";
/// The prefix of the path of a one-off flight.
pub const FLIGHT_CONVOY: &str = "flight-";

fn mark(
    kind: &str,
    (path, galaxy): (String, u32),
    (east, south): (i64, i64),
    (radius, extent): (i64, i64),
    name: String,
) -> ChartObject {
    ChartObject {
        kind: Kind::Mark(kind.to_owned()),
        path,
        parent: Some(galaxy.to_string()),
        pos_x: east,
        pos_y: south,
        radius,
        extent: extent.max(radius),
        orbit: 0,
        angle_step: 0,
        name,
        owned: true,
        known: true,
    }
}

/// The place between `start` and `finish` after `done` of `total`.
fn between(start: (i64, i64), finish: (i64, i64), done: i64, total: i64) -> (i64, i64) {
    if total <= 0 {
        return finish;
    }
    let part = |from: i64, until: i64| {
        let step = i128::from(until - from) * i128::from(done.clamp(0, total)) / i128::from(total);
        from + i64::try_from(step).unwrap_or(0)
    };
    (part(start.0, finish.0), part(start.1, finish.1))
}

fn stars(world: &World, start: SystemRef, finish: SystemRef) -> Option<((i64, i64), (i64, i64))> {
    Some((super::star(world, start)?, super::star(world, finish)?))
}

/// The id in a path of a mark: `piraten-3` gives 3.
#[must_use]
pub fn id_of(path: &str, prefix: &str) -> Option<u32> {
    path.strip_prefix(prefix)?.parse().ok()
}

/// The path of a pirate area.
#[must_use]
pub fn area_path(id: u32) -> String {
    format!("{PIRATES}-{id}")
}

/// The path of the flow of a route.
#[must_use]
pub fn flow_path(id: u32) -> String {
    format!("{FLOW}-{id}")
}

fn areas(world: &World, terms: &Terms<'_>, viewer: Option<PlayerId>) -> Vec<ChartObject> {
    let size = terms.value(Param::TradeMarkRadius);
    world
        .trade
        .areas
        .iter()
        .filter_map(|(id, area)| {
            let centre = super::star(world, area.centre)?;
            let mut object = mark(
                PIRATES,
                (area_path(*id), area.centre.galaxy),
                centre,
                (size, area.radius),
                area.name.clone(),
            );
            object.orbit = super::raid::offset(area.radius);
            object.owned = viewer.is_some() && area.patron == viewer;
            Some(object)
        })
        .collect()
}

fn route_marks(world: &World, terms: &Terms<'_>, moment: GameMs, player: PlayerId) -> Vec<ChartObject> {
    let size = terms.value(Param::TradeMarkRadius);
    let mut objects = Vec::new();
    for (id, route) in world.trade.routes.iter().filter(|(_, route)| route.owner == player) {
        let Some(finish) = routes::target_system(world, &route.target) else {
            continue;
        };
        let Some((start, end)) = stars(world, route.from.system_ref(), finish) else {
            continue;
        };
        let leg_ms = routes::leg_ms(world, terms, route.from, &route.target, route.detour).unwrap_or(0);
        let (due, outward) = match route.stage {
            Leg::Outbound { arrives, .. } => (arrives, true),
            Leg::Inbound { returns, .. } => (returns, false),
        };
        let done = leg_ms - (due.0 - moment.0);
        let place = if outward {
            between(start, end, done, leg_ms)
        } else {
            between(end, start, done, leg_ms)
        };
        objects.push(mark(
            CONVOY,
            (format!("{ROUTE_CONVOY}{id}"), route.from.galaxy),
            place,
            (size, size),
            format!("Konvoi {}", route.name),
        ));
        objects.push(mark(
            FLOW,
            (flow_path(*id), route.from.galaxy),
            between(start, end, 1, 1 + 1),
            (size, size),
            format!(
                "{}: {} nach {}",
                route.good.label(),
                world_name(world, route.from),
                routes::target_name(world, &route.target)
            ),
        ));
    }
    objects
}

fn world_name(world: &World, place: Place) -> String {
    world
        .universe
        .planets
        .get(&place)
        .map_or_else(|| place.to_string(), |planet| planet.name.clone())
}

fn flight_marks(world: &World, terms: &Terms<'_>, moment: GameMs, player: PlayerId) -> Vec<ChartObject> {
    let size = terms.value(Param::TradeMarkRadius);
    world
        .trade
        .flights
        .iter()
        .filter(|(_, flight)| flight.owner == player)
        .filter_map(|(id, flight)| {
            let done = moment.0 - flight.departed.0;
            let place = if let Some(given_up) = flight.abandoned {
                // out until it was called back, then the same way home
                let (start, end) = stars(world, flight.from.system_ref(), given_up.system_ref())?;
                let flown = (flight.arrives.0 - flight.departed.0) / (1 + 1);
                let full = super::travel_ms(world, terms, flight.from.system_ref(), given_up.system_ref())?;
                between(start, end, flown - (done - flown).abs(), full)
            } else {
                let (start, end) = stars(world, flight.from.system_ref(), flight.destination.system_ref())?;
                between(start, end, done, flight.arrives.0 - flight.departed.0)
            };
            Some(mark(
                CONVOY,
                (format!("{FLIGHT_CONVOY}{id}"), flight.from.galaxy),
                place,
                (size, size),
                format!("Konvoi {}", flight.good.label()),
            ))
        })
        .collect()
}

/// The marks of trade on the map of `viewer`: every pirate area; the own
/// convoys and flows only for the player who owns them.
#[must_use]
pub fn marks(world: &World, settings: &Settings, moment: GameMs, viewer: Option<PlayerId>) -> Vec<ChartObject> {
    let terms = Terms::new(settings, moment);
    let mut objects = areas(world, &terms, viewer);
    if let Some(player) = viewer {
        objects.extend(route_marks(world, &terms, moment, player));
        objects.extend(flight_marks(world, &terms, moment, player));
    }
    objects
}
