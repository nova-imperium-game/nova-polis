//! `polis:start`: starts a round and makes its first admin, who sets a
//! password and a second factor through the link and then invites the
//! players in the admin panel (issue #169).

use laravel::console::{Console, command};
use polis_core::Param;

use crate::game::{self, accounts};
use crate::http::handlers::admin::invitations::send_invitation;
use crate::models::ROLE_ADMIN;

/// Start a new round and mail its first admin the link to set a password.
#[command("polis:start")]
pub async fn start(
    /// The name of the admin.
    name: String,
    /// The email address of the admin.
    email: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let round = game::start_round().await?;
    let admin = match accounts::open(round, &name, &email, ROLE_ADMIN, None).await? {
        Ok(admin) => admin,
        Err(refusal) => return Err(laravel::Error::msg(refusal)),
    };
    let hours = Param::AccountInviteHours.spec().default;
    send_invitation(&admin, hours).await?;
    console.success(format!("Runde {round} läuft."));
    console.line(format!(
        "Passwort setzen für {name}: Link an {} geschickt ({hours} Stunden gültig).",
        admin.email
    ));
    Ok(())
}
