//! `POST /api/test/seed`: builds a named situation for the e2e tests and
//! hands back one login link per seat. It exists on test and demo instances
//! with `POLIS_TEST_SEED=true` only (okf/architecture/testing.md).

use std::collections::BTreeMap;

use laravel::model::create;
use laravel::prelude::*;
use polis_core::{Building, Command, Param, PlayerId};
use serde_json::json;

use crate::config::polis::polis;
use crate::game;
use crate::http::handlers::seats;
use crate::models::{ROLE_ADMIN, ROLE_PLAYER, User};

/// The request.
#[laravel::input]
#[validate(anyone)]
pub struct Situation {
    #[validate(required)]
    pub situation: String,
    /// Numbers the admin changes after the start, by code.
    #[serde(default)]
    pub numbers: BTreeMap<String, i64>,
}

/// What the tests ask for, by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Running,
    NumberChanged,
    PlayerActed,
    NewPlayer,
    TwoPlayers,
}

impl Kind {
    fn named(name: &str) -> Option<Self> {
        Some(match name {
            "laufende-runde" => Kind::Running,
            "zahl-geaendert" => Kind::NumberChanged,
            "spieler-hat-gehandelt" => Kind::PlayerActed,
            "neuer-spieler" => Kind::NewPlayer,
            "zwei-spieler" => Kind::TwoPlayers,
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
    let kind = Kind::named(&form.situation).ok_or_else(|| laravel::abort(StatusCode::UNPROCESSABLE_ENTITY))?;
    let round = game::start_round().await?;
    let mut logins = BTreeMap::new();
    let admin = account(round, "admin", ROLE_ADMIN, None).await?;
    logins.insert("admin", link(&admin));
    match kind {
        Kind::Running | Kind::NumberChanged | Kind::PlayerActed => {
            let player = account(round, "spieler", ROLE_PLAYER, None).await?;
            let _ = seats::join(&player, round, "Lea").await?;
            logins.insert("spieler", link(&player));
            if kind == Kind::PlayerActed {
                let command = Command::Build {
                    player: PlayerId(1),
                    building: Building::Mine,
                };
                let _ = game::play(round, command).await?;
            }
        }
        Kind::NewPlayer => {
            let player = account(round, "spieler", ROLE_PLAYER, None).await?;
            logins.insert("spieler", link(&player));
        }
        Kind::TwoPlayers => {
            for (seat, name) in [("lea", "Lea"), ("tom", "Tom")] {
                let player = account(round, seat, ROLE_PLAYER, Some(name)).await?;
                logins.insert(seat, link(&player));
            }
        }
    }
    for (code, value) in &form.numbers {
        let param = Param::from_code(code).ok_or_else(|| laravel::abort(StatusCode::UNPROCESSABLE_ENTITY))?;
        game::numbers::change(&admin, round, param, *value).await?;
    }
    Ok(Json(json!({ "round": round, "logins": logins })))
}

async fn account(round: i64, name: &str, role: &str, invited: Option<&str>) -> laravel::Result<User> {
    let token = laravel::str::uuid().to_string();
    let email = format!("{token}@test.invalid");
    let password = laravel::str::uuid().to_string();
    let user = create!(User {
        name: name,
        email: &email,
        password: &password,
        role: role,
        round_id: round,
        invited_name: invited.map(str::to_owned),
        login_token: &token,
    })
    .await?;
    Ok(user)
}

fn link(user: &User) -> String {
    format!("/anmelden/{}", user.login_token.clone().unwrap_or_default())
}
