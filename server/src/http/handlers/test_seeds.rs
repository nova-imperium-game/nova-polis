//! `POST /api/test/seed`: builds a named situation for the e2e tests and
//! hands back one login link per seat. It exists on test and demo instances
//! with `POLIS_TEST_SEED=true` only (okf/architecture/testing.md).

use std::collections::BTreeMap;

use laravel::db;
use laravel::prelude::*;
use polis_core::guilds::{self, Doctrine, Order};
use polis_core::{Building, Command, Param, PlayerId};
use serde_json::json;

use crate::config::polis::polis;
use crate::game::seeds::{self, Seed};
use crate::game::{self, accounts, rounds};
use crate::http::handlers::seats;
use crate::models::{ROLE_ADMIN, ROLE_GM, ROLE_PLAYER, User};

/// The request.
#[laravel::input]
#[validate(anyone)]
pub struct Situation {
    #[validate(required)]
    pub situation: String,
    /// Numbers the admin changes after the start, by code.
    #[serde(default)]
    pub numbers: BTreeMap<String, i64>,
    /// How many players take a seat in the situation `lastlauf`.
    #[serde(default)]
    pub players: u32,
    /// How many of them are in a guild in the situation `lastlauf`.
    #[serde(default)]
    pub guild_members: u32,
    /// How many members each of those guilds has.
    #[serde(default)]
    pub guild_size: u32,
}

/// What the tests ask for, by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Running,
    NumberChanged,
    PlayerActed,
    NewPlayer,
    TwoPlayers,
    Load,
    RoundClosed,
    GameMaster,
}

impl Kind {
    fn named(name: &str) -> Option<Self> {
        Some(match name {
            "laufende-runde" => Kind::Running,
            "zahl-geaendert" => Kind::NumberChanged,
            "spieler-hat-gehandelt" => Kind::PlayerActed,
            "neuer-spieler" => Kind::NewPlayer,
            "zwei-spieler" => Kind::TwoPlayers,
            "lastlauf" => Kind::Load,
            "runde-beendet" => Kind::RoundClosed,
            "spielleitung" => Kind::GameMaster,
            _ => return None,
        })
    }
}

/// Seeds the situation.
///
/// # Errors
///
/// 404 where seeding is off, 422 for an unknown situation; fails when the store does.
pub async fn store(Valid(form): Valid<Situation>) -> laravel::Result<Json<serde_json::Value>> {
    if !polis().may_seed() {
        return Err(laravel::abort(StatusCode::NOT_FOUND));
    }
    if let Some(id) = form.situation.strip_prefix(SCENARIO) {
        return Box::pin(scenario(id, &form.numbers)).await;
    }
    let kind = Kind::named(&form.situation).ok_or_else(|| laravel::abort(StatusCode::UNPROCESSABLE_ENTITY))?;
    let round = game::start_round().await?;
    forget_tickets(round).await?;
    let mut logins = BTreeMap::new();
    let admin = account(round, "admin", ROLE_ADMIN, None).await?;
    logins.insert("admin".to_owned(), link(&admin));
    match kind {
        Kind::Running | Kind::NumberChanged | Kind::PlayerActed | Kind::RoundClosed | Kind::GameMaster => {
            let player = account(round, "spieler", ROLE_PLAYER, None).await?;
            let _ = seats::join(&player, round, "Lea").await?;
            logins.insert("spieler".to_owned(), link(&player));
            if kind == Kind::GameMaster {
                let master = account(round, "gm", ROLE_GM, Some("Mara")).await?;
                logins.insert("gm".to_owned(), link(&master));
            }
            if matches!(kind, Kind::PlayerActed | Kind::RoundClosed | Kind::GameMaster) {
                let command = Command::Build {
                    player: PlayerId(1),
                    building: Building::Mine,
                };
                let _ = game::play(round, command).await?;
            }
        }
        Kind::NewPlayer => {
            let player = account(round, "spieler", ROLE_PLAYER, None).await?;
            logins.insert("spieler".to_owned(), link(&player));
        }
        Kind::Load => {
            change_numbers(&admin, round, &form.numbers).await?;
            for seat in 1..=form.players {
                let name = format!("s{seat}");
                let player = account(round, &name, ROLE_PLAYER, None).await?;
                let _ = seats::join(&player, round, &format!("Spieler {seat}")).await?;
                logins.insert(name, link(&player));
            }
            guilds(round, form.guild_members, form.guild_size).await?;
        }
        Kind::TwoPlayers => {
            for (seat, name) in [("lea", "Lea"), ("tom", "Tom")] {
                let player = account(round, seat, ROLE_PLAYER, Some(name)).await?;
                logins.insert((*seat).to_owned(), link(&player));
            }
        }
    }
    if kind == Kind::RoundClosed {
        let _ = rounds::close(&admin, round).await?;
    }
    if kind != Kind::Load {
        change_numbers(&admin, round, &form.numbers).await?;
    }
    Ok(Json(json!({ "round": round, "logins": logins })))
}

/// Drops the tickets a former seed left under the same round id, so a fresh
/// seed starts without any, and takes the categories back to the start list:
/// those added since go (or are retired when a ticket uses them), the others
/// come back on under their first name.
async fn forget_tickets(round: i64) -> laravel::Result<()> {
    db::query!("DELETE FROM support_tickets WHERE round_id = {round}")
        .delete()
        .await?;
    let last = i64::try_from(START_NAMES.len()).unwrap_or_default();
    db::query!(
        "DELETE FROM ticket_categories WHERE position > {last}
         AND NOT EXISTS (SELECT 1 FROM support_tickets WHERE category_id = ticket_categories.id)"
    )
    .delete()
    .await?;
    // an added category some ticket of another round still uses is retired, its name freed
    db::query!(
        "UPDATE ticket_categories SET name = 'Entfallen ' || id, active = false WHERE position > {last}
         AND name NOT LIKE 'Entfallen %'"
    )
    .update()
    .await?;
    for (position, name) in (1_i64..).zip(START_NAMES.iter().copied()) {
        db::query!("UPDATE ticket_categories SET name = {name}, active = true WHERE position = {position}")
            .update()
            .await?;
    }
    Ok(())
}

/// Puts the first `members` seats into guilds of `size`: the first seat of
/// each group founds one, the others join it. Played on the world directly,
/// as a thousand commands would not fit the request.
async fn guilds(round: i64, members: u32, size: u32) -> laravel::Result<()> {
    if members == 0 || size == 0 {
        return Ok(());
    }
    let seed = Seed {
        round,
        player: PlayerId(1),
    };
    seed.edit_with(move |world, settings, moment| {
        let mut current = None;
        for seat in 1..=members {
            let player = PlayerId(seat);
            let order = match current {
                Some(guild) if (seat - 1) % size != 0 => Order::Join { player, guild },
                _ => Order::Found {
                    player,
                    name: format!("Lastgilde {seat}"),
                    sigil: format!("L{}", (seat - 1) / size),
                    doctrine: Doctrine::Schwurbund,
                },
            };
            let _ = world.apply(settings, moment, &Command::Guild(order));
            current = guilds::guild_of(world, player);
        }
    })
    .await
}

/// The admin changes the numbers of the test, as in the panel.
async fn change_numbers(admin: &User, round: i64, numbers: &BTreeMap<String, i64>) -> laravel::Result<()> {
    for (code, value) in numbers {
        let param = Param::from_code(code).ok_or_else(|| laravel::abort(StatusCode::UNPROCESSABLE_ENTITY))?;
        game::numbers::change(admin, round, param, *value).await?;
    }
    Ok(())
}

/// The categories of tickets a new instance starts with (migration), in order.
const START_NAMES: &[&str] = &["Fehler", "Hänge fest", "Spieler melden", "Frage", "Sonstiges"];

/// The prefix of the study's scenarios, `szenario-<id>`.
const SCENARIO: &str = "szenario-";

/// A scenario of the study: an admin, the player „Lea“ on seat 1 (login
/// `spieler`), then the seed of the system that owns the scenario.
async fn scenario(id: &str, numbers: &BTreeMap<String, i64>) -> laravel::Result<Json<serde_json::Value>> {
    let round = game::start_round().await?;
    forget_tickets(round).await?;
    let admin = account(round, "admin", ROLE_ADMIN, None).await?;
    let player = account(round, "spieler", ROLE_PLAYER, None).await?;
    let _ = seats::join(&player, round, "Lea").await?;
    for (code, value) in numbers {
        let param = Param::from_code(code).ok_or_else(|| laravel::abort(StatusCode::UNPROCESSABLE_ENTITY))?;
        game::numbers::change(&admin, round, param, *value).await?;
    }
    let seed = Seed {
        round,
        player: PlayerId(1),
    };
    Box::pin(seeds::scenario(id, &seed))
        .await
        .ok_or_else(|| laravel::abort(StatusCode::UNPROCESSABLE_ENTITY))??;
    let logins = BTreeMap::from([("admin", link(&admin)), ("spieler", link(&player))]);
    Ok(Json(json!({ "round": round, "logins": logins })))
}

async fn account(round: i64, name: &str, role: &str, invited: Option<&str>) -> laravel::Result<User> {
    accounts::open(round, name, role, invited).await
}

fn link(user: &User) -> String {
    accounts::link(user)
}
