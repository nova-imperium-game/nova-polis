//! The game master (okf/features/game-master.md, #168): the sentences of an
//! intervention for the log, the notices „Spielleitung“ a realm keeps, the
//! tables of the GM surface (`/gm`) and what „Ausgleichen“ proposes for a
//! single action of a player. The GM has no seat: it acts through the
//! commands of `polis_core::gm` and may look at the game of a realm as its
//! player sees it (`users.viewing_seat`, read-only).

use laravel::db;
use polis_core::gm::{Happened, Note};
use polis_core::{EventKind, Good, Param, PlayerId};
use serde_json::{Value, json};

use crate::game::notices::{Notice, Sheet};
use crate::game::{Round, describe_world};

/// The action of an intervention in `game_events`: the public feed leaves
/// these out, the admin log shows them.
pub const ACTION: &str = "Spielleitung";

/// The verb of the audit log for an intervention.
#[must_use]
pub fn verb(happened: &Happened) -> &'static str {
    match happened {
        Happened::Adjusted { .. } => "gm.adjust",
        Happened::OreAdjusted { .. } => "gm.adjust-ore",
        Happened::Messaged { .. } => "gm.message",
    }
}

fn signed(delta: i64) -> String {
    if delta > 0 {
        format!("+{delta}")
    } else {
        delta.to_string()
    }
}

/// What changed, short: „+300 Adamant auf Aur“, „-40 Erz“, „Nachricht“.
#[must_use]
pub fn change(round: &Round, happened: &Happened) -> String {
    match happened {
        Happened::Adjusted { world, good, delta, .. } => format!(
            "{} {} auf {}",
            signed(*delta),
            good.label(),
            describe_world(round, *world)
        ),
        Happened::OreAdjusted { delta, .. } => format!("{} Erz", signed(*delta)),
        Happened::Messaged { .. } => "Nachricht".to_owned(),
    }
}

/// How the realm learnt of it: „mit Hinweis“ or „still“.
#[must_use]
pub fn told(note: &Note) -> &'static str {
    if note.notify { "mit Hinweis" } else { "still" }
}

/// The sentence of the log: what, for whom, why and whether told.
#[must_use]
pub fn describe(round: &Round, happened: &Happened) -> String {
    let note = happened.note();
    format!(
        "Spielleitung: {} für {} – {} ({})",
        change(round, happened),
        round.name_of(happened.player()),
        note.reason,
        told(note)
    )
}

/// The notices „Spielleitung“ of `seat`, the newest first.
#[must_use]
pub fn notices(round: &Round, seat: PlayerId) -> Vec<Notice> {
    let world = round.world_now();
    world
        .gm
        .notices_of(seat)
        .iter()
        .rev()
        .map(|notice| Notice {
            key: format!("gm:{}", notice.number),
            sheet: Sheet::Radio,
            title: format!("Spielleitung: {}", change(round, &notice.happened)),
            happened: Some(notice.moment),
            category: Some(ACTION.to_owned()),
            details: vec![notice.happened.note().reason.clone()],
            ..Notice::default()
        })
        .collect()
}

/// What „Ausgleichen“ proposes for an event of a player: the bookings that
/// take its known costs back, as `{ "order", "world", "good", "amount" }`.
/// Empty for an event without known costs: the GM books by hand.
#[must_use]
pub fn compensation(kind: &EventKind) -> Vec<Value> {
    match kind {
        EventKind::Built { cost, .. } => vec![json!({ "order": "ore", "amount": cost })],
        EventKind::Raised { world, price, .. } => [
            (Good::Adamant, price.adamant),
            (Good::Psikristall, price.psikristall),
        ]
        .into_iter()
        .filter(|(_, amount)| *amount > 0)
        .map(|(good, amount)| json!({ "order": "adjust", "world": world.to_string(), "good": good, "amount": amount }))
        .collect(),
        EventKind::WorkshopPlaced { world, cost, .. } => {
            vec![json!({ "order": "adjust", "world": world.to_string(), "good": Good::Adamant, "amount": cost })]
        }
        _ => Vec::new(),
    }
}

/// The realms of the round, a row each: seat, name, worlds, Adamant in
/// store and the interventions so far.
#[must_use]
pub fn realms(round: &Round) -> Vec<Value> {
    let world = round.world_now();
    world
        .players
        .iter()
        .map(|(seat, player)| {
            let held = world.universe.worlds_of(*seat);
            let (count, adamant) = held.fold((0_i64, 0_i64), |(count, adamant), (_, planet)| {
                (count + 1, adamant + planet.stock_of(Good::Adamant))
            });
            json!({
                "seat": seat.0,
                "name": player.name,
                "worlds": count,
                "adamant": adamant,
                "ore": player.home.ore,
                "told": world.gm.notices_of(*seat).len(),
            })
        })
        .collect()
}

/// The worlds of `seat` with their stores.
fn worlds_of(round: &Round, seat: PlayerId) -> Vec<Value> {
    let world = round.world_now();
    world
        .universe
        .planets
        .iter()
        .filter(|(_, planet)| planet.owner == Some(seat))
        .map(|(place, planet)| {
            let stock: Vec<Value> = Good::ALL
                .iter()
                .map(|good| json!({ "good": good, "label": good.label(), "amount": planet.stock_of(*good) }))
                .collect();
            json!({ "place": place.to_string(), "name": planet.name, "stock": stock })
        })
        .collect()
}

/// The actions of `seat`, newest first, each with what „Ausgleichen“ books.
async fn actions_of(round: &Round, seat: PlayerId) -> laravel::Result<Vec<Value>> {
    let id = round.id;
    let name = round.name_of(seat);
    let rows = round.value(Param::GmActionRows);
    let action = ACTION;
    let records = db::query!(
        "SELECT seq, action, detail, payload FROM game_events
         WHERE round_id = {id} AND actor = {name} AND action <> {action} ORDER BY seq DESC LIMIT {rows}"
    )
    .select()
    .await?;
    records
        .into_iter()
        .map(|record| {
            let payload: Value = record.try_get("payload")?;
            let proposal =
                serde_json::from_value::<EventKind>(payload).map_or_else(|_| Vec::new(), |kind| compensation(&kind));
            Ok(json!({
                "seq": record.try_get::<i64>("seq")?,
                "action": record.try_get::<String>("action")?,
                "text": record.try_get::<String>("detail")?,
                "compensation": proposal,
            }))
        })
        .collect()
}

/// The interventions in the realm of `seat`, newest first.
async fn interventions(round: &Round, seat: PlayerId) -> laravel::Result<Vec<Value>> {
    let id = round.id;
    let action = ACTION;
    let rows = round.value(Param::GmActionRows);
    let records = db::query!(
        "SELECT seq, payload FROM game_events WHERE round_id = {id} AND action = {action} ORDER BY seq DESC LIMIT {rows}"
    )
    .select()
    .await?;
    let mut shown = Vec::new();
    for record in records {
        let payload: Value = record.try_get("payload")?;
        if let Ok(EventKind::Gm(happened)) = serde_json::from_value::<EventKind>(payload)
            && happened.player() == seat
        {
            shown.push(json!({
                "seq": record.try_get::<i64>("seq")?,
                "change": change(round, &happened),
                "reason": happened.note().reason,
                "told": told(happened.note()),
            }));
        }
    }
    Ok(shown)
}

/// One realm on the GM surface: its worlds with their stores, the ore of
/// its home world, its actions and the interventions in it; `None` for an
/// empty seat.
///
/// # Errors
///
/// Fails when the store does.
pub async fn realm(round: &Round, seat: PlayerId) -> laravel::Result<Option<Value>> {
    let world = round.world_now();
    let Some(player) = world.players.get(&seat) else {
        return Ok(None);
    };
    Ok(Some(json!({
        "seat": seat.0,
        "name": player.name,
        "ore": player.home.ore,
        "worlds": worlds_of(round, seat),
        "goods": Good::ALL.iter().map(|good| json!({ "good": good, "label": good.label() })).collect::<Vec<_>>(),
        "actions": actions_of(round, seat).await?,
        "interventions": interventions(round, seat).await?,
    })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use polis_core::gm::Order;
    use polis_core::{Building, Command, GameMs};

    fn round() -> (Round, PlayerId) {
        let mut round = Round::for_tests();
        round.clock.frozen = Some(GameMs(0));
        round
            .world
            .apply(&round.settings, GameMs(0), &Command::Join { name: "Lea".to_owned() })
            .expect("a seat");
        (round, PlayerId(1))
    }

    fn note(reason: &str, notify: bool) -> Note {
        Note {
            reason: reason.to_owned(),
            notify,
        }
    }

    #[test]
    fn an_intervention_reads_as_change_realm_reason_and_telling() {
        let (mut round, lea) = round();
        let capital = round.world.players[&lea].capital.expect("a capital");
        let order = Order::Adjust {
            player: lea,
            world: capital,
            good: Good::Adamant,
            delta: 300,
            note: note("Fehler im Handel", false),
        };
        let events = round
            .world
            .apply(&round.settings, GameMs(0), &Command::Gm(order))
            .expect("booked");
        let EventKind::Gm(happened) = &events[0].kind else {
            panic!("an intervention");
        };
        let name = describe_world(&round, capital);
        assert_eq!(
            describe(&round, happened),
            format!("Spielleitung: +300 Adamant auf {name} für Lea – Fehler im Handel (still)")
        );
        assert_eq!(verb(happened), "gm.adjust");
        assert_eq!(notices(&round, lea).len(), 0, "silent");
        let (action, sentence) = crate::game::describe(&round, &events[0]);
        assert_eq!(action, ACTION);
        assert_eq!(sentence, describe(&round, happened));
    }

    #[test]
    fn a_told_realm_sees_the_change_and_the_reason() {
        let (mut round, lea) = round();
        for order in [
            Order::AdjustOre {
                player: lea,
                delta: -40,
                note: note("Mine doppelt", true),
            },
            Order::Message {
                player: lea,
                note: note("Behoben", true),
            },
        ] {
            round
                .world
                .apply(&round.settings, GameMs(0), &Command::Gm(order))
                .expect("done");
        }
        let shown = notices(&round, lea);
        let titles: Vec<&str> = shown.iter().map(|notice| notice.title.as_str()).collect();
        assert_eq!(titles, ["Spielleitung: Nachricht", "Spielleitung: -40 Erz"]);
        assert_eq!(shown[0].details, ["Behoben"]);
        assert_eq!(shown[0].sheet, Sheet::Radio);
        assert_eq!(
            verb(&Happened::Messaged {
                player: lea,
                note: note("x", true)
            }),
            "gm.message"
        );
        assert_eq!(
            verb(&Happened::OreAdjusted {
                player: lea,
                delta: 1,
                stock: 1,
                note: note("x", true)
            }),
            "gm.adjust-ore"
        );
    }

    #[test]
    fn compensation_takes_known_costs_back() {
        let (mut round, lea) = round();
        let events = round
            .world
            .apply(
                &round.settings,
                GameMs(0),
                &Command::Build {
                    player: lea,
                    building: Building::Mine,
                },
            )
            .expect("built");
        let EventKind::Built { cost, .. } = events[0].kind else {
            panic!("a building");
        };
        assert_eq!(
            compensation(&events[0].kind),
            [json!({ "order": "ore", "amount": cost })]
        );
        let joined = EventKind::Joined {
            player: lea,
            name: "Lea".to_owned(),
        };
        assert_eq!(compensation(&joined).len(), 0);
    }
}
