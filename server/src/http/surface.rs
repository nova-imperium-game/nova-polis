//! The two surfaces of one server process (#170, owner 2026-12-16): the
//! players' port and the port of the administration (admin and game master),
//! each behind its own subdomain of the reverse proxy. `polis:serve` opens
//! both; every request of the administration's port carries the extension
//! [`Surface::Admin`], which no client can set. The middleware [`surface`]
//! keeps each kind of account on its own port
//! (okf/architecture/surfaces.md).

use std::sync::atomic::{AtomicBool, Ordering};

use laravel::http::{Next, Request, Response, middleware};
use laravel::prelude::*;

use crate::config::polis::polis;
use crate::models::{ROLE_PLAYER, User};

/// The port a request came in on, as `polis:serve` tags it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    /// The port of the administration: admin and game master.
    Admin,
}

/// Whether this process serves the two ports apart (`polis:serve`); then an
/// untagged request came in on the players' port.
static SPLIT: AtomicBool = AtomicBool::new(false);

/// Marks this process as serving the two ports apart.
pub fn split() {
    SPLIT.store(true, Ordering::SeqCst);
}

/// What a request may reach.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    /// Everything on one port: plain `serve` (development, tests).
    All,
    /// The players' port.
    Game,
    /// The administration's port.
    Admin,
}

/// What a request may reach: tagged requests reach the administration;
/// untagged ones reach the game under `polis:serve` and everything under
/// plain `serve`, which serves one port only.
#[must_use]
pub fn access(marked: Option<Surface>, split: bool) -> Access {
    match marked {
        Some(Surface::Admin) => Access::Admin,
        None if split => Access::Game,
        None => Access::All,
    }
}

/// Whether `path` belongs to the administration (`/admin` or `/gm`).
#[must_use]
pub fn is_admin_path(path: &str) -> bool {
    ADMIN_PREFIXES.iter().any(|prefix| {
        path.strip_prefix(prefix)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    })
}

const ADMIN_PREFIXES: &[&str] = &["/admin", "/gm"];

/// What the middleware does with a request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Pass it on.
    Pass,
    /// 404: the page does not exist on this port.
    Missing,
    /// 403: this account has no business on this port.
    Refused,
    /// Off to the administration's site.
    Away(String),
}

/// The verdict for a request to `path` by an account of `role` (none for a guest).
#[must_use]
pub fn verdict(access: Access, path: &str, role: Option<&str>, admin_url: Option<&str>) -> Verdict {
    match access {
        Access::Game if is_admin_path(path) => Verdict::Missing,
        Access::Game => match (role, admin_url) {
            (Some(role), Some(url)) if role != ROLE_PLAYER => Verdict::Away(url.to_owned()),
            (Some(role), None) if role != ROLE_PLAYER => Verdict::Refused,
            _ => Verdict::Pass,
        },
        Access::Admin if role == Some(ROLE_PLAYER) => Verdict::Refused,
        Access::Admin | Access::All => Verdict::Pass,
    }
}

/// The headers of every answer of the administration's port: never cached,
/// never framed, never indexed, no referrer to other sites.
pub const ADMIN_HEADERS: &[(&str, &str)] = &[
    ("cache-control", "no-store"),
    ("x-frame-options", "DENY"),
    ("content-security-policy", "frame-ancestors 'none'"),
    ("referrer-policy", "no-referrer"),
    ("x-robots-tag", "noindex, nofollow"),
];

/// Keeps players on the players' port and admins and game masters on the
/// administration's.
///
/// # Errors
///
/// Fails when the store does.
#[middleware]
pub async fn surface(
    marked: Option<axum::Extension<Surface>>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let settings = polis();
    let access = access(
        marked.map(|axum::Extension(surface)| surface),
        SPLIT.load(Ordering::SeqCst),
    );
    let user: Option<User> = request.user().await?;
    let role = user.as_ref().map(|user| user.role.as_str());
    match verdict(access, request.path(), role, settings.admin_url.as_deref()) {
        Verdict::Pass => {}
        Verdict::Missing => return Err(laravel::abort(StatusCode::NOT_FOUND)),
        Verdict::Refused => return Err(laravel::abort(StatusCode::FORBIDDEN)),
        Verdict::Away(url) => return Ok(Redirect::to(url).into_response()),
    }
    let response = next.run(request).await;
    Ok(if access == Access::Admin {
        response.with_headers(ADMIN_HEADERS.iter().copied())
    } else {
        response
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tag_opens_the_administration_and_nothing_else_does() {
        assert_eq!(access(Some(Surface::Admin), true), Access::Admin);
        assert_eq!(access(Some(Surface::Admin), false), Access::Admin);
        assert_eq!(access(None, true), Access::Game);
        assert_eq!(access(None, false), Access::All);
    }

    #[test]
    fn the_administration_is_admin_and_gm() {
        for path in ["/admin", "/admin/", "/admin/zahlen", "/gm", "/gm/reiche/1"] {
            assert!(is_admin_path(path), "{path}");
        }
        for path in ["/", "/administration", "/gmx", "/fenster/admin", "/archiv"] {
            assert!(!is_admin_path(path), "{path}");
        }
    }

    #[test]
    fn the_players_port_hides_the_administration() {
        let url = Some("https://verwaltung.example");
        assert_eq!(verdict(Access::Game, "/admin", None, url), Verdict::Missing);
        assert_eq!(
            verdict(Access::Game, "/gm/reiche", Some("admin"), url),
            Verdict::Missing
        );
        assert_eq!(verdict(Access::Game, "/", None, url), Verdict::Pass);
        assert_eq!(verdict(Access::Game, "/", Some("spieler"), url), Verdict::Pass);
        assert_eq!(
            verdict(Access::Game, "/", Some("admin"), url),
            Verdict::Away("https://verwaltung.example".to_owned())
        );
        assert_eq!(
            verdict(Access::Game, "/fenster/welt", Some("gm"), url),
            Verdict::Away("https://verwaltung.example".to_owned())
        );
        assert_eq!(verdict(Access::Game, "/", Some("gm"), None), Verdict::Refused);
    }

    #[test]
    fn the_administrations_port_refuses_players() {
        assert_eq!(
            verdict(Access::Admin, "/admin", Some("spieler"), None),
            Verdict::Refused
        );
        assert_eq!(verdict(Access::Admin, "/", Some("spieler"), None), Verdict::Refused);
        assert_eq!(verdict(Access::Admin, "/admin", Some("admin"), None), Verdict::Pass);
        assert_eq!(verdict(Access::Admin, "/", Some("gm"), None), Verdict::Pass);
        assert_eq!(verdict(Access::Admin, "/anmelden", None, None), Verdict::Pass);
    }

    #[test]
    fn one_port_for_all_passes_everything() {
        assert_eq!(verdict(Access::All, "/admin", Some("spieler"), None), Verdict::Pass);
        assert_eq!(verdict(Access::All, "/", Some("admin"), None), Verdict::Pass);
    }
}
