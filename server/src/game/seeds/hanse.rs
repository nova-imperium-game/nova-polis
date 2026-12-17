//! The scenarios of the trade after „Silk & Silver“ (ideas section 91): the
//! realm of the study and Kaltmark with Eisenfall from the scenarios of
//! trade, a third realm Voss where a market needs a rival. Amounts are test
//! data, not numbers of the game.

use polis_core::politics::Form;
use polis_core::trade::hanse::{HanseCommand, Right};
use polis_core::trade::{Leg, Route, Target, TradeCommand};
use polis_core::{Command, GameMs, Good, Param, Place, PlayerId, SystemRef, World};

use polis_core::guilds::{Doctrine, Order};
use polis_core::trade::firm::{Bent, Firm};

use super::Seed;

/// The scenarios of the Hanse.
pub const SCENARIOS: &[&str] = &[
    "markt-system",
    "versorgung-zuerst",
    "wettbewerb",
    "exklusivrecht",
    "monopol",
    "handelsposten",
    "auftragsroute",
    "expertise-erbe",
    "liga",
    "handelshaus",
    "republik-handel",
    "kreditgeber",
];

/// Kaltmark: the second seat.
const KALTMARK: PlayerId = PlayerId(1 + 1);
/// Voss: the third seat.
const VOSS: PlayerId = PlayerId(1 + 1 + 1);
/// The test data.
const DATA: &str = include_str!("../../../seeds/hanse.json");

/// The numbers of the scenarios.
#[derive(Clone, Copy, Debug, serde::Deserialize)]
struct Data {
    /// Expertise of the player in Adamant.
    expertise: i64,
    /// Expertise of Voss in Adamant.
    voss_expertise: i64,
    /// A minimum stock above every store.
    minimum: i64,
    /// Adamant that makes a capital rich.
    rich: i64,
    /// The cargo of a route or commission.
    cargo: i64,
    /// Hours until an inserted convoy arrives.
    hours_away: i64,
}

fn data() -> laravel::Result<Data> {
    Ok(serde_json::from_str(DATA)?)
}

fn eisenfall(world: &World) -> Option<Place> {
    world
        .universe
        .worlds_of(KALTMARK)
        .find(|(_, planet)| planet.name == "Eisenfall")
        .map(|(place, _)| *place)
}

fn capital(world: &World, player: PlayerId) -> Option<Place> {
    world.players.get(&player).and_then(|seat| seat.capital)
}

fn enrich(world: &mut World, place: Option<Place>, amount: i64) {
    if let Some(planet) = place.and_then(|found| world.universe.planets.get_mut(&found)) {
        planet.stock.insert(Good::Adamant, amount);
    }
}

/// A route of `owner` to `target` whose convoy is far away.
fn insert_route(world: &mut World, (owner, from): (PlayerId, Option<Place>), target: Place, numbers: Data) {
    let Some(from) = from else {
        return;
    };
    let arrives = GameMs(world.settled.0 + numbers.hours_away.saturating_mul(polis_core::trade::hour_ms()));
    let id = world.trade.next_id();
    world.trade.routes.insert(
        id,
        Route {
            owner,
            name: format!("Route nach {target}"),
            from,
            target: Target::World(target),
            good: Good::Adamant,
            load: numbers.cargo,
            freighters: 1,
            escorted: false,
            detour: false,
            insured: false,
            stage: Leg::Outbound {
                arrives,
                cargo: numbers.cargo,
            },
            last: None,
        },
    );
}

async fn join_voss(seed: &Seed) -> laravel::Result<()> {
    let _ = seed
        .play(Command::Join {
            name: "Voss".to_owned(),
        })
        .await?;
    Ok(())
}

async fn route_to_eisenfall(seed: &Seed, numbers: Data) -> laravel::Result<()> {
    let round = crate::game::load(seed.round).await?;
    let (Some(from), Some(target)) = (capital(&round.world, seed.player), eisenfall(&round.world)) else {
        return Err(laravel::Error::msg("the realm of the scenario is missing"));
    };
    let _ = seed
        .play(Command::Trade(TradeCommand::OpenRoute {
            player: seed.player,
            from,
            target: Target::World(target),
            good: Good::Adamant,
            cargo: numbers.cargo,
        }))
        .await?;
    Ok(())
}

/// Seeds `scenario` on top of the realm of the scenarios of trade.
///
/// # Errors
///
/// Fails when the data or the store does.
pub async fn seed(scenario: &str, seed: &Seed) -> laravel::Result<()> {
    let numbers = data()?;
    Box::pin(super::trade::seed("", seed)).await?;
    let player = seed.player;
    match scenario {
        "markt-system" => {
            seed.edit(|world| {
                let Some(first) = eisenfall(world) else {
                    return;
                };
                let Some(mut twin) = world.universe.planets.get(&first).cloned() else {
                    return;
                };
                "Eisenhafen".clone_into(&mut twin.name);
                let count = u32::try_from(world.universe.planets.len()).unwrap_or(u32::MAX);
                let free = (1..=count)
                    .map(|step| Place {
                        position: first.position + step,
                        ..first
                    })
                    .find(|place| !world.universe.planets.contains_key(place));
                if let Some(place) = free {
                    world.universe.planets.insert(place, twin);
                }
            })
            .await?;
        }
        "versorgung-zuerst" => {
            let _ = seed
                .play(Command::Trade(TradeCommand::SetMinimum {
                    player,
                    good: Good::Adamant,
                    amount: numbers.minimum,
                }))
                .await?;
            Box::pin(route_to_eisenfall(seed, numbers)).await?;
        }
        "wettbewerb" => {
            Box::pin(join_voss(seed)).await?;
            Box::pin(route_to_eisenfall(seed, numbers)).await?;
            seed.edit(move |world| {
                let Some(target) = eisenfall(world) else {
                    return;
                };
                let from = capital(world, VOSS);
                insert_route(world, (VOSS, from), target, numbers);
                world
                    .trade
                    .hanse
                    .expertise
                    .entry(VOSS)
                    .or_default()
                    .insert(Good::Adamant, numbers.voss_expertise);
            })
            .await?;
        }
        "exklusivrecht" => {
            Box::pin(join_voss(seed)).await?;
            seed.edit(move |world| {
                let Some(target) = capital(world, player) else {
                    return;
                };
                let kalt = eisenfall(world);
                let voss = capital(world, VOSS);
                insert_route(world, (KALTMARK, kalt), target, numbers);
                insert_route(world, (VOSS, voss), target, numbers);
            })
            .await?;
        }
        other => Box::pin(more(other, seed, numbers)).await?,
    }
    Ok(())
}

/// The scenarios of rights, posts, commissions and expertise.
async fn more(scenario: &str, seed: &Seed, numbers: Data) -> laravel::Result<()> {
    let player = seed.player;
    match scenario {
        "monopol" => {
            seed.edit_with(move |world, settings, moment| {
                let term = settings.value(Param::TradeRightMs, moment);
                let wanted = usize::try_from(settings.value(Param::TradeMonopolyMarkets, moment)).unwrap_or(1);
                let mut markets: Vec<SystemRef> = eisenfall(world).map(Place::system_ref).into_iter().collect();
                for (place, _) in world.universe.worlds_of(player) {
                    markets.push(place.system_ref());
                }
                markets.extend(world.universe.systems.keys().copied());
                let mut chosen = Vec::new();
                for market in markets {
                    if !chosen.contains(&market) && chosen.len() < wanted {
                        chosen.push(market);
                    }
                }
                for market in chosen {
                    world.trade.hanse.rights.push(Right {
                        market,
                        good: Good::Adamant,
                        holder: player,
                        until: GameMs(moment.0 + term),
                    });
                }
            })
            .await?;
        }
        "handelsposten" => {
            seed.edit(move |world| {
                let home = capital(world, player);
                enrich(world, home, numbers.rich);
            })
            .await?;
            Box::pin(route_to_eisenfall(seed, numbers)).await?;
        }
        "republik-handel" => {
            // §91: the home and the market seat of Eisenfall are republics
            seed.edit(move |world| {
                let home = capital(world, player);
                enrich(world, home, numbers.rich);
                let market = eisenfall(world);
                for place in [home, market].into_iter().flatten() {
                    world.politics.make_mut().worlds.entry(place).or_default().form = Form::Republic;
                }
            })
            .await?;
            Box::pin(route_to_eisenfall(seed, numbers)).await?;
        }
        "auftragsroute" => {
            let round = crate::game::load(seed.round).await?;
            let destination =
                eisenfall(&round.world).ok_or_else(|| laravel::Error::msg("the realm of the scenario is missing"))?;
            seed.edit(move |world| {
                let theirs = capital(world, KALTMARK);
                enrich(world, theirs, numbers.rich);
                let mine = capital(world, player);
                enrich(world, mine, numbers.rich);
            })
            .await?;
            let _ = seed
                .play(Command::Trade(TradeCommand::Hanse(HanseCommand::Offer {
                    player: KALTMARK,
                    destination,
                    good: Good::Adamant,
                    cargo: numbers.cargo,
                })))
                .await?;
        }
        "expertise-erbe" => {
            seed.edit(move |world| {
                world
                    .trade
                    .hanse
                    .expertise
                    .entry(player)
                    .or_default()
                    .insert(Good::Adamant, numbers.expertise);
            })
            .await?;
        }
        "liga" => Box::pin(league(seed)).await?,
        "handelshaus" => {
            seed.edit(move |world| {
                let home = capital(world, player);
                enrich(world, home, numbers.rich);
            })
            .await?;
        }
        "kreditgeber" => Box::pin(lender(seed, numbers)).await?,
        _ => {}
    }
    Ok(())
}

/// A house of Kreditgeber: Kaltmark lends instead of the Hanse.
async fn lender(seed: &Seed, numbers: Data) -> laravel::Result<()> {
    seed.edit_with(move |world, _, moment| {
        let theirs = capital(world, KALTMARK);
        enrich(world, theirs, numbers.cargo);
        world.trade.hanse.firms.insert(
            KALTMARK,
            Firm {
                bent: Bent::Lender,
                chosen: moment,
            },
        );
    })
    .await
}

/// A league: the player leads a guild of the Hanse with Voss, and holds
/// two exclusive rights in the market of Kaltmark, so the league shares
/// them.
async fn league(seed: &Seed) -> laravel::Result<()> {
    let player = seed.player;
    Box::pin(join_voss(seed)).await?;
    seed.edit(move |world| {
        for seat in [player, VOSS] {
            polis_core::research::teach(world, seat, polis_core::research::Tech::Communication3);
        }
    })
    .await?;
    let found = Order::Found {
        player,
        name: "Hanse von Eisenfall".to_owned(),
        sigil: "HVE".to_owned(),
        doctrine: Doctrine::Hanse,
    };
    let _ = seed.play(Command::Guild(found)).await?;
    let round = crate::game::load(seed.round).await?;
    if let Some(guild) = polis_core::guilds::guild_of(&round.world, player) {
        let _ = seed.play(Command::Guild(Order::Join { player: VOSS, guild })).await?;
    }
    seed.edit_with(move |world, settings, moment| {
        let term = settings.value(Param::TradeRightMs, moment);
        let Some(market) = eisenfall(world).map(Place::system_ref) else {
            return;
        };
        for good in [Good::Adamant, Good::Promethium] {
            world.trade.hanse.rights.push(Right {
                market,
                good,
                holder: player,
                until: GameMs(moment.0 + term),
            });
        }
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_data_reads() {
        let numbers = data().unwrap();
        assert!(numbers.minimum > numbers.cargo);
        assert!(numbers.rich > 0);
    }
}
