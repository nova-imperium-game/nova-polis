//! Login with email and password, the invitation mail, self sign-up, the
//! password reset and the second factor over HTTP (issue #169,
//! okf/architecture/accounts.md).
#![allow(clippy::expect_used, reason = "a test helper fails loudly")]

use app::auth::totp;
use app::mail::{FactorMail, InviteMail, KnownAddressMail, ResetMail, VerifyMail};
use app::models::User;
use laravel::mail;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

/// A password made at run time (no secret in the source): `length` characters.
fn secret(length: usize) -> String {
    app::auth::fresh_token().chars().take(length).collect()
}

static PASSWORD: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| secret(22));

fn test_instance() -> Application {
    app::testing::configure()
        .with_envs([("POLIS_INSTANCE", "test"), ("POLIS_TEST_SEED", "true")])
        .create()
}

async fn seed(app: &Application, situation: &str) -> serde_json::Value {
    let response = app.post("/api/test/seed").json(json!({ "situation": situation })).await;
    response.assert_ok();
    response.json()
}

async fn account(seeded: &serde_json::Value, seat: &str) -> User {
    let link = seeded["logins"][seat].as_str().expect("a login link");
    let token = link.trim_start_matches("/anmelden/").to_owned();
    User::query()
        .filter(User::login_token.eq(token))
        .first()
        .await
        .expect("the store")
        .expect("the account")
}

async fn by_email(email: &str) -> Option<User> {
    User::query()
        .filter(User::email.eq(email))
        .first()
        .await
        .expect("the store")
}

async fn audit_actions(round: i64) -> Vec<String> {
    laravel::db::query!("SELECT action FROM audit_entries WHERE round_id = {round} ORDER BY id")
        .select()
        .await
        .expect("the store")
        .into_iter()
        .map(|record| record.try_get::<String>("action").expect("action"))
        .collect()
}

/// The path of a link in a mail (the mails carry absolute links).
fn path_of(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    rest.find('/')
        .map_or_else(|| "/".to_owned(), |at| rest[at..].to_owned())
}

/// The admin invites `name` at `email` and returns the path of the link in the mail.
async fn invite(app: &Application, admin: &User, name: &str, email: &str) -> String {
    let outbox = mail::fake();
    app.post("/admin/einladungen")
        .acting_as(admin)
        .form([("name", name), ("email", email)])
        .await
        .assert_redirect_to("/admin/einladungen");
    let sent = outbox.sent::<InviteMail>();
    assert_eq!(sent.len(), 1, "one invitation mail");
    assert!(sent[0].has_to(&email.to_lowercase()));
    path_of(&sent[0].mailable().link)
}

/// Sets the password through a link and returns the response.
async fn set_password(app: &Application, link: &str, password: &str) -> TestResponse {
    app.post(link)
        .form([("password", password), ("password_confirmation", password)])
        .await
}

fn now_s() -> i64 {
    laravel::now().timestamp().as_second()
}

#[laravel::test(app = test_instance)]
async fn an_invitation_mails_a_link_that_sets_the_password_and_joins(app: Application) {
    let seeded = seed(&app, "laufende-runde").await;
    let admin = account(&seeded, "admin").await;
    let link = invite(&app, &admin, "Mara", "Mara@Example.org").await;
    app.get(&link)
        .await
        .assert_inertia()
        .component("Konto/Passwort")
        .equals("email", "mara@example.org");
    let done = set_password(&app, &link, PASSWORD.as_str()).await;
    let mara = by_email("mara@example.org").await.expect("the account");
    done.assert_redirect_to("/").assert_authenticated_as(&mara);
    assert!(mara.email_verified_at.is_some(), "the mail proved the address");
    assert!(mara.seat.is_some(), "the first login takes the seat");
    let round = admin.round_id.expect("round");
    let actions = audit_actions(round).await;
    assert!(actions.contains(&"account.invite".to_owned()));
    assert!(actions.contains(&"account.password".to_owned()));
}

#[laravel::test(app = test_instance)]
async fn an_invitation_link_works_once_and_expires(app: Application) {
    let seeded = seed(&app, "laufende-runde").await;
    let admin = account(&seeded, "admin").await;
    let link = invite(&app, &admin, "Mara", "mara@example.org").await;
    set_password(&app, &link, PASSWORD.as_str())
        .await
        .assert_redirect_to("/");
    app.get(&link).await.assert_inertia().component("Konto/LinkUngueltig");
    let later = invite(&app, &admin, "Tom", "tom@example.org").await;
    app.travel(73.hours());
    app.get(&later).await.assert_inertia().component("Konto/LinkUngueltig");
    set_password(&app, &later, PASSWORD.as_str()).await.assert_guest();
}

#[laravel::test(app = test_instance)]
async fn an_address_in_use_is_refused_for_a_new_account(app: Application) {
    let seeded = seed(&app, "laufende-runde").await;
    let admin = account(&seeded, "admin").await;
    invite(&app, &admin, "Mara", "mara@example.org").await;
    let outbox = mail::fake();
    app.post("/admin/einladungen")
        .acting_as(&admin)
        .form([("name", "Mara2"), ("email", "MARA@example.org")])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("refused", "Diese E-Mail-Adresse nutzt schon ein Konto");
    outbox.assert_nothing_sent();
}

#[laravel::test(app = test_instance)]
async fn a_weak_or_too_long_password_is_refused(app: Application) {
    let seeded = seed(&app, "laufende-runde").await;
    let admin = account(&seeded, "admin").await;
    let link = invite(&app, &admin, "Mara", "mara@example.org").await;
    set_password(&app, &link, &secret(4))
        .await
        .assert_guest()
        .assert_invalid(&["password"]);
    set_password(&app, &link, &"ä".repeat(40))
        .await
        .assert_guest()
        .assert_invalid(&["password"]);
    app.post(&link)
        .form([
            ("password", PASSWORD.as_str()),
            ("password_confirmation", secret(21).as_str()),
        ])
        .await
        .assert_guest()
        .assert_invalid(&["password"]);
    set_password(&app, &link, PASSWORD.as_str())
        .await
        .assert_redirect_to("/");
}

#[laravel::test(app = test_instance)]
async fn a_player_logs_in_with_email_and_password(app: Application) {
    let seeded = seed(&app, "laufende-runde").await;
    let admin = account(&seeded, "admin").await;
    let link = invite(&app, &admin, "Mara", "mara@example.org").await;
    set_password(&app, &link, PASSWORD.as_str()).await;
    let mara = by_email("mara@example.org").await.expect("the account");
    app.get("/anmelden").await.assert_inertia().component("Konto/Anmelden");
    app.post("/anmelden")
        .form([("email", "mara@example.org"), ("password", secret(20).as_str())])
        .await
        .assert_guest()
        .assert_invalid(&["email"]);
    app.post("/anmelden")
        .form([("email", "Mara@Example.org"), ("password", PASSWORD.as_str())])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&mara);
    let actions = audit_actions(admin.round_id.expect("round")).await;
    assert!(actions.contains(&"login.failed".to_owned()));
    assert!(actions.contains(&"login".to_owned()));
    let logged_in = app
        .post("/anmelden")
        .form([("email", "mara@example.org"), ("password", PASSWORD.as_str())])
        .await;
    app.post("/abmelden")
        .with_cookies_from(&logged_in)
        .await
        .assert_redirect_to("/anmelden")
        .assert_guest();
}

#[laravel::test(app = test_instance)]
async fn failed_logins_are_throttled(app: Application) {
    let seeded = seed(&app, "laufende-runde").await;
    let admin = account(&seeded, "admin").await;
    let link = invite(&app, &admin, "Mara", "mara@example.org").await;
    set_password(&app, &link, PASSWORD.as_str()).await;
    for _ in 0..5 {
        app.post("/anmelden")
            .form([("email", "mara@example.org"), ("password", secret(20).as_str())])
            .await
            .assert_invalid(&["email"]);
    }
    app.post("/anmelden")
        .form([("email", "mara@example.org"), ("password", PASSWORD.as_str())])
        .await
        .assert_status(StatusCode::TOO_MANY_REQUESTS)
        .assert_guest();
    app.travel(61.seconds());
    app.post("/anmelden")
        .form([("email", "mara@example.org"), ("password", PASSWORD.as_str())])
        .await
        .assert_redirect_to("/");
}

#[laravel::test(app = test_instance)]
async fn sign_up_is_closed_until_the_admin_opens_it(app: Application) {
    let seeded = seed(&app, "laufende-runde").await;
    let admin = account(&seeded, "admin").await;
    app.get("/registrieren").await.assert_not_found();
    app.post("/admin/einladungen/registrierung")
        .acting_as(&admin)
        .form([("open", "1")])
        .await
        .assert_redirect_to("/admin/einladungen");
    app.get("/admin/einladungen")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("signup_open", true);
    let outbox = mail::fake();
    app.post("/registrieren")
        .form([
            ("name", "Nia"),
            ("email", "nia@example.org"),
            ("password", PASSWORD.as_str()),
            ("password_confirmation", PASSWORD.as_str()),
        ])
        .await
        .assert_redirect_to("/anmelden")
        .assert_guest();
    let sent = outbox.sent::<VerifyMail>();
    assert_eq!(sent.len(), 1);
    app.post("/anmelden")
        .form([("email", "nia@example.org"), ("password", PASSWORD.as_str())])
        .await
        .assert_guest()
        .assert_invalid(&["email"]);
    app.get(path_of(&sent[0].mailable().link))
        .await
        .assert_redirect_to("/anmelden");
    let nia = by_email("nia@example.org").await.expect("the account");
    assert!(nia.email_verified_at.is_some());
    app.post("/anmelden")
        .form([("email", "nia@example.org"), ("password", PASSWORD.as_str())])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&nia);
    let nia = by_email("nia@example.org").await.expect("the account");
    assert!(nia.seat.is_some(), "she joins under her name");
    app.post("/admin/einladungen/registrierung")
        .acting_as(&admin)
        .form([("open", "0")])
        .await;
    app.get("/registrieren").await.assert_not_found();
    let actions = audit_actions(admin.round_id.expect("round")).await;
    assert!(actions.contains(&"settings.change".to_owned()));
    assert!(actions.contains(&"account.signup".to_owned()));
}

#[laravel::test(app = test_instance)]
async fn a_sign_up_with_a_known_address_tells_nothing_but_mails_the_owner(app: Application) {
    let seeded = seed(&app, "laufende-runde").await;
    let admin = account(&seeded, "admin").await;
    invite(&app, &admin, "Mara", "mara@example.org").await;
    app.post("/admin/einladungen/registrierung")
        .acting_as(&admin)
        .form([("open", "1")])
        .await;
    let outbox = mail::fake();
    app.post("/registrieren")
        .form([
            ("name", "Fremd"),
            ("email", "mara@example.org"),
            ("password", PASSWORD.as_str()),
            ("password_confirmation", PASSWORD.as_str()),
        ])
        .await
        .assert_redirect_to("/anmelden");
    outbox.assert_not_sent::<VerifyMail>();
    outbox.assert_sent_times::<KnownAddressMail>(1);
    assert!(
        User::query()
            .filter(User::name.eq("Fremd"))
            .first()
            .await
            .expect("the store")
            .is_none()
    );
}

#[laravel::test(app = test_instance)]
async fn a_forgotten_password_is_reset_by_mail(app: Application) {
    let seeded = seed(&app, "laufende-runde").await;
    let admin = account(&seeded, "admin").await;
    let link = invite(&app, &admin, "Mara", "mara@example.org").await;
    set_password(&app, &link, PASSWORD.as_str()).await;
    let outbox = mail::fake();
    let unknown = app
        .post("/passwort-vergessen")
        .form([("email", "niemand@example.org")])
        .await;
    unknown.assert_redirect_to("/anmelden");
    outbox.assert_nothing_sent();
    app.post("/passwort-vergessen")
        .form([("email", "mara@example.org")])
        .await
        .assert_redirect_to("/anmelden");
    let sent = outbox.sent::<ResetMail>();
    assert_eq!(sent.len(), 1);
    let reset = path_of(&sent[0].mailable().link);
    set_password(&app, &reset, &secret(23)).await.assert_redirect_to("/");
    app.post("/anmelden")
        .form([("email", "mara@example.org"), ("password", PASSWORD.as_str())])
        .await
        .assert_guest();
    app.post("/anmelden")
        .form([("email", "mara@example.org"), ("password", "ein-ganz-neues-passwort")])
        .await
        .assert_redirect_to("/");
    let actions = audit_actions(admin.round_id.expect("round")).await;
    assert!(actions.contains(&"account.reset".to_owned()));
}

#[laravel::test(app = test_instance)]
async fn a_reset_link_expires(app: Application) {
    let seeded = seed(&app, "laufende-runde").await;
    let admin = account(&seeded, "admin").await;
    let link = invite(&app, &admin, "Mara", "mara@example.org").await;
    set_password(&app, &link, PASSWORD.as_str()).await;
    let outbox = mail::fake();
    app.post("/passwort-vergessen")
        .form([("email", "mara@example.org")])
        .await;
    let reset = path_of(&outbox.sent::<ResetMail>()[0].mailable().link);
    app.travel(61.minutes());
    set_password(&app, &reset, &secret(23)).await.assert_guest();
}

#[laravel::test]
async fn the_first_admin_sets_a_password_and_must_set_up_a_second_factor(app: Application) {
    let outbox = mail::fake();
    app.command("polis:start Ada ada@example.org")
        .await
        .assert_successful()
        .assert_output_contains("Passwort setzen für Ada:");
    outbox.assert_sent_times::<InviteMail>(1);
    let link = path_of(&outbox.sent::<InviteMail>()[0].mailable().link);
    let ada = by_email("ada@example.org").await.expect("the admin");
    let set = set_password(&app, &link, PASSWORD.as_str()).await;
    set.assert_redirect_to("/konto/zweiter-faktor").assert_guest();
    let page = app.get("/konto/zweiter-faktor").with_cookies_from(&set).await;
    let setup = page.assert_inertia();
    setup.component("Konto/ZweiterFaktor").has("uri").has("qr");
    let secret = setup
        .prop("secret")
        .and_then(serde_json::Value::as_str)
        .expect("the secret")
        .to_owned();
    app.post("/konto/zweiter-faktor")
        .with_cookies_from(&set)
        .form([("code", "000000")])
        .await
        .assert_guest()
        .assert_invalid(&["code"]);
    app.freeze_second();
    let code = totp::code(&secret, now_s()).expect("a code");
    let confirmed = app
        .post("/konto/zweiter-faktor")
        .with_cookies_from(&set)
        .form([("code", code.as_str())])
        .await;
    confirmed
        .assert_redirect_to("/konto/codes")
        .assert_authenticated_as(&ada);
    let codes_page = app.get("/konto/codes").with_cookies_from(&confirmed).await;
    let codes: Vec<String> = serde_json::from_value(
        codes_page
            .assert_inertia()
            .component("Konto/Codes")
            .prop("codes")
            .cloned()
            .expect("the codes"),
    )
    .expect("a list");
    assert_eq!(codes.len(), 10);
    app.get("/konto/codes")
        .with_cookies_from(&codes_page)
        .await
        .assert_inertia()
        .equals("codes", json!([]));

    // A later login asks for the code, refuses it twice in one step, takes a recovery code once.
    let password_ok = app
        .post("/anmelden")
        .form([("email", "ada@example.org"), ("password", PASSWORD.as_str())])
        .await;
    password_ok.assert_redirect_to("/anmelden/code").assert_guest();
    app.post("/anmelden/code")
        .with_cookies_from(&password_ok)
        .form([("code", code.as_str())])
        .await
        .assert_guest()
        .assert_invalid(&["code"]);
    app.travel(30.seconds());
    let fresh = totp::code(&secret, now_s()).expect("a code");
    app.post("/anmelden/code")
        .with_cookies_from(&password_ok)
        .form([("code", fresh.as_str())])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&ada);
    let again = app
        .post("/anmelden")
        .form([("email", "ada@example.org"), ("password", PASSWORD.as_str())])
        .await;
    app.post("/anmelden/code")
        .with_cookies_from(&again)
        .form([("code", codes[0].as_str())])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&ada);
    let once_more = app
        .post("/anmelden")
        .form([("email", "ada@example.org"), ("password", PASSWORD.as_str())])
        .await;
    app.post("/anmelden/code")
        .with_cookies_from(&once_more)
        .form([("code", codes[0].as_str())])
        .await
        .assert_guest();
    let actions = audit_actions(ada.round_id.expect("round")).await;
    for action in ["factor.setup", "login.code", "login.recovery", "login.code_failed"] {
        assert!(actions.contains(&action.to_owned()), "{action} is logged");
    }
}

#[laravel::test(app = test_instance)]
async fn an_admin_without_a_second_factor_stays_out_of_the_panel(app: Application) {
    let seeded = seed(&app, "laufende-runde").await;
    let admin = account(&seeded, "admin").await;
    app.get("/admin/zahlen").acting_as(&admin).await.assert_ok();
    let id = admin.id;
    laravel::db::query!("UPDATE users SET second_factor_at = NULL WHERE id = {id}")
        .update()
        .await
        .expect("the store");
    let without = by_email(&admin.email).await.expect("the admin");
    app.get("/admin/zahlen")
        .acting_as(&without)
        .await
        .assert_redirect_to("/konto/zweiter-faktor");
}

#[laravel::test(app = test_instance)]
async fn the_code_is_throttled(app: Application) {
    let outbox = mail::fake();
    app.command("polis:start Ada ada@example.org").await;
    let link = path_of(&outbox.sent::<InviteMail>()[0].mailable().link);
    let set = set_password(&app, &link, PASSWORD.as_str()).await;
    let setup = app.get("/konto/zweiter-faktor").with_cookies_from(&set).await;
    let secret = setup
        .assert_inertia()
        .prop("secret")
        .and_then(serde_json::Value::as_str)
        .expect("the secret")
        .to_owned();
    app.freeze_second();
    let code = totp::code(&secret, now_s()).expect("a code");
    app.post("/konto/zweiter-faktor")
        .with_cookies_from(&set)
        .form([("code", code.as_str())])
        .await;
    app.travel(30.seconds());
    let pending = app
        .post("/anmelden")
        .form([("email", "ada@example.org"), ("password", PASSWORD.as_str())])
        .await;
    for _ in 0..5 {
        app.post("/anmelden/code")
            .with_cookies_from(&pending)
            .form([("code", "000000")])
            .await
            .assert_guest();
    }
    let right = totp::code(&secret, now_s()).expect("a code");
    app.post("/anmelden/code")
        .with_cookies_from(&pending)
        .form([("code", right.as_str())])
        .await
        .assert_status(StatusCode::TOO_MANY_REQUESTS)
        .assert_guest();
}

/// A leaked password must not let anyone try codes for days: past the
/// hourly cap even the right code is refused until the hour is over
/// (nacht-review 2026-12-18).
#[laravel::test(app = test_instance)]
async fn wrong_codes_are_capped_per_hour(app: Application) {
    let outbox = mail::fake();
    app.command("polis:start Ada ada@example.org").await;
    let link = path_of(&outbox.sent::<InviteMail>()[0].mailable().link);
    let set = set_password(&app, &link, PASSWORD.as_str()).await;
    let setup = app.get("/konto/zweiter-faktor").with_cookies_from(&set).await;
    let secret = setup
        .assert_inertia()
        .prop("secret")
        .and_then(serde_json::Value::as_str)
        .expect("the secret")
        .to_owned();
    app.freeze_second();
    let code = totp::code(&secret, now_s()).expect("a code");
    app.post("/konto/zweiter-faktor")
        .with_cookies_from(&set)
        .form([("code", code.as_str())])
        .await;
    app.travel(30.seconds());
    let login = || {
        app.post("/anmelden")
            .form([("email", "ada@example.org"), ("password", PASSWORD.as_str())])
    };
    let pending = login().await;
    // a wrong code every 13 s stays under the minute's limit; the hour's
    // (20, one back every 3 minutes) is used up after 22
    for _ in 0..22 {
        app.travel(13.seconds());
        app.post("/anmelden/code")
            .with_cookies_from(&pending)
            .form([("code", "000000")])
            .await
            .assert_guest();
    }
    let right = totp::code(&secret, now_s()).expect("a code");
    app.post("/anmelden/code")
        .with_cookies_from(&pending)
        .form([("code", right.as_str())])
        .await
        .assert_status(StatusCode::TOO_MANY_REQUESTS)
        .assert_guest();
    app.travel(61.minutes());
    let again = login().await;
    let right = totp::code(&secret, now_s()).expect("a code");
    app.post("/anmelden/code")
        .with_cookies_from(&again)
        .form([("code", right.as_str())])
        .await
        .assert_authenticated();
}

/// Sets up the authenticator app on the pending session of `pending` and returns its secret.
async fn set_up_factor(app: &Application, pending: &TestResponse) -> (String, TestResponse) {
    let setup = app.get("/konto/zweiter-faktor").with_cookies_from(pending).await;
    let secret = setup
        .assert_inertia()
        .prop("secret")
        .and_then(serde_json::Value::as_str)
        .expect("the secret")
        .to_owned();
    let code = totp::code(&secret, now_s()).expect("a code");
    let confirmed = app
        .post("/konto/zweiter-faktor")
        .with_cookies_from(pending)
        .form([("code", code.as_str())])
        .await;
    confirmed.assert_redirect_to("/konto/codes");
    (secret, confirmed)
}

#[laravel::test(app = test_instance)]
async fn the_admin_resets_a_lost_second_factor_by_a_mail_link(app: Application) {
    let seeded = seed(&app, "laufende-runde").await;
    let admin = account(&seeded, "admin").await;
    let invited = invite(&app, &admin, "Mara", "mara@example.org").await;
    laravel::db::query!("UPDATE users SET role = 'gm' WHERE email = 'mara@example.org'")
        .update()
        .await
        .expect("the store");
    app.freeze_second();
    let set = set_password(&app, &invited, PASSWORD.as_str()).await;
    set.assert_redirect_to("/konto/zweiter-faktor");
    let (_, confirmed) = set_up_factor(&app, &set).await;
    let mara = by_email("mara@example.org").await.expect("the account");

    let outbox = mail::fake();
    app.post(format!("/admin/einladungen/{}/zweiter-faktor-zuruecksetzen", mara.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/einladungen");
    let mails = outbox.sent::<FactorMail>();
    assert_eq!(mails.len(), 1, "the reset is a mail with a link");
    assert!(mails[0].has_to("mara@example.org"));
    let link = path_of(&mails[0].mailable().link);
    assert!(
        by_email("mara@example.org")
            .await
            .expect("the account")
            .second_factor_at
            .is_none()
    );

    // The password alone sets up no new factor, neither does the old session.
    app.post("/anmelden")
        .form([("email", "mara@example.org"), ("password", PASSWORD.as_str())])
        .await
        .assert_redirect_to("/anmelden")
        .assert_guest();
    app.get("/konto/zweiter-faktor")
        .with_cookies_from(&confirmed)
        .await
        .assert_redirect_to("/anmelden");
    let forgot = mail::fake();
    app.post("/passwort-vergessen")
        .form([("email", "mara@example.org")])
        .await;
    let reset = path_of(&forgot.sent::<ResetMail>()[0].mailable().link);
    set_password(&app, &reset, PASSWORD.as_str())
        .await
        .assert_redirect_to("/anmelden")
        .assert_guest();

    // The link and the password together lead to the setup.
    app.get(&link).await.assert_inertia().component("Konto/FaktorNeu");
    app.post(&link)
        .form([("password", secret(20).as_str())])
        .await
        .assert_guest()
        .assert_invalid(&["password"]);
    let opened = app.post(&link).form([("password", PASSWORD.as_str())]).await;
    opened.assert_redirect_to("/konto/zweiter-faktor").assert_guest();
    app.travel(30.seconds());
    let (_, again) = set_up_factor(&app, &opened).await;
    again.assert_authenticated_as(&mara);
    app.get(&link).await.assert_inertia().component("Konto/LinkUngueltig");

    let actions = audit_actions(admin.round_id.expect("round")).await;
    for action in ["factor.reset", "login.no_factor", "factor.link"] {
        assert!(actions.contains(&action.to_owned()), "{action} is logged");
    }
    let player = account(&seeded, "spieler").await;
    app.post(format!("/admin/einladungen/{}/zweiter-faktor-zuruecksetzen", mara.id))
        .acting_as(&player)
        .await
        .assert_forbidden();
}

#[laravel::test(app = test_instance)]
async fn a_player_whose_factor_was_reset_logs_in_with_the_password(app: Application) {
    let seeded = seed(&app, "laufende-runde").await;
    let admin = account(&seeded, "admin").await;
    let link = invite(&app, &admin, "Mara", "mara@example.org").await;
    let set = set_password(&app, &link, PASSWORD.as_str()).await;
    app.freeze_second();
    set_up_factor(&app, &set).await;
    let mara = by_email("mara@example.org").await.expect("the account");
    assert!(mara.second_factor_at.is_some(), "a player may set one up");
    let outbox = mail::fake();
    app.post(format!("/admin/einladungen/{}/zweiter-faktor-zuruecksetzen", mara.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/einladungen");
    outbox.assert_sent_times::<FactorMail>(1);
    let mara = by_email("mara@example.org").await.expect("the account");
    assert!(mara.second_factor_at.is_none());
    app.post("/anmelden")
        .form([("email", "mara@example.org"), ("password", PASSWORD.as_str())])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&mara);
}

#[laravel::test(app = test_instance)]
async fn the_link_login_of_the_seeds_is_gone_on_production(app: Application) {
    let seeded = seed(&app, "laufende-runde").await;
    let link = seeded["logins"]["spieler"].as_str().expect("link").to_owned();
    let production = app::testing::create();
    production.get(&link).await.assert_not_found();
}

#[laravel::test(app = test_instance)]
async fn the_admin_sends_an_invitation_again_with_a_new_link(app: Application) {
    let seeded = seed(&app, "laufende-runde").await;
    let admin = account(&seeded, "admin").await;
    let first = invite(&app, &admin, "Mara", "mara@example.org").await;
    let mara = by_email("mara@example.org").await.expect("the account");
    app.get("/admin/einladungen")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("invitations.0.state", "offen")
        .equals("invitations.0.email", "mara@example.org");
    app.travel(73.hours());
    app.get("/admin/einladungen")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("invitations.0.state", "abgelaufen");
    let outbox = mail::fake();
    app.post(format!("/admin/einladungen/{}/neu-senden", mara.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/einladungen");
    let again = path_of(&outbox.sent::<InviteMail>()[0].mailable().link);
    assert_ne!(again, first);
    set_password(&app, &again, PASSWORD.as_str())
        .await
        .assert_redirect_to("/");
    app.get("/admin/einladungen")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("invitations.0.state", "aktiv")
        .equals("invitations.0.second_factor", false);
    let later = mail::fake();
    app.post(format!("/admin/einladungen/{}/neu-senden", mara.id))
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("refused", "Das Konto hat sein Passwort schon gesetzt");
    later.assert_nothing_sent();
    let actions = audit_actions(admin.round_id.expect("round")).await;
    assert!(actions.contains(&"account.invite_again".to_owned()));
}

#[laravel::test(app = test_instance)]
async fn a_player_removes_the_optional_second_factor_an_admin_cannot(app: Application) {
    let seeded = seed(&app, "laufende-runde").await;
    let admin = account(&seeded, "admin").await;
    let link = invite(&app, &admin, "Mara", "mara@example.org").await;
    let set = set_password(&app, &link, PASSWORD.as_str()).await;
    let secret = app
        .get("/konto/zweiter-faktor")
        .with_cookies_from(&set)
        .await
        .assert_inertia()
        .equals("required", false)
        .prop("secret")
        .and_then(serde_json::Value::as_str)
        .expect("the secret")
        .to_owned();
    app.freeze_second();
    let code = totp::code(&secret, now_s()).expect("a code");
    app.post("/konto/zweiter-faktor")
        .with_cookies_from(&set)
        .form([("code", code.as_str())])
        .await;
    let mara = by_email("mara@example.org").await.expect("the account");
    app.get("/konto/zweiter-faktor")
        .acting_as(&mara)
        .await
        .assert_inertia()
        .equals("configured", true)
        .equals("removable", true);
    app.post("/konto/zweiter-faktor/entfernen")
        .acting_as(&mara)
        .await
        .assert_redirect_to("/konto/zweiter-faktor");
    assert!(
        by_email("mara@example.org")
            .await
            .expect("the account")
            .second_factor_at
            .is_none()
    );
    app.post("/konto/zweiter-faktor/entfernen")
        .acting_as(&admin)
        .await
        .assert_forbidden();
    app.get("/konto/zweiter-faktor")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("removable", false);
    app.get("/konto/zweiter-faktor").await.assert_redirect_to("/anmelden");
    app.get("/anmelden/code").await.assert_redirect_to("/anmelden");
}

#[laravel::test(app = test_instance)]
async fn a_pending_second_step_runs_out(app: Application) {
    let outbox = mail::fake();
    app.command("polis:start Ada ada@example.org").await;
    let link = path_of(&outbox.sent::<InviteMail>()[0].mailable().link);
    let set = set_password(&app, &link, PASSWORD.as_str()).await;
    app.travel(6.minutes());
    app.get("/konto/zweiter-faktor")
        .with_cookies_from(&set)
        .await
        .assert_redirect_to("/anmelden");
}

#[laravel::test]
async fn the_console_refuses_an_address_in_use(app: Application) {
    let _outbox = mail::fake();
    app.command("polis:start Ada ada@example.org").await.assert_successful();
    app.command("polis:start Bea ADA@example.org").await.assert_failed();
}

#[laravel::test(app = test_instance)]
async fn the_invitation_goes_out_over_smtp_as_text_and_html(app: Application) {
    let seeded = seed(&app, "laufende-runde").await;
    let admin = account(&seeded, "admin").await;
    let outbox = mail::fake();
    app.post("/admin/einladungen")
        .acting_as(&admin)
        .form([("name", "Mara"), ("email", "mara@example.org")])
        .await;
    let sent = outbox.sent::<InviteMail>();
    let email: &laravel::mail::Email = &sent[0];
    assert!(email.text().is_some_and(|text| text.contains("72 Stunden")));
    let message = app::mail::smtp::message(email).expect("an SMTP message");
    let raw = String::from_utf8(message.formatted()).expect("text");
    assert!(raw.contains("To: \"Mara\" <mara@example.org>") || raw.contains("To: Mara <mara@example.org>"));
    assert!(raw.contains("multipart/alternative"));
    assert!(raw.contains("Subject: Einladung zu Nova Polis"));
}
