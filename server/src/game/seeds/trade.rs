//! The scenarios of trade: the realm of the study (Aurelia, Kestrel, Nox) and
//! its neighbour Kaltmark with the world Eisenfall, routes, pirate areas,
//! flights and the Raubgeschwader. Amounts and names are test data, not
//! numbers of the game.

use polis_core::fleets::battle::Focus;
use polis_core::fleets::design::Hull;
use polis_core::fleets::{Fleet, Model, Stance, Task};
use polis_core::trade::{Consumer, Leg, PirateArea, Target, TradeCommand, Trip};
use polis_core::{Command, GameMs, Good, Place, PlayerId, World};

use super::Seed;
use super::universe::{furnish, worlds};

/// The scenarios of trade.
pub const SCENARIOS: &[&str] = &[
    "boerse",
    "route-neu",
    "route-gepluendert",
    "piraten",
    "konvoi",
    "nachschub",
    "nachschub-automatisch",
    "piratengebiet",
    "kartenfilter",
    // Z01–Z07 of the study (zusammenspiel.js, #220): escort and nest raid
    "geleit-und-nest",
];

/// The seat of Kaltmark: the second, after Lea.
const KALTMARK: PlayerId = PlayerId(1 + 1);
/// The test data of the scenarios.
const DATA: &str = include_str!("../../../seeds/trade.json");

/// The numbers of the scenarios.
#[derive(Clone, Debug, serde::Deserialize)]
struct Data {
    /// Stock put on Eisenfall.
    eisenfall: std::collections::BTreeMap<Good, i64>,
    /// Stock put on Nox.
    #[serde(rename = "nox")]
    nox_world: std::collections::BTreeMap<Good, i64>,
    /// Stock put on Kestrel.
    kestrel: std::collections::BTreeMap<Good, i64>,
    /// The offer of Kaltmark: give, amount, take, amount.
    offer: (Good, i64, Good, i64),
    /// Cargo and loss (‰) of the Aschenweg.
    aschenweg: (i64, i64),
    /// Cargo and loss (‰) of the Werkzeugzug.
    werkzeugzug: (i64, i64),
    /// Hours until the next convoy of the route that is not the head and the
    /// one that is.
    hours: (i64, i64),
    /// The flight of the scenario konvoi: Promethium from Kestrel.
    flight: i64,
    /// The Raubgeschwader: need per tick and store.
    raider: (i64, i64),
    /// Radius of the pirate areas in map units.
    radius: i64,
    /// The scenario geleit-und-nest.
    geleit: Geleit,
}

/// The numbers of the scenario geleit-und-nest (Z01–Z07 of the study).
#[derive(Clone, Debug, serde::Deserialize)]
struct Geleit {
    /// Abfangjäger and Jagdkreuzer of Lea's standing fleet.
    fighters: (i64, i64),
    /// The power that holds a share in the market of Eisenfall, and its share (%).
    power: (String, i64),
}

fn data() -> laravel::Result<Data> {
    Ok(serde_json::from_str(DATA)?)
}

/// The free world nearest to the capital of seat 1 in another system than
/// every world of seat 1.
fn neighbour(world: &World) -> Option<Place> {
    let capital = world.players.get(&PlayerId(1))?.capital?;
    let taken: Vec<_> = world
        .universe
        .worlds_of(PlayerId(1))
        .map(|(place, _)| place.system_ref())
        .collect();
    world
        .universe
        .planets
        .iter()
        .filter(|(place, planet)| {
            planet.owner.is_none() && place.galaxy == capital.galaxy && !taken.contains(&place.system_ref())
        })
        .filter_map(|(place, _)| {
            Some((
                polis_core::trade::distance(world, capital.system_ref(), place.system_ref())?,
                *place,
            ))
        })
        .min()
        .map(|(_, place)| place)
}

fn hours(count: i64) -> i64 {
    count.saturating_mul(polis_core::trade::hour_ms())
}

/// Gives Kaltmark Eisenfall and clears the drawn pirate areas.
fn eisenfall(world: &mut World, numbers: &Data) -> Option<Place> {
    let place = neighbour(world)?;
    world.universe.grant(place, Some(KALTMARK));
    if let Some(planet) = world.universe.planets.get_mut(&place) {
        "Eisenfall".clone_into(&mut planet.name);
        planet.stock.clone_from(&numbers.eisenfall);
    }
    world.trade.areas.clear();
    Some(place)
}

fn handle(world: &World, name: &str) -> Option<Place> {
    world.universe.by_handle(PlayerId(1), name)
}

fn area(world: &mut World, name: &str, centre: Place, (radius, pressure): (i64, i64), patron: Option<PlayerId>) -> u32 {
    let id = world.trade.next_id();
    world.trade.areas.insert(
        id,
        PirateArea {
            name: name.to_owned(),
            centre: centre.system_ref(),
            radius,
            pressure,
            patron,
        },
    );
    id
}

/// Names a route, sets its last trip and when its convoy is next due.
fn plundered(world: &mut World, route: u32, name: &str, (cargo, lost): (i64, i64), area: u32, next: i64) {
    let moment = world.settled;
    if let Some(found) = world.trade.routes.get_mut(&route) {
        name.clone_into(&mut found.name);
        found.last = Some(Trip {
            arrived: moment,
            cargo,
            delivered: cargo - lost,
            lost,
            area: Some(area),
            ..Trip::default()
        });
        found.stage = Leg::Outbound {
            arrives: GameMs(moment.0 + next),
            cargo,
        };
    }
}

async fn open(seed: &Seed, from: Place, target: Target, good: Good, cargo: i64) -> laravel::Result<u32> {
    let before = seed_routes(seed).await?;
    let _ = seed
        .play(Command::Trade(TradeCommand::OpenRoute {
            player: seed.player,
            from,
            target,
            good,
            cargo,
        }))
        .await?;
    Ok(before + 1)
}

async fn seed_routes(seed: &Seed) -> laravel::Result<u32> {
    let round = crate::game::load(seed.round).await?;
    Ok(round.world.trade.last_id)
}

/// Two plundered routes: the Aschenweg to Eisenfall under the hand of
/// Kaltmark and the Werkzeugzug to Nox in an area of free pirates; the one
/// of the scenario is not the head of the band.
async fn plunder(
    seed: &Seed,
    scenario: &str,
    numbers: Data,
    (aurelia, kestrel, nox_world, eisen): (Place, Place, Place, Place),
) -> laravel::Result<()> {
    let aschenweg = Box::pin(open(
        seed,
        aurelia,
        Target::World(eisen),
        Good::Promethium,
        numbers.aschenweg.0,
    ))
    .await?;
    let tools = Box::pin(open(
        seed,
        kestrel,
        Target::World(nox_world),
        Good::Tools,
        numbers.werkzeugzug.0,
    ))
    .await?;
    let (late, soon) = numbers.hours;
    let (ash_next, tools_next) = if scenario == "piraten" {
        (soon, late)
    } else {
        (late, soon)
    };
    seed.edit(move |world| {
        let (ash_cargo, ash_loss) = numbers.aschenweg;
        let (tools_cargo, tools_loss) = numbers.werkzeugzug;
        let nest = area(world, "Aschennest", eisen, (numbers.radius, ash_loss), Some(KALTMARK));
        let wild = area(world, "Glutriff", nox_world, (numbers.radius, tools_loss), None);
        let ash_taken = polis_core::trade::scaled(ash_cargo, ash_loss);
        let tools_taken = polis_core::trade::scaled(tools_cargo, tools_loss);
        plundered(
            world,
            aschenweg,
            "Aschenweg",
            (ash_cargo, ash_taken),
            nest,
            hours(ash_next),
        );
        plundered(
            world,
            tools,
            "Werkzeugzug",
            (tools_cargo, tools_taken),
            wild,
            hours(tools_next),
        );
    })
    .await?;
    Ok(())
}

/// Seeds `scenario`.
///
/// # Errors
///
/// Fails when the data or the store does.
pub async fn seed(scenario: &str, seed: &Seed) -> laravel::Result<()> {
    let numbers = data()?;
    let specs = worlds("lager-voll")?;
    let player = seed.player;
    let _ = seed
        .play(Command::Join {
            name: "Kaltmark".to_owned(),
        })
        .await?;
    let setup = numbers.clone();
    seed.edit(move |world| {
        furnish(world, player, &specs);
        let _ = eisenfall(world, &setup);
        for (name, stock) in [("kes", &setup.kestrel), ("nox", &setup.nox_world)] {
            if let Some(planet) = handle(world, name).and_then(|place| world.universe.planets.get_mut(&place)) {
                for (good, amount) in stock {
                    planet.stock.insert(*good, *amount);
                }
            }
        }
    })
    .await?;
    let round = crate::game::load(seed.round).await?;
    let world = &round.world;
    let (Some(aurelia), Some(kestrel), Some(nox_world), Some(eisen)) = (
        world.players.get(&player).and_then(|seat| seat.capital),
        handle(world, "kes"),
        handle(world, "nox"),
        world
            .universe
            .worlds_of(KALTMARK)
            .find(|(_, planet)| planet.name == "Eisenfall")
            .map(|(place, _)| *place),
    ) else {
        return Err(laravel::Error::msg("the realm of the scenario is missing"));
    };
    match scenario {
        "boerse" => {
            let (give, give_amount, take, take_amount) = numbers.offer;
            let _ = seed
                .play(Command::Trade(TradeCommand::Post {
                    player: KALTMARK,
                    world: eisen,
                    give,
                    give_amount,
                    take,
                    take_amount,
                }))
                .await?;
        }
        "route-neu" => {
            let radius = numbers.radius;
            seed.edit(move |world| {
                area(
                    world,
                    "Aschennest",
                    eisen,
                    (radius, numbers.aschenweg.1),
                    Some(KALTMARK),
                );
            })
            .await?;
        }
        "route-gepluendert" | "piraten" | "piratengebiet" | "kartenfilter" => {
            Box::pin(plunder(seed, scenario, numbers, (aurelia, kestrel, nox_world, eisen))).await?;
        }
        "konvoi" => {
            let _ = seed
                .play(Command::Trade(TradeCommand::Ship {
                    player,
                    from: kestrel,
                    destination: aurelia,
                    good: Good::Promethium,
                    amount: numbers.flight,
                }))
                .await?;
        }
        "nachschub" => raider(seed, numbers.raider, eisen).await?,
        "geleit-und-nest" => {
            Box::pin(escort_and_nest(seed, numbers, (aurelia, eisen))).await?;
        }
        _ => {}
    }
    Ok(())
}

/// Scenario nachschub: a Raubgeschwader on Eisenfall that eats fuel cells.
async fn raider(seed: &Seed, (need, store): (i64, i64), eisen: Place) -> laravel::Result<()> {
    let player = seed.player;
    seed.edit(move |world| {
        let moment = world.settled;
        polis_core::trade::register(
            world,
            "flotte:raub",
            Consumer {
                owner: player,
                name: "Raubgeschwader".to_owned(),
                system: eisen.system_ref(),
                need,
                store,
                counted: moment,
            },
        );
    })
    .await
}

/// Scenario geleit-und-nest (Z01–Z07 of the study, #220): only the
/// Aschenweg from the capital to Eisenfall, plundered in Kaltmark's
/// Aschennest (the one pirate area); a power holds a share in the market of
/// Eisenfall, so Lea's share there is contested while the route is
/// plundered; Lea has a standing fleet of fighters, enough for a strong nest.
async fn escort_and_nest(seed: &Seed, numbers: Data, (aurelia, eisen): (Place, Place)) -> laravel::Result<()> {
    let player = seed.player;
    let aschenweg = Box::pin(open(
        seed,
        aurelia,
        Target::World(eisen),
        Good::Promethium,
        numbers.aschenweg.0,
    ))
    .await?;
    seed.edit(move |world| {
        let (cargo, loss) = numbers.aschenweg;
        let nest = area(world, "Aschennest", eisen, (numbers.radius, loss), Some(KALTMARK));
        let taken = polis_core::trade::scaled(cargo, loss);
        plundered(
            world,
            aschenweg,
            "Aschenweg",
            (cargo, taken),
            nest,
            hours(numbers.hours.0),
        );
        let (power, share) = numbers.geleit.power;
        world
            .influence
            .powers
            .entry(eisen.system_ref())
            .or_default()
            .insert(power, share);
        world
            .navy
            .add_fleet(fighter_fleet(player, aurelia, numbers.geleit.fighters));
    })
    .await?;
    Ok(())
}

/// Lea's standing fleet of fighters on the capital (geleit-und-nest).
fn fighter_fleet(player: PlayerId, aurelia: Place, (interceptors, hunters): (i64, i64)) -> Fleet {
    Fleet {
        owner: player,
        name: "Jagdgeschwader".to_owned(),
        home: aurelia,
        place: aurelia,
        ships: [
            (Model::Standard(Hull::Interceptor), interceptors),
            (Model::Standard(Hull::Hunter), hunters),
        ]
        .into_iter()
        .collect(),
        stance: Stance::default(),
        focus: Focus::default(),
        commander: None,
        task: Task::Idle,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_data_reads() {
        let numbers = data().unwrap();
        assert!(numbers.aschenweg.1 > 0);
        assert!(SCENARIOS.contains(&"konvoi"));
        assert_eq!(hours(0), 0);
    }

    /// The world of geleit-und-nest without the store: the realm of the
    /// study, Kaltmark with Eisenfall, the Aschennest on Eisenfall and Lea's
    /// fighters on the capital.
    fn geleit_world() -> (World, polis_core::Settings, u32) {
        let settings = polis_core::Settings::defaults();
        let numbers = data().unwrap();
        let mut world = World::default();
        for name in ["Lea", "Kaltmark"] {
            world
                .apply(&settings, GameMs(0), &Command::Join { name: name.to_owned() })
                .unwrap();
        }
        let lea = PlayerId(1);
        furnish(&mut world, lea, &worlds("lager-voll").unwrap());
        let eisen = eisenfall(&mut world, &numbers).unwrap();
        let aurelia = world.players[&lea].capital.unwrap();
        let nest = area(
            &mut world,
            "Aschennest",
            eisen,
            (numbers.radius, numbers.aschenweg.1),
            Some(KALTMARK),
        );
        world
            .navy
            .add_fleet(fighter_fleet(lea, aurelia, numbers.geleit.fighters));
        (world, settings, nest)
    }

    #[test]
    fn in_geleit_und_nest_leas_fighters_stand_within_the_range_of_the_nest() {
        let (mut world, settings, nest) = geleit_world();
        let aurelia = world.players[&PlayerId(1)].capital.unwrap();
        let (east, south) = polis_core::trade::star(&world, aurelia.system_ref()).unwrap();
        let (nest_east, nest_south) = polis_core::trade::raid::nest(&world, nest).unwrap();
        let (across, down) = (nest_east - east, nest_south - south);
        let away = (across * across + down * down).isqrt();
        let range = settings.value(polis_core::Param::TradeRaidRange, GameMs(0));
        assert!(away <= range, "the Aschennest is {away} away, the range {range}");
        let events = world
            .apply(
                &settings,
                GameMs(0),
                &Command::Trade(TradeCommand::RaidNest {
                    player: PlayerId(1),
                    area: nest,
                }),
            )
            .unwrap();
        assert_eq!(events.len(), 1, "{events:?}");
    }
}
