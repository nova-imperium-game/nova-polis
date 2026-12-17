//! `polis:serve`: one process, two ports (#170, owner 2026-12-16). The
//! players' port is the framework's server on `SERVER_PORT`; the port of the
//! administration (admin and game master) is `POLIS_ADMIN_PORT`, where every
//! request carries [`Surface::Admin`]. The reverse proxy points each
//! subdomain at its port (okf/architecture/surfaces.md).

use std::net::SocketAddr;

use laravel::Application;
use laravel::console::{Console, command};

use crate::config::polis::polis;
use crate::http::surface::{self, Surface};

/// Where the administration's port listens without `POLIS_ADMIN_HOST`.
const ADMIN_HOST: &str = "127.0.0.1";

/// Serve the players' port and the administration's port.
#[command("polis:serve", long_running)]
pub async fn serve(application: &Application, console: &mut Console) -> laravel::Result<()> {
    let Some(admin_port) = polis().admin_port else {
        console.error("POLIS_ADMIN_PORT fehlt: der Port der Verwaltung (Admin und Spielleitung).");
        return Err(laravel::abort(laravel::http::StatusCode::INTERNAL_SERVER_ERROR));
    };
    let host = application.config().server.host.clone();
    let admin_host = polis().admin_host.clone().unwrap_or_else(|| ADMIN_HOST.to_owned());
    let port = application.config().server.port;
    surface::split();
    application.boot().await?;
    let router = application
        .clone()
        .into_router()
        .layer(axum::Extension(Surface::Admin))
        .into_make_service_with_connect_info::<SocketAddr>();
    let listener = tokio::net::TcpListener::bind((admin_host.as_str(), admin_port)).await?;
    console.info(format!("Verwaltung auf `http://{}`.", listener.local_addr()?));
    let administration =
        tokio::spawn(async move { axum::serve(listener, router).with_graceful_shutdown(stopped()).await });
    application.clone().serve((host.as_str(), port)).await?;
    administration.abort();
    Ok(())
}

/// Ctrl+C or `SIGTERM`, as for the players' port.
async fn stopped() {
    let interrupt = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut signal) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            signal.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = interrupt => {},
        () = terminate => {},
    }
}
