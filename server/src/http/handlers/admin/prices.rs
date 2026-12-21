//! The tab „Preise“: the inflation index, the realm factor of every realm and
//! what each standing mechanic costs now (#167, okf/features/pricing.md). The
//! knobs themselves are numbers of the system `pricing` in „Zahlen“.

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use polis_core::PlayerId;
use polis_core::pricing::{self, SCALED};
use serde_json::json;

use super::{admin, read};
use crate::game::windows::universe::grouped;
use crate::game::{self, game_time_label};

/// A factor in ‰ as the admin reads it, such as `×1,50`.
fn times(permille: i64) -> String {
    let mut text = format!(
        "×{},{:03}",
        permille / polis_core::universe::PER_MILLE,
        permille % polis_core::universe::PER_MILLE
    );
    text.pop();
    text
}

/// Shows the factors and prices.
///
/// # Errors
///
/// 403 for anyone but an admin; fails when the store does.
pub async fn index(auth: Auth<crate::models::User>) -> laravel::Result<Page> {
    let (user, round_id) = admin(&auth).await?;
    read(&user, round_id, "Preise").await?;
    let round = game::load(round_id).await?;
    let world = round.world_now();
    let moment = round.game_time();
    let seats: Vec<PlayerId> = world.players.keys().copied().collect();
    let index = seats.first().map_or(polis_core::universe::PER_MILLE, |seat| {
        pricing::factors(&world, &round.settings, moment, *seat).index
    });
    let realms: Vec<serde_json::Value> = seats
        .iter()
        .map(|seat| {
            let factors = pricing::factors(&world, &round.settings, moment, *seat);
            json!({
                "seat": seat.0,
                "name": world.players[seat].name,
                "factor": times(factors.realm),
            })
        })
        .collect();
    let mechanics: Vec<serde_json::Value> = SCALED
        .iter()
        .map(|param| {
            let prices: Vec<String> = seats
                .iter()
                .map(|seat| grouped(round.price(&world, *seat, *param)))
                .collect();
            json!({
                "code": param.spec().code,
                "label": param.spec().label,
                "base": grouped(round.settings.value(*param, moment)),
                "prices": prices,
            })
        })
        .collect();
    let measured = world.pricing.measured.map(game_time_label);
    Ok(inertia::render(
        "Admin/Preise",
        props! {
            index => times(index),
            measured => measured,
            realms => realms,
            mechanics => mechanics,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::times;

    #[test]
    fn a_factor_reads_with_two_decimals() {
        assert_eq!(times(3000), "×3,00");
        assert_eq!(times(1500), "×1,50");
        assert_eq!(times(1333), "×1,33");
        assert_eq!(times(250), "×0,25");
    }
}
