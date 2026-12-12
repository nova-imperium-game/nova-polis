//! The routes of the server answer.

use laravel::testing::prelude::*;

#[laravel::test]
async fn the_game_page_renders(app: Application) {
    app.get("/").await.assert_ok();
}

#[laravel::test]
async fn the_admin_panel_is_closed_to_guests(app: Application) {
    app.get("/admin/zahlen").await.assert_forbidden();
    app.get("/admin").await.assert_redirect_to("/admin/zahlen");
}

#[laravel::test]
async fn unknown_pages_are_not_found(app: Application) {
    app.get("/nirgends").await.assert_not_found();
}

#[laravel::test]
async fn the_api_reports_the_versions(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION, "game": env!("CARGO_PKG_VERSION") }));
}
