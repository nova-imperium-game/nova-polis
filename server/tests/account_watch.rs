//! The detection of multiple accounts, part 1 of Kat/L-10 „Mehrfachkonten und
//! Absprachen“ (issue #13, ported from nova-imperium's
//! okf/features/account-watch.md): one server-wide switch, marks of salted
//! address hashes per minute, contacts between accounts (the commands of
//! `polis_core::contacts`), an hourly sweep that reports a pair with a
//! contact and a shared address as a case, the admin tab „Mehrfachkonten“,
//! 30 days of keeping and the deletion of an account. No case ever
//! suspends anyone.
//!
//! Tables the tests read: `account_marks` (`user_id`, one row per account,
//! minute and address hash), `account_contacts` (`from_user`, `to_user`),
//! `account_cases` (`account_a`, `account_b`, `closed_ms`, null while open).
#![allow(clippy::expect_used, reason = "a test helper fails loudly")]

use std::collections::BTreeSet;
use std::net::IpAddr;

use app::game::account_watch::{self, Mark, Touch};
use app::game::accounts;
use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

const SHARED: [u8; 4] = [203, 0, 113, 7];
const OTHER: [u8; 4] = [198, 51, 100, 20];
const DAY_MS: i64 = 86_400_000;

fn test_instance() -> Application {
    app::testing::configure()
        .with_envs([("POLIS_INSTANCE", "test"), ("POLIS_TEST_SEED", "true")])
        .create()
}

fn trusting_instance() -> Application {
    app::testing::configure()
        .with_envs([
            ("POLIS_INSTANCE", "test"),
            ("POLIS_TEST_SEED", "true"),
            ("POLIS_TRUST_PROXY", "true"),
        ])
        .create()
}

/// The seed `mehrfachkonten`: an admin and two seated players, „Lea“ (login
/// `lea`, seat 1) and „Tom“ (login `tom`, seat 2); Tom has two offers at the
/// Börse that Lea can take (`offers`); the detection is off.
async fn seed(app: &Application) -> serde_json::Value {
    let response = app
        .post("/api/test/seed")
        .json(json!({ "situation": "mehrfachkonten" }))
        .await;
    response.assert_ok();
    response.json()
}

async fn account(seeded: &serde_json::Value, key: &str) -> User {
    let link = seeded["logins"][key].as_str().expect("a login link");
    let token = link.trim_start_matches("/anmelden/").to_owned();
    User::query()
        .filter(User::login_token.eq(token))
        .first()
        .await
        .expect("the store")
        .expect("the account")
}

fn offer(seeded: &serde_json::Value, index: usize) -> String {
    seeded["offers"][index].as_i64().expect("an offer of Tom").to_string()
}

fn id(user: &User) -> i64 {
    i64::try_from(user.id).expect("an id")
}

async fn switch(app: &Application, admin: &User, active: bool) {
    app.put("/admin/mehrfachkonten/erkennung")
        .acting_as(admin)
        .form([("active", if active { "1" } else { "0" })])
        .await
        .assert_redirect_to("/admin/mehrfachkonten");
}

/// An action of the Börse from `address`: take the offer `argument`.
async fn act(app: &Application, player: &User, address: [u8; 4], argument: &str) {
    app.post("/handeln")
        .acting_as(player)
        .with_ip(IpAddr::from(address))
        .form([("window", "boerse"), ("name", "annehmen"), ("argument", argument)])
        .await
        .assert_redirect_to("/");
}

/// An action that is refused (no such offer): it still leaves a mark.
async fn refused(app: &Application, player: &User, address: [u8; 4]) {
    act(app, player, address, "999999").await;
}

fn number(record: Option<db::Row>) -> i64 {
    record.expect("a count").try_get("n").expect("n")
}

/// The rows of a table of the account watch, of one account or of all.
async fn count(table: &str, account: Option<i64>) -> i64 {
    let user = account.unwrap_or_default();
    let every = account.is_none();
    let record = match table {
        "account_marks" => {
            db::query!("SELECT count(*) AS n FROM account_marks WHERE {every} OR user_id = {user}")
                .select_one()
                .await
        }
        "account_contacts" => {
            db::query!(
                "SELECT count(*) AS n FROM account_contacts
                 WHERE {every} OR from_user = {user} OR to_user = {user}"
            )
            .select_one()
            .await
        }
        _ => {
            db::query!(
                "SELECT count(*) AS n FROM account_cases
                 WHERE {every} OR account_a = {user} OR account_b = {user}"
            )
            .select_one()
            .await
        }
    };
    number(record.expect("the store"))
}

async fn open_cases() -> Vec<serde_json::Value> {
    let cases = account_watch::open_cases().await.expect("the store");
    serde_json::to_value(cases)
        .expect("cases as JSON")
        .as_array()
        .expect("a list")
        .clone()
}

async fn sweep() {
    account_watch::sweep().await.expect("the sweep");
}

/// Lea and Tom act from one address and Lea takes Tom's first offer.
async fn one_case(app: &Application, seeded: &serde_json::Value) -> (User, User, User) {
    let admin = account(seeded, "admin").await;
    let lea = account(seeded, "lea").await;
    let tom = account(seeded, "tom").await;
    switch(app, &admin, true).await;
    refused(app, &tom, SHARED).await;
    act(app, &lea, SHARED, &offer(seeded, 0)).await;
    sweep().await;
    (admin, lea, tom)
}

// --- pure parts ------------------------------------------------------------

#[test]
fn the_address_hash_is_hmac_sha256_in_hex() {
    // Two fresh salts of the server, so no key is written into the test.
    let salt = account_watch::load_salt(&scratch("hash-a")).expect("a salt");
    let other = account_watch::load_salt(&scratch("hash-b")).expect("another salt");
    let hash = account_watch::address_hash(&salt, "203.0.113.7");
    assert_eq!(hash.len(), 64, "SHA-256 in hex: {hash}");
    assert!(
        hash.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()),
        "{hash}"
    );
    let bytes: Vec<u8> = (0..hash.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&hash[at..at + 2], 16).expect("hex"))
        .collect();
    let mut check = <hmac::Hmac<sha2::Sha256> as hmac::KeyInit>::new_from_slice(&salt).expect("any key length");
    hmac::Mac::update(&mut check, b"203.0.113.7");
    assert!(
        hmac::Mac::verify_slice(check, &bytes).is_ok(),
        "the HMAC-SHA-256 of the address"
    );
    assert_ne!(hash, account_watch::address_hash(&other, "203.0.113.7"));
}

fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("polis-salt-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a scratch folder");
    dir.join("address-salt")
}

#[test]
fn the_salt_is_made_at_the_first_start_and_kept() {
    let path = scratch("first");
    let salt = account_watch::load_salt(&path).expect("a new salt");
    assert!(salt.len() >= 32, "{} bytes", salt.len());
    assert!(path.exists(), "the salt file is written");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&path).expect("the salt file").permissions().mode();
        assert_eq!(mode & 0o777, 0o600, "only the owner reads the salt");
    }
    assert_eq!(account_watch::load_salt(&path).expect("the same salt"), salt);
}

#[test]
fn an_empty_or_broken_salt_file_stops_the_start() {
    let path = scratch("empty");
    std::fs::write(&path, "").expect("an empty file");
    assert!(account_watch::load_salt(&path).is_err(), "an empty salt file");
    let path = scratch("broken");
    std::fs::write(&path, "kein Salz\n").expect("a broken file");
    assert!(account_watch::load_salt(&path).is_err(), "a broken salt file");
}

fn mark(account: i64, days_ago: i64, address: &str) -> Mark {
    Mark {
        account,
        minute_ms: 100 * DAY_MS - days_ago * DAY_MS,
        address: address.to_owned(),
    }
}

fn touch(from: i64, to: i64, days_ago: i64) -> Touch {
    Touch {
        from,
        to,
        at_ms: 100 * DAY_MS - days_ago * DAY_MS,
    }
}

/// The window starts 30 days before day 100.
const SINCE: i64 = 70 * DAY_MS;

#[test]
fn a_pair_needs_a_contact_and_a_shared_address_both_within_the_window() {
    let pair = BTreeSet::from([(1, 2)]);
    let shared = [mark(1, 3, "h1"), mark(2, 20, "h1")];
    assert_eq!(account_watch::suspect_pairs(&shared, &[touch(1, 2, 1)], SINCE), pair);
    // The direction of the contact does not matter; the pair is ordered.
    assert_eq!(account_watch::suspect_pairs(&shared, &[touch(2, 1, 1)], SINCE), pair);
    // No contact, or a contact of others.
    assert!(account_watch::suspect_pairs(&shared, &[], SINCE).is_empty());
    assert!(account_watch::suspect_pairs(&shared, &[touch(1, 3, 1)], SINCE).is_empty());
    // A contact but no shared address.
    let apart = [mark(1, 3, "h1"), mark(2, 3, "h2")];
    assert!(account_watch::suspect_pairs(&apart, &[touch(1, 2, 1)], SINCE).is_empty());
    // A mark or a contact older than the window does not count.
    let old = [mark(1, 3, "h1"), mark(2, 31, "h1")];
    assert!(account_watch::suspect_pairs(&old, &[touch(1, 2, 1)], SINCE).is_empty());
    assert!(account_watch::suspect_pairs(&shared, &[touch(1, 2, 31)], SINCE).is_empty());
    // A contact with oneself is none.
    let alone = [mark(1, 3, "h1")];
    assert!(account_watch::suspect_pairs(&alone, &[touch(1, 1, 1)], SINCE).is_empty());
}

#[test]
fn every_pair_of_a_shared_address_with_a_contact_counts_on_its_own() {
    let marks = [mark(1, 1, "h1"), mark(2, 1, "h1"), mark(3, 1, "h1"), mark(4, 1, "h9")];
    let touches = [touch(3, 1, 1), touch(2, 4, 1)];
    assert_eq!(
        account_watch::suspect_pairs(&marks, &touches, SINCE),
        BTreeSet::from([(1, 3)])
    );
}

// --- over HTTP and the store --------------------------------------------------

#[laravel::test(app = test_instance)]
async fn players_stay_out_of_the_tab(app: Application) {
    let seeded = seed(&app).await;
    let lea = account(&seeded, "lea").await;
    app.get("/admin/mehrfachkonten")
        .acting_as(&lea)
        .await
        .assert_forbidden();
    app.put("/admin/mehrfachkonten/erkennung")
        .acting_as(&lea)
        .form([("active", "1")])
        .await
        .assert_forbidden();
}

#[laravel::test(app = test_instance)]
async fn while_off_nothing_is_computed_or_kept(app: Application) {
    let seeded = seed(&app).await;
    let admin = account(&seeded, "admin").await;
    let lea = account(&seeded, "lea").await;
    let tom = account(&seeded, "tom").await;
    app.get("/admin/mehrfachkonten")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Mehrfachkonten")
        .equals("detection", false)
        .satisfies("cases", |cases: Vec<serde_json::Value>| cases.is_empty());
    refused(&app, &tom, SHARED).await;
    act(&app, &lea, SHARED, &offer(&seeded, 0)).await;
    sweep().await;
    assert_eq!(count("account_marks", None).await, 0);
    assert_eq!(count("account_contacts", None).await, 0);
    assert_eq!(count("account_cases", None).await, 0);
}

#[laravel::test(app = test_instance)]
async fn the_switch_is_audited_and_kept_across_rounds(app: Application) {
    let seeded = seed(&app).await;
    let admin = account(&seeded, "admin").await;
    switch(&app, &admin, true).await;
    app.get("/admin/mehrfachkonten")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("detection", true);
    app.get("/admin/protokoll?aktion=admin.write")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("lines.0.role", "admin")
        .equals("lines.0.subject", "Erkennung von Mehrfachkonten")
        .equals("lines.0.detail", "aus → an");
    app.post("/admin/runden/neu")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/runden");
    assert!(
        account_watch::detection().await.expect("the store"),
        "kept in the new round"
    );
    let admin = account(&seeded, "admin").await;
    switch(&app, &admin, false).await;
    assert!(!account_watch::detection().await.expect("the store"));
}

#[laravel::test(app = test_instance)]
async fn an_action_leaves_one_mark_a_minute_with_the_hash_never_the_address(app: Application) {
    let seeded = seed(&app).await;
    let admin = account(&seeded, "admin").await;
    let lea = account(&seeded, "lea").await;
    switch(&app, &admin, true).await;
    app.freeze_second();
    refused(&app, &lea, SHARED).await;
    refused(&app, &lea, SHARED).await;
    assert_eq!(count("account_marks", Some(id(&lea))).await, 1, "one mark a minute");
    let rows = db::query!("SELECT row_to_json(marks)::text AS row FROM account_marks AS marks")
        .select()
        .await
        .expect("the store");
    let text: String = rows
        .iter()
        .map(|row| row.try_get::<String>("row").expect("row"))
        .collect();
    assert!(!text.contains("203.0.113.7"), "no plain address: {text}");
    let salt = account_watch::salt().expect("the salt of the server");
    assert!(
        text.contains(&account_watch::address_hash(&salt, "203.0.113.7")),
        "the salted hash: {text}"
    );
    app.travel(2.minutes());
    refused(&app, &lea, SHARED).await;
    assert_eq!(count("account_marks", Some(id(&lea))).await, 2, "a new minute");
}

#[laravel::test(app = test_instance)]
async fn a_shared_address_and_a_contact_make_one_case_that_counts_new_contacts(app: Application) {
    let seeded = seed(&app).await;
    let (admin, lea, _tom) = one_case(&app, &seeded).await;
    let cases = open_cases().await;
    assert_eq!(cases.len(), 1, "{cases:?}");
    assert_eq!(cases[0]["kind"], "Mehrfachkonten");
    assert_eq!(cases[0]["accounts"], json!(["Lea", "Tom"]));
    assert_eq!(cases[0]["times"], 1);
    assert_eq!(cases[0]["contacts"].as_array().map(Vec::len), Some(1));
    assert_eq!(cases[0]["contacts"][0]["from"], "Lea");
    assert_eq!(cases[0]["contacts"][0]["to"], "Tom");
    assert_eq!(cases[0]["contacts"][0]["kind"], "Börsenhandel");
    let first = cases[0]["first"].clone();

    // A new case goes into the log as an entry of the system.
    app.get("/admin/protokoll?aktion=account.case")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("lines.0.role", "system")
        .equals("lines.0.subject", "Mehrfachkonten")
        .satisfies("lines.0.detail", |detail: String| {
            detail.contains("Lea") && detail.contains("Tom")
        });

    // The same contact is not reported again.
    sweep().await;
    let cases = open_cases().await;
    assert_eq!(cases.len(), 1);
    assert_eq!(cases[0]["times"], 1);
    assert_eq!(cases[0]["contacts"].as_array().map(Vec::len), Some(1));

    // A new contact counts once more in the same case.
    app.travel(5.minutes());
    act(&app, &lea, SHARED, &offer(&seeded, 1)).await;
    sweep().await;
    let cases = open_cases().await;
    assert_eq!(cases.len(), 1, "one open case per pair");
    assert_eq!(cases[0]["times"], 2);
    assert_eq!(cases[0]["first"], first);
    assert_ne!(cases[0]["last"], first);
    assert_eq!(cases[0]["contacts"].as_array().map(Vec::len), Some(2));
    let logged = db::query!("SELECT count(*) AS n FROM audit_entries WHERE action = 'account.case'")
        .select_one()
        .await
        .expect("the store")
        .expect("a count")
        .try_get::<i64>("n")
        .expect("n");
    assert_eq!(logged, 1, "only a new case is logged");

    // Nobody is suspended: Lea plays on.
    app.get("/fenster/boerse").acting_as(&lea).await.assert_ok();
}

#[laravel::test(app = test_instance)]
async fn no_case_without_a_contact_or_without_a_shared_address(app: Application) {
    let seeded = seed(&app).await;
    let admin = account(&seeded, "admin").await;
    let lea = account(&seeded, "lea").await;
    let tom = account(&seeded, "tom").await;
    switch(&app, &admin, true).await;
    // One address, no contact (a refused take reaches nobody).
    refused(&app, &lea, SHARED).await;
    refused(&app, &tom, SHARED).await;
    sweep().await;
    assert_eq!(open_cases().await, Vec::<serde_json::Value>::new());
    assert_eq!(count("account_contacts", None).await, 0);
}

#[laravel::test(app = test_instance)]
async fn a_contact_from_two_addresses_is_no_case(app: Application) {
    let seeded = seed(&app).await;
    let admin = account(&seeded, "admin").await;
    let lea = account(&seeded, "lea").await;
    let tom = account(&seeded, "tom").await;
    switch(&app, &admin, true).await;
    refused(&app, &tom, OTHER).await;
    act(&app, &lea, SHARED, &offer(&seeded, 0)).await;
    sweep().await;
    assert_eq!(count("account_contacts", None).await, 1, "the contact is kept");
    assert_eq!(open_cases().await, Vec::<serde_json::Value>::new());
}

/// Two different peers that name one forwarded client address.
async fn behind_a_proxy(app: &Application, seeded: &serde_json::Value, header: &str) {
    let admin = account(seeded, "admin").await;
    let lea = account(seeded, "lea").await;
    let tom = account(seeded, "tom").await;
    switch(app, &admin, true).await;
    app.post("/handeln")
        .acting_as(&tom)
        .with_ip(IpAddr::from([10_u8, 0, 0, 2]))
        .header(header, "198.51.100.9")
        .form([("window", "boerse"), ("name", "annehmen"), ("argument", "999999")])
        .await
        .assert_redirect_to("/");
    app.post("/handeln")
        .acting_as(&lea)
        .with_ip(IpAddr::from([10_u8, 0, 0, 3]))
        .header(header, "198.51.100.9")
        .form([
            ("window", "boerse"),
            ("name", "annehmen"),
            ("argument", offer(seeded, 0).as_str()),
        ])
        .await
        .assert_redirect_to("/");
    sweep().await;
}

#[laravel::test(app = test_instance)]
async fn forwarded_addresses_are_ignored_unless_the_proxy_is_trusted(app: Application) {
    let seeded = seed(&app).await;
    behind_a_proxy(&app, &seeded, "x-forwarded-for").await;
    assert_eq!(open_cases().await, Vec::<serde_json::Value>::new(), "the peers differ");
}

#[laravel::test(app = trusting_instance)]
async fn behind_a_trusted_proxy_the_forwarded_address_counts(app: Application) {
    let seeded = seed(&app).await;
    behind_a_proxy(&app, &seeded, "x-forwarded-for").await;
    assert_eq!(open_cases().await.len(), 1);
}

#[laravel::test(app = trusting_instance)]
async fn behind_a_trusted_proxy_x_real_ip_counts_too(app: Application) {
    let seeded = seed(&app).await;
    behind_a_proxy(&app, &seeded, "x-real-ip").await;
    assert_eq!(open_cases().await.len(), 1);
}

#[laravel::test(app = test_instance)]
async fn the_tab_shows_a_case_and_the_admin_closes_it(app: Application) {
    let seeded = seed(&app).await;
    let (admin, _lea, _tom) = one_case(&app, &seeded).await;
    let page = app.get("/admin/mehrfachkonten").acting_as(&admin).await;
    page.assert_inertia()
        .component("Admin/Mehrfachkonten")
        .equals("detection", true)
        .equals("cases.0.kind", "Mehrfachkonten")
        .equals("cases.0.accounts", json!(["Lea", "Tom"]))
        .equals("cases.0.times", 1)
        .equals("cases.0.contacts.0.kind", "Börsenhandel")
        .satisfies("cases.0.first", |when: String| when.ends_with("UTC"))
        .satisfies("cases.0.last", |when: String| when.ends_with("UTC"));
    let case = open_cases().await[0]["id"].as_i64().expect("the id of the case");
    app.post(format!("/admin/mehrfachkonten/{case}/erledigt"))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/mehrfachkonten");
    assert_eq!(open_cases().await, Vec::<serde_json::Value>::new());
    app.get("/admin/protokoll?aktion=admin.write")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("lines.0.subject", "Mehrfachkonten")
        .satisfies("lines.0.detail", |detail: String| {
            detail.contains("Erledigt") && detail.contains("Lea") && detail.contains("Tom")
        });
}

#[laravel::test(app = test_instance)]
async fn marks_and_contacts_go_after_30_days_closed_cases_30_days_after_closing(app: Application) {
    let seeded = seed(&app).await;
    let (admin, _lea, _tom) = one_case(&app, &seeded).await;
    app.travel(31.days());
    sweep().await;
    assert_eq!(count("account_marks", None).await, 0);
    assert_eq!(count("account_contacts", None).await, 0);
    let cases = open_cases().await;
    assert_eq!(cases.len(), 1, "an open case stays until the admin closes it");
    let case = cases[0]["id"].as_i64().expect("the id of the case");
    app.post(format!("/admin/mehrfachkonten/{case}/erledigt"))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/mehrfachkonten");
    app.travel(29.days());
    sweep().await;
    assert_eq!(count("account_cases", None).await, 1, "closed 29 days ago");
    app.travel(2.days());
    sweep().await;
    assert_eq!(count("account_cases", None).await, 0, "closed 31 days ago");
}

#[laravel::test(app = test_instance)]
async fn deleting_an_account_takes_it_out_of_the_cases(app: Application) {
    let seeded = seed(&app).await;
    let (_admin, _lea, tom) = one_case(&app, &seeded).await;
    let tom_id = id(&tom);
    accounts::delete(tom.id).await.expect("the deletion");
    assert_eq!(
        open_cases().await,
        Vec::<serde_json::Value>::new(),
        "fewer than two living accounts close the case"
    );
    assert_eq!(count("account_cases", Some(tom_id)).await, 0);
    let closed = db::query!("SELECT count(*) AS n FROM account_cases WHERE closed_ms IS NOT NULL")
        .select_one()
        .await
        .expect("the store")
        .expect("a count")
        .try_get::<i64>("n")
        .expect("n");
    assert_eq!(closed, 1, "the case closed itself");
    assert_eq!(count("account_marks", Some(tom_id)).await, 0);
    assert_eq!(count("account_contacts", Some(tom_id)).await, 0);
}
