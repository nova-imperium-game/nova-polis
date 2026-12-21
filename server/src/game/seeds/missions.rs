//! The scenarios of the missions: Lea's realm of the study, and the first
//! mission of the catalog open now; and the realm whose capital hungers with
//! „Der Lotse ohne Gilde“ open at step a (L01, L05, L06, #331).

use polis_core::gates::guild;
use polis_core::missions::{MISSIONS, Open, mission};
use polis_core::politics::{Cause, Memory};
use polis_core::universe::Good;
use polis_core::{GameMs, Param};

use super::Seed;
use super::universe::{furnish, worlds};

/// The scenarios of the missions.
pub const SCENARIOS: &[&str] = &["mission", "hunger-und-lotse"];

/// The worlds of the scenario hunger-und-lotse: the capital wants food and
/// makes none (test data).
const HUNGRY: &str = "hunger-und-lotse";

/// The worlds of the realm the scenario plays in (test data).
const WORLDS: &str = "mine-ausbauen";

/// Seeds `scenario`.
///
/// # Errors
///
/// Fails when the data or the store does.
pub async fn seed(scenario: &str, seed: &Seed) -> laravel::Result<()> {
    if scenario == HUNGRY {
        return hunger(seed).await;
    }
    let specs = worlds(WORLDS)?;
    let player = seed.player;
    let start = crate::game::load(seed.round).await?.game_time();
    seed.edit(move |world| {
        furnish(world, player, &specs);
        if let Some(first) = MISSIONS.first() {
            std::sync::Arc::make_mut(world.journals.entry(player).or_default())
                .open
                .insert(
                    first.code.to_owned(),
                    Open {
                        step: first.start.to_owned(),
                        since: start,
                        history: Vec::new(),
                        waiting: None,
                        shared: false,
                    },
                );
        }
    })
    .await
}

/// Lea's capital wants food and has had none for a week: it remembers
/// „Hunger“ and counts as hungry. Her standing with the Raumfahrergilde is
/// the start; the Lotse waits at step a.
async fn hunger(seed: &Seed) -> laravel::Result<()> {
    let specs = worlds(HUNGRY)?;
    let player = seed.player;
    seed.edit_with(move |world, settings, moment| {
        furnish(world, player, &specs);
        if world.gates.guilds.is_empty() {
            world.gates.guilds = guild::founding(settings, moment);
        }
        let week = settings.value(Param::PoliticsWeekMs, moment);
        if let Some(capital) = world.players.get(&player).and_then(|seat| seat.capital) {
            if let Some(planet) = world.universe.planets.get_mut(&capital) {
                planet.stock.insert(Good::Food, 0);
            }
            let polity = world.politics.make_mut().worlds.entry(capital).or_default();
            polity.memories.retain(|memory| memory.cause != Cause::Hunger);
            polity.memories.push(Memory {
                cause: Cause::Hunger,
                weight: -settings.value(Param::PoliticsHungerStepBad, moment),
                since: GameMs(moment.0.saturating_sub(week)),
            });
            polity.hunger_share = Some(0);
        }
        if let Some(lotse) = mission("lotse") {
            std::sync::Arc::make_mut(world.journals.entry(player).or_default())
                .open
                .insert(
                    lotse.code.to_owned(),
                    Open {
                        step: lotse.start.to_owned(),
                        since: moment,
                        history: Vec::new(),
                        waiting: None,
                        shared: false,
                    },
                );
        }
    })
    .await
}
