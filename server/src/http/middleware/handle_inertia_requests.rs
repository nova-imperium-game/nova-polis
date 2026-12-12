//! The props every Inertia page shares.

use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

/// Shares the app name and the flash status with every page.
pub struct HandleInertiaRequests;

#[allow(clippy::unused_async_trait_impl, reason = "the trait of Laravel for Rust is async")]
impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
