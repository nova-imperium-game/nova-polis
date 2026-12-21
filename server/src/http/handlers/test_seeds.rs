//! `POST /api/test/seed`: builds a named situation for the e2e tests and
//! hands back one login link per seat. It exists on test and demo instances
//! with `POLIS_TEST_SEED=true` only (okf/architecture/testing.md).

use std::collections::BTreeMap;

use laravel::db;
use laravel::prelude::*;
use polis_core::guilds::{self, Doctrine, Order};
use polis_core::trade::{TradeCommand, TradeEvent};
use polis_core::{Building, Command, EventKind, GameMs, Good, Param, PlayerId, Settings, stages};
use serde_json::json;

use laravel::time::ToSpan;

use crate::auth::{self, links::Purpose};
use crate::config::polis::polis;
use crate::game::seeds::{self, Seed};
use crate::game::{self, account_watch, accounts, rounds};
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
    Watch,
    WatchCase,
    Invitations,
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
            "mehrfachkonten" => Kind::Watch,
            "mehrfachkonten-fall" => Kind::WatchCase,
            "einladungen" => Kind::Invitations,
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
    let round = start(true).await?;
    let mut logins = BTreeMap::new();
    let mut offers = Vec::new();
    let admin = account(round, "admin", ROLE_ADMIN, None).await?;
    logins.insert("admin".to_owned(), link(&admin));
    match kind {
        Kind::Invitations => return invitations(round, &admin).await,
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
        Kind::Watch | Kind::WatchCase => {
            offers = account_watch(round, &mut logins, kind == Kind::WatchCase).await?;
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
    Ok(Json(json!({ "round": round, "logins": logins, "offers": offers })))
}

/// The address of both accounts in the situation `mehrfachkonten-fall`.
const SHARED_ADDRESS: &str = "203.0.113.7";

/// The situations of the detection of multiple accounts: the players „Lea“
/// (seat 1) and „Tom“ (seat 2), Tom with two offers at the Börse that Lea can
/// take; the detection is off. With `case`, it is on, both accounts acted
/// from one address, Lea took the first offer and the sweep opened the case.
/// Returns the numbers of the offers.
async fn account_watch(round: i64, logins: &mut BTreeMap<String, String>, case: bool) -> laravel::Result<Vec<u32>> {
    // The cases are server-wide: the situation starts with none of earlier seeds.
    laravel::db::query!("DELETE FROM account_cases").update().await?;
    let mut accounts = Vec::new();
    for (key, name) in [("lea", "Lea"), ("tom", "Tom")] {
        let player = account(round, name, ROLE_PLAYER, None).await?;
        let _ = seats::join(&player, round, name).await?;
        logins.insert(key.to_owned(), link(&player));
        accounts.push(player);
    }
    let data: WatchData = serde_json::from_str(WATCH)?;
    let (lea, tom) = (PlayerId(1), PlayerId(1 + 1));
    let seed = Seed { round, player: lea };
    seed.edit(move |world| {
        for (player, good) in [(lea, Good::Psikristall), (tom, Good::Adamant)] {
            let capital = world.players.get(&player).and_then(|seat| seat.capital);
            if let Some(planet) = capital.and_then(|place| world.universe.planets.get_mut(&place)) {
                *planet.stock.entry(good).or_default() += data.stock;
            }
        }
    })
    .await?;
    let capital = game::load(round)
        .await?
        .world
        .players
        .get(&tom)
        .and_then(|seat| seat.capital)
        .ok_or_else(|| laravel::abort(StatusCode::UNPROCESSABLE_ENTITY))?;
    let mut offers = Vec::new();
    for _ in 0..data.offers {
        let post = TradeCommand::Post {
            player: tom,
            world: capital,
            give: Good::Adamant,
            give_amount: data.give,
            take: Good::Psikristall,
            take_amount: data.take,
        };
        for event in seed.play(Command::Trade(post)).await?.unwrap_or_default() {
            if let EventKind::Trade(TradeEvent::OfferPosted { offer, .. }) = event.kind {
                offers.push(offer);
            }
        }
    }
    if case {
        account_watch::store_detection(true).await?;
        for account in &accounts {
            account_watch::mark(i64::try_from(account.id).unwrap_or(i64::MAX), SHARED_ADDRESS).await?;
        }
        let place = game::load(round)
            .await?
            .world
            .players
            .get(&lea)
            .and_then(|seat| seat.capital)
            .ok_or_else(|| laravel::abort(StatusCode::UNPROCESSABLE_ENTITY))?;
        if let Some(offer) = offers.first() {
            let take = TradeCommand::Accept {
                player: lea,
                offer: *offer,
                world: place,
            };
            let _ = seed.play(Command::Trade(take)).await?;
        }
        account_watch::sweep().await?;
    }
    Ok(offers)
}

/// Two open invitations by mail (issue #169): a player and a second admin,
/// at addresses unique to the round. Hands back the links of the mails
/// (`links`) and the addresses (`emails`).
async fn invitations(round: i64, admin: &User) -> laravel::Result<Json<serde_json::Value>> {
    let mut links = BTreeMap::new();
    let mut emails = BTreeMap::new();
    for (seat, name, role) in [("spieler", "Mara", ROLE_PLAYER), ("verwalter", "Ada", ROLE_ADMIN)] {
        let address = format!("{seat}-{round}@example.org");
        let invited = (role == ROLE_PLAYER).then_some(name);
        let account = accounts::open(round, name, &address, role, invited)
            .await?
            .map_err(laravel::Error::msg)?;
        let token = auth::links::issue(
            account.id,
            Purpose::Invite,
            Param::AccountInviteHours.spec().default.hours(),
        )
        .await?;
        links.insert(seat, format!("/konto/passwort/{token}"));
        emails.insert(seat, address);
    }
    Ok(Json(
        json!({ "round": round, "logins": { "admin": link(admin) }, "links": links, "emails": emails }),
    ))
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
            polis_core::research::teach(world, player, polis_core::research::Tech::Communication3);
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

/// The test data of the detection of multiple accounts.
const WATCH: &str = include_str!("../../../seeds/watch.json");

/// The stock put on the capitals for the offers, the offers Tom makes and
/// what each gives and asks (test data, not numbers of the game).
#[derive(Clone, Copy, serde::Deserialize)]
struct WatchData {
    stock: i64,
    offers: u32,
    give: i64,
    take: i64,
}

/// The scenarios of the first hours start at the landing; every other
/// situation of the tests plays with every stage open (`stage.floor`), so the
/// menu holds every window as before the stages.
const FIRST_START: &str = "einstieg-";

/// Starts the round of a test situation, with every stage open or at the
/// landing as a real round starts.
async fn start(every_stage_open: bool) -> laravel::Result<i64> {
    let mut settings = Settings::defaults();
    if every_stage_open {
        let last = i64::try_from(stages::LAST).map_err(|error| laravel::Error::msg(error.to_string()))?;
        settings
            .change(Param::StageFloor, last, GameMs(0), false)
            .map_err(|error| laravel::Error::msg(error.to_string()))?;
    }
    db::transaction(async |transaction| game::insert_round(transaction, None, &settings).await).await
}

/// The prefix of the study's scenarios, `szenario-<id>`.
const SCENARIO: &str = "szenario-";

/// A scenario of the study: an admin, the player „Lea“ on seat 1 (login
/// `spieler`), then the seed of the system that owns the scenario.
async fn scenario(id: &str, numbers: &BTreeMap<String, i64>) -> laravel::Result<Json<serde_json::Value>> {
    let round = start(!id.starts_with(FIRST_START)).await?;
    let admin = account(round, "admin", ROLE_ADMIN, None).await?;
    let player = account(round, "spieler", ROLE_PLAYER, None).await?;
    let _ = seats::join(&player, round, "Lea").await?;
    let rival = if seeds::belts::SCENARIOS.contains(&id) {
        let rival = account(round, "kaltmark", ROLE_PLAYER, None).await?;
        let _ = seats::join(&rival, round, seeds::belts::RIVAL).await?;
        Some(rival)
    } else {
        None
    };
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
    let mut logins = BTreeMap::from([("admin", link(&admin)), ("spieler", link(&player))]);
    if let Some(rival) = &rival {
        logins.insert("kaltmark", link(rival));
    }
    Ok(Json(json!({ "round": round, "logins": logins })))
}

async fn account(round: i64, name: &str, role: &str, invited: Option<&str>) -> laravel::Result<User> {
    accounts::seeded(round, name, role, invited).await
}

fn link(user: &User) -> String {
    accounts::link(user)
}
