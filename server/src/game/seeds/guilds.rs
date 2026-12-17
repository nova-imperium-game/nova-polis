//! The scenarios of the guild: Lea leads the Eisenbund of the study with
//! three members; a call for help, a fee that is due or announced. The data
//! are test data in `server/seeds/guilds.json`, not numbers of the game.

use std::collections::BTreeMap;

use polis_core::guilds::{Doctrine, Due, GuildId, Order};
use polis_core::universe::Good;
use polis_core::{Command, GameMs};
use serde::Deserialize;

use super::Seed;
use super::universe::{furnish, worlds};
use crate::game;

/// The scenarios of the guild.
pub const SCENARIOS: &[&str] = &["gilde-mission", "gilde-regeln", "gildenabgabe", "zeitleiste"];

const DATA: &str = include_str!("../../../seeds/guilds.json");

#[derive(Deserialize)]
struct GuildSpec {
    name: String,
    sigil: String,
    doctrine: Doctrine,
}

#[derive(Deserialize)]
struct CallSpec {
    title: String,
    text: String,
    request: String,
    reward: String,
    until_ms: i64,
}

#[derive(Clone, Copy, Deserialize)]
struct FeeSpec {
    amount: i64,
    from_ms: i64,
    until_ms: i64,
}

#[derive(Deserialize)]
struct Data {
    members: Vec<String>,
    guild: GuildSpec,
    worlds: String,
    adamant: i64,
    call: CallSpec,
    owed: FeeSpec,
    announced: FeeSpec,
    scenarios: BTreeMap<String, Vec<String>>,
}

fn data() -> laravel::Result<Data> {
    Ok(serde_json::from_str(DATA)?)
}

fn refused(refusal: &polis_core::Refusal) -> laravel::Error {
    laravel::Error::msg(format!("seed refused: {refusal}"))
}

/// Seeds `scenario`.
///
/// # Errors
///
/// Fails when the data, a command or the store does.
#[expect(
    clippy::too_many_lines,
    reason = "the guild, its members, the call and the fee, in the order they are played"
)]
pub async fn seed(scenario: &str, seed: &Seed) -> laravel::Result<()> {
    let data = data()?;
    let parts = data.scenarios.get(scenario).cloned().unwrap_or_default();
    let player = seed.player;
    let specs = worlds(&data.worlds)?;
    let adamant = data.adamant;
    seed.edit(move |world| {
        furnish(world, player, &specs);
        if let Some(planet) = world
            .players
            .get(&player)
            .and_then(|player| player.capital)
            .and_then(|capital| world.universe.planets.get_mut(&capital))
        {
            planet.stock.insert(Good::Adamant, adamant);
        }
    })
    .await?;
    let mut seats = Vec::new();
    for name in &data.members {
        let events = seed
            .play(Command::Join { name: name.clone() })
            .await?
            .map_err(|refusal| refused(&refusal))?;
        if let Some(polis_core::EventKind::Joined { player, .. }) = events.first().map(|event| &event.kind) {
            seats.push(*player);
        }
    }
    let everyone: Vec<_> = seats.iter().copied().chain([player]).collect();
    seed.edit(move |world| {
        for seat in everyone {
            polis_core::research::teach(world, seat, polis_core::research::Tech::Communication3);
        }
    })
    .await?;
    let found = Order::Found {
        player,
        name: data.guild.name.clone(),
        sigil: data.guild.sigil.clone(),
        doctrine: data.guild.doctrine,
    };
    seed.play(Command::Guild(found))
        .await?
        .map_err(|refusal| refused(&refusal))?;
    for seat in &seats {
        let join = Order::Join {
            player: *seat,
            guild: GuildId(1),
        };
        seed.play(Command::Guild(join))
            .await?
            .map_err(|refusal| refused(&refusal))?;
    }
    let caller = seats.first().copied().unwrap_or(player);
    let start = game::load(seed.round).await?.game_time();
    if parts.iter().any(|part| part == "call") {
        let call = Order::Call {
            player: caller,
            title: data.call.title.clone(),
            text: data.call.text.clone(),
            request: data.call.request.clone(),
            reward: data.call.reward.clone(),
        };
        seed.play(Command::Guild(call))
            .await?
            .map_err(|refusal| refused(&refusal))?;
        let until = GameMs(start.0 + data.call.until_ms);
        seed.edit(move |world| {
            for guild in world.guilds.values_mut() {
                for call in &mut guild.calls {
                    call.until = until;
                }
            }
        })
        .await?;
    }
    let fees: Vec<FeeSpec> = parts
        .iter()
        .filter_map(|part| match part.as_str() {
            "owed" => Some(data.owed),
            "announced" => Some(data.announced),
            _ => None,
        })
        .collect();
    if !fees.is_empty() {
        seed.edit(move |world| {
            let Some(guild) = world.guilds.get_mut(&GuildId(1)) else {
                return;
            };
            let period = guild.next_period;
            if let Some(member) = guild.members.get_mut(&player) {
                for planned in fees {
                    member.dues.insert(
                        period,
                        Due {
                            amount: planned.amount,
                            from: GameMs(start.0 + planned.from_ms),
                            until: GameMs(start.0 + planned.until_ms),
                            paid: None,
                        },
                    );
                }
            }
        })
        .await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_scenario_has_its_parts() {
        let data = data().unwrap();
        for scenario in SCENARIOS {
            assert!(data.scenarios.contains_key(*scenario), "{scenario}");
        }
        assert!(worlds(&data.worlds).is_ok());
        assert_eq!(data.guild.doctrine, Doctrine::Schwurbund);
    }
}
