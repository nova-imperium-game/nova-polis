//! The marks of the detection of multiple accounts: every action a seated
//! player sends (`POST /handeln`), refused or not, notes the address it came
//! from while the detection is on (okf/features/account-watch.md of
//! nova-imperium). Only the peer counts, unless `POLIS_TRUST_PROXY` says a
//! reverse proxy names the client.

use std::net::IpAddr;

use laravel::http::{Method, Next, Request, Response, middleware};

use crate::config::polis::polis;
use crate::game::account_watch;
use crate::models::User;

/// The path of the actions of the players.
const ACTIONS: &str = "/handeln";

/// The address a request came from: the peer, or behind a trusted proxy the
/// client it names (`X-Forwarded-For`, which the framework resolves to its
/// last entry that is not the proxy, or `X-Real-IP` only when no
/// `X-Forwarded-For` arrived).
///
/// With `POLIS_TRUST_PROXY` the operator's proxy must set `X-Forwarded-For`
/// itself (append the peer, as nginx's `$proxy_add_x_forwarded_for` and Caddy
/// do); a proxy that sets only `X-Real-IP` and passes a client's own
/// `X-Forwarded-For` through lets a player choose the address that counts.
/// The players' port must be reachable through the proxy only.
#[must_use]
pub fn client(request: &Request, trust_proxy: bool) -> IpAddr {
    if trust_proxy && request.header("x-forwarded-for").is_none() {
        let real = request
            .header("x-real-ip")
            .and_then(|value| value.trim().parse::<IpAddr>().ok());
        if let Some(address) = real {
            return address;
        }
    }
    request.ip()
}

/// Notes the address of an action of a seated player.
///
/// # Errors
///
/// Fails when the store does.
#[middleware]
pub async fn watch(request: Request, next: Next) -> laravel::Result<Response> {
    if request.method() == Method::POST && request.path() == ACTIONS {
        let user: Option<User> = request.user().await?;
        if let Some(user) = user.filter(|user| user.seat.is_some()) {
            let address = client(&request, polis().trust_proxy);
            account_watch::mark(i64::try_from(user.id).unwrap_or(i64::MAX), &address.to_string()).await?;
        }
    }
    Ok(next.run(request).await)
}
