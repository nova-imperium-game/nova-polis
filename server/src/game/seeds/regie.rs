//! The scenarios of the director and the ledger (okf/features/v3-systemic-interplay.md,
//! sections 4 and 5): Lea with a mine, the law „Steuern“ on „hoch“ and its
//! consequence in the ledger, one bad major event of the director, and a
//! second realm „Tom“ on Dornhall with a secret fact of its own; and the
//! quiet realm whose director is seeded and has just struck.

use polis_core::politics::Law;
use polis_core::{Command, GameMs, PlayerId, director, ledger};

use super::Seed;

/// The scenarios of the director.
pub const SCENARIOS: &[&str] = &["regie-chronik", "regie-ruhe"];

/// The situations of the scenarios, as test data (`server/seeds/regie.json`).
const DATA: &str = include_str!("../../../seeds/regie.json");

/// The numbers of the scenarios.
#[derive(Clone, Copy, Debug, serde::Deserialize)]
struct Data {
    /// The seed of the director.
    director_seed: u64,
    /// The option of the law „Steuern“ Lea set (the index of „hoch“).
    law_option: usize,
    /// The mood the law moved.
    mood: i64,
}

/// Seeds `scenario`.
///
/// # Errors
///
/// Fails when the store does.
pub async fn seed(scenario: &str, seed: &Seed) -> laravel::Result<()> {
    let data: Data = serde_json::from_str(DATA)?;
    let player = seed.player;
    if scenario == "regie-chronik" {
        let rival = seed
            .play(Command::Join { name: "Tom".to_owned() })
            .await?
            .map_err(|refusal| laravel::Error::msg(refusal.to_string()))?
            .iter()
            .find_map(|event| match &event.kind {
                polis_core::EventKind::Joined { player, .. } => Some(*player),
                _ => None,
            })
            .ok_or_else(|| laravel::Error::msg("the rival took no seat"))?;
        seed.edit_with(move |world, settings, moment| {
            name_capital(world, player, "Aurelia");
            name_capital(world, rival, "Dornhall");
            ledger::note_build(world, settings, GameMs(0), player, "Mine", 1);
            ledger::note_law(
                world,
                settings,
                GameMs(0),
                player,
                &Law::Taxes,
                data.law_option,
                data.mood,
            );
            let secret = world.ledger.record(
                settings,
                moment,
                ledger::Draft {
                    subject: rival,
                    actor: ledger::Actor::Player(rival),
                    kind: ledger::Kind::Build,
                    weight: 0,
                    place: world.players.get(&rival).and_then(|realm| realm.capital),
                    cause: ledger::Cause::Act(rival),
                    note: "Dornhall rüstet im Verborgenen".to_owned(),
                },
            );
            if let Some(fact) = world.ledger.get_mut(rival, secret) {
                fact.secret = true;
            }
            world.ledger.seed = data.director_seed;
            director::strike(world, settings, player, GameMs(0));
        })
        .await
    } else {
        seed.edit_with(move |world, settings, _moment| {
            world.ledger.seed = data.director_seed;
            director::strike(world, settings, player, GameMs(0));
        })
        .await
    }
}

fn name_capital(world: &mut polis_core::World, seat: PlayerId, name: &str) {
    if let Some(planet) = world
        .players
        .get(&seat)
        .and_then(|realm| realm.capital)
        .and_then(|place| world.universe.planets.get_mut(&place))
    {
        name.clone_into(&mut planet.name);
    }
}
