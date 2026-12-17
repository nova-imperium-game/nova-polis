//! The props every Inertia page shares.

use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::config::polis::polis;
use crate::game::tickets;
use crate::models::User;

/// The broadcast connection that reaches browsers.
const SOCKET_CONNECTION: &str = "reverb";

/// Shares the app name, the account and where the websocket server is.
pub struct HandleInertiaRequests;

#[allow(clippy::unused_async_trait_impl, reason = "the trait of Laravel for Rust is async")]
impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let account = user
            .as_ref()
            .map(|user| json!({ "name": user.name, "role": user.role, "round": user.round_id }));
        let tickets = waiting(request, user.as_ref()).await?;
        Ok(props! {
            waiting_tickets => tickets,
            name => laravel::config().app.name.clone(),
            account => account,
            realtime => realtime(),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

/// The open tickets of the round on the pages of the game master (`/gm`), for
/// the count in their navigation; nothing elsewhere.
async fn waiting(request: &Request, user: Option<&User>) -> laravel::Result<Option<i64>> {
    let Some(round) = user.filter(|user| user.is_master()).and_then(|user| user.round_id) else {
        return Ok(None);
    };
    if !request.path().starts_with("/gm") {
        return Ok(None);
    }
    Ok(Some(tickets::waiting(round).await?))
}

fn realtime() -> Option<serde_json::Value> {
    if laravel::config().broadcasting.default != SOCKET_CONNECTION {
        return None;
    }
    let settings = polis();
    Some(json!({
        "key": settings.socket_key?,
        "host": settings.socket_host?,
        "port": settings.socket_port?,
        "scheme": settings.socket_scheme?,
    }))
}
