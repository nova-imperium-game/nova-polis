//! `polis:start`: starts a round and makes its first admin, who then invites
//! the players in the admin panel.

use laravel::console::{Console, command};

use crate::game::{self, accounts};
use crate::models::ROLE_ADMIN;

/// Start a new round and print the login link of its first admin.
#[command("polis:start")]
pub async fn start(
    /// The name of the admin.
    name: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let round = game::start_round().await?;
    let admin = accounts::open(round, &name, ROLE_ADMIN, None).await?;
    let base = laravel::config().app.url.clone();
    console.success(format!("Runde {round} läuft."));
    console.line(format!(
        "Anmeldung für {name}: {}{}",
        base.trim_end_matches('/'),
        accounts::link(&admin)
    ));
    Ok(())
}
