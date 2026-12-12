//! The broadcast channels: one private channel per round, for its accounts.

use laravel::broadcast::Channels;
use laravel::prelude::*;

use crate::models::User;

/// Registers the broadcast channels.
pub fn routes(channel: &mut Channels) {
    channel.private("round.{round}", round);
}

async fn round(Params(round): Params<i64>, user: Authenticated<User>) -> bool {
    user.round_id == Some(round)
}
