//! Domain events of the application.

use laravel::event::Event;

/// Something in a round changed; the browsers of the round reload what they
/// show. `notice` is the sentence for the feed, if any.
#[derive(Event)]
#[event(broadcast(private = "round.{round}", immediately))]
pub struct RoundChanged {
    /// The round.
    pub round: i64,
    /// The sentence for the feed.
    pub notice: Option<String>,
}
