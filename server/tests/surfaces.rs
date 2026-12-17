//! One process, two ports (#170): the players' port and the
//! administration's port, as `polis:serve` serves them. One test only, as
//! marking the process split holds for the whole test binary.
#![allow(clippy::expect_used, reason = "a test helper fails loudly")]

use app::http::surface::{self, Surface};
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use laravel::testing::prelude::*;
use tower::ServiceExt as _;

fn test_instance() -> Application {
    app::testing::configure()
        .with_envs([
            ("POLIS_INSTANCE", "test"),
            ("POLIS_TEST_SEED", "true"),
            ("POLIS_ADMIN_URL", "https://verwaltung.example"),
        ])
        .create()
}

/// A GET on `router` with the cookies of `cookies`; the answer and its new cookies.
async fn get(router: &axum::Router, path: &str, cookies: &str) -> (StatusCode, axum::http::HeaderMap, String) {
    let request = Request::get(path)
        .header(header::COOKIE, cookies)
        .body(Body::empty())
        .expect("a request");
    let response = router.clone().oneshot(request).await.expect("an answer");
    let jar = response
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .filter_map(|value| value.split(';').next())
        .collect::<Vec<_>>()
        .join("; ");
    (response.status(), response.headers().clone(), jar)
}

#[laravel::test(app = test_instance)]
async fn each_kind_of_account_stays_on_its_port(app: Application) {
    let seeded: serde_json::Value = app
        .post("/api/test/seed")
        .json(json!({ "situation": "laufende-runde" }))
        .await
        .json();
    let admin_link = seeded["logins"]["admin"].as_str().expect("link").to_owned();
    let player_link = seeded["logins"]["spieler"].as_str().expect("link").to_owned();
    surface::split();
    app.boot().await.expect("booted");
    let game = app.clone().into_router();
    let administration = game.clone().layer(axum::Extension(Surface::Admin));

    // The players' port knows no administration.
    let (status, _, _) = get(&game, "/admin/zahlen", "").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _, _) = get(&game, "/gm", "").await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // The admin logs in on the administration's port and works there, with
    // the strict headers.
    let (status, _, admin) = get(&administration, &admin_link, "").await;
    assert!(status.is_redirection(), "{status}");
    let (status, headers, _) = get(&administration, "/admin/zahlen", &admin).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers.get("cache-control").and_then(|value| value.to_str().ok()),
        Some("no-store")
    );
    assert_eq!(
        headers.get("x-frame-options").and_then(|value| value.to_str().ok()),
        Some("DENY")
    );
    assert_eq!(
        headers.get("x-robots-tag").and_then(|value| value.to_str().ok()),
        Some("noindex, nofollow")
    );

    // On the players' port the admin is sent to the administration's site.
    let (status, headers, _) = get(&game, "/", &admin).await;
    assert!(status.is_redirection(), "{status}");
    assert_eq!(
        headers.get(header::LOCATION).and_then(|value| value.to_str().ok()),
        Some("https://verwaltung.example")
    );

    // A player has no business on the administration's port, and the
    // players' port has none of its headers.
    let (status, _, player) = get(&game, &player_link, "").await;
    assert!(status.is_redirection(), "{status}");
    let (status, headers, _) = get(&game, "/", &player).await;
    assert_eq!(status, StatusCode::OK);
    assert!(headers.get("x-robots-tag").is_none());
    let (status, _, _) = get(&administration, "/", &player).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _, _) = get(&administration, "/admin/zahlen", &player).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}
