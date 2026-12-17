//! The options of the account that belong to the interface.

use laravel::auth::Auth;
use laravel::prelude::*;

use crate::game::menu::{self, ON};
use crate::models::User;

/// The form of „Alles zeigen“.
#[laravel::input]
#[validate(authenticated)]
pub struct ShowAll {
    /// `an` or `aus`.
    #[validate(required)]
    pub zeigen: String,
}

/// Turns „Alles zeigen“ on or off for this account: every window of the menu
/// is shown, greyed out where its stage is not reached.
///
/// # Errors
///
/// 403 for guests, 422 for a value that is neither `an` nor `aus`; fails when the store does.
pub async fn show_all(auth: Auth<User>, Valid(form): Valid<ShowAll>) -> laravel::Result<Redirect> {
    let user = auth
        .user()
        .await?
        .ok_or_else(|| laravel::abort(StatusCode::FORBIDDEN))?;
    if form.zeigen != ON && form.zeigen != menu::OFF {
        return Err(laravel::abort(StatusCode::UNPROCESSABLE_ENTITY));
    }
    menu::set_show_all(user.id, form.zeigen == ON).await?;
    Ok(Redirect::to("/"))
}
