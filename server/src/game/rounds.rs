//! Round end and the next round, as in nova-imperium
//! (okf/architecture/round-and-clock.md): „Runde abschließen“ archives the
//! round and the game goes on in it; „Neue Runde“ closes the old round when it
//! is still running, starts the next one with the numbers as they stand and
//! moves every account over. The archive and the Runden-Rewind are read from
//! the events of the round; nothing else is stored but who took part.

use laravel::db::{self, Transaction};
use polis_core::rewind::{self, Card};
use polis_core::{Event, EventKind, GameMs, Param, PlayerId};
use serde::Serialize;

use super::{
    CLOSED, ENDED, RUNNING, Round, announce, append, audit, game_time_label, insert_round, load, lock, replace_world,
    save,
};
use crate::models::User;

/// A round of a line as the archive and the admin list it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Row {
    /// The round.
    pub id: i64,
    /// Its number in the line.
    pub number: i64,
    /// `running`, `closed` or `ended`.
    pub state: String,
    /// Who held a seat at the cutoff (zero while it runs).
    pub participants: i64,
    /// Whether the reader took part (a Rewind is there once it is archived).
    pub took_part: bool,
}

/// Closes the admin's round. `Ok(Err(reason))` is a refusal.
///
/// # Errors
///
/// Fails when the store does.
pub async fn close(admin: &User, round_id: i64) -> laravel::Result<Result<String, String>> {
    let outcome = db::transaction(async |transaction| {
        let mut round = lock(transaction, round_id).await?;
        if round.is_archived() {
            return Ok(Err(format!("Runde {} ist schon abgeschlossen", round.number)));
        }
        let detail = close_locked(transaction, &mut round).await?;
        Ok(Ok((detail, round.number)))
    })
    .await?;
    let Ok((detail, number)) = outcome else {
        return Ok(outcome.map(|_| String::new()));
    };
    audit::record(round_id, admin, "round.close", &format!("Runde {number}"), &detail).await?;
    announce(round_id, Some(format!("Runde {number} ist abgeschlossen"))).await?;
    Ok(Ok(detail))
}

/// Starts the next round of the admin's line; closes the old one first when
/// it still runs. Every account of the old round moves over without a seat.
/// `Ok(Err(reason))` is a refusal.
///
/// # Errors
///
/// Fails when the store does.
pub async fn next(admin: &User, round_id: i64) -> laravel::Result<Result<i64, String>> {
    let outcome = db::transaction(async |transaction| {
        let mut round = lock(transaction, round_id).await?;
        if round.state == ENDED {
            return Ok(Err(format!("Auf Runde {} folgt schon eine neue Runde", round.number)));
        }
        let closed = if round.state == RUNNING {
            Some(close_locked(transaction, &mut round).await?)
        } else {
            None
        };
        let settings = round.settings.carried(round.game_time());
        let fresh = insert_round(transaction, Some(&round), &settings).await?;
        let previous = round.id;
        let ended = ENDED;
        db::query!(
            transaction,
            "UPDATE rounds SET state = {ended}, updated_at = now() WHERE id = {previous}"
        )
        .update()
        .await?;
        db::query!(
            transaction,
            "UPDATE users SET round_id = {fresh}, seat = NULL, updated_at = now() WHERE round_id = {previous}"
        )
        .update()
        .await?;
        Ok(Ok((fresh, round.number, closed)))
    })
    .await?;
    let (fresh, number, closed) = match outcome {
        Ok(done) => done,
        Err(refusal) => return Ok(Err(refusal)),
    };
    let subject = format!("Runde {number}");
    if let Some(detail) = closed {
        audit::record(round_id, admin, "round.close", &subject, &detail).await?;
    }
    let following = format!("Runde {}", number + 1);
    audit::record(round_id, admin, "round.new", &subject, &format!("{following} begonnen")).await?;
    audit::record(fresh, admin, "round.start", &following, &format!("folgt auf {subject}")).await?;
    announce(round_id, Some(format!("{following} hat begonnen"))).await?;
    announce(fresh, None).await?;
    Ok(Ok(fresh))
}

/// Writes the cutoff of a locked running round: the standings and the close
/// as events, the state, the wall time and who took part.
async fn close_locked(transaction: &mut Transaction<'_>, round: &mut Round) -> laravel::Result<String> {
    let moment = round.game_time();
    let events = round.world.close(&round.settings, moment);
    save(transaction, round).await?;
    replace_world(transaction, round).await?;
    for event in &events {
        append(transaction, round, event).await?;
    }
    let id = round.id;
    let closed = CLOSED;
    let closed_ms = laravel::now().timestamp().as_millisecond();
    db::query!(
        transaction,
        "UPDATE rounds SET state = {closed}, closed_ms = {closed_ms}, updated_at = now() WHERE id = {id}"
    )
    .update()
    .await?;
    for (seat, player) in &round.world.players {
        let number = i64::from(seat.0);
        let name = &player.name;
        db::query!(
            transaction,
            "INSERT INTO round_participants (round_id, user_id, seat, name)
             VALUES ({id}, (SELECT id FROM users WHERE round_id = {id} AND seat = {number} LIMIT 1), {number}, {name})"
        )
        .insert()
        .await?;
    }
    CLOSED.clone_into(&mut round.state);
    round.closed_ms = Some(closed_ms);
    Ok(format!(
        "Spielzeit {}, {} Teilnehmer",
        game_time_label(moment),
        round.world.players.len()
    ))
}

/// The rounds of the line of `round`, newest first, as `reader` may see
/// them: the admin every round, a player the rounds they took part in and the
/// running one (with the lock line instead of a Rewind).
///
/// # Errors
///
/// Fails when the store does.
pub async fn rows(round: &Round, reader: &User) -> laravel::Result<Vec<Row>> {
    let realm = round.realm;
    let reader_id = i64::try_from(reader.id).unwrap_or(i64::MAX);
    let every = reader.is_admin();
    let running = RUNNING;
    let limit = round.value(Param::RoundArchiveRows);
    let records = db::query!(
        "SELECT r.id, r.number, r.state,
                (SELECT count(*) FROM round_participants p WHERE p.round_id = r.id) AS participants,
                EXISTS (SELECT 1 FROM round_participants p WHERE p.round_id = r.id AND p.user_id = {reader_id}) AS took_part
         FROM rounds r
         WHERE r.realm_id = {realm}
           AND ({every} OR r.state = {running}
                OR EXISTS (SELECT 1 FROM round_participants p WHERE p.round_id = r.id AND p.user_id = {reader_id}))
         ORDER BY r.number DESC LIMIT {limit}"
    )
    .select()
    .await?;
    records
        .into_iter()
        .map(|record| {
            Ok(Row {
                id: record.try_get("id")?,
                number: record.try_get("number")?,
                state: record.try_get("state")?,
                participants: record.try_get("participants")?,
                took_part: record.try_get("took_part")?,
            })
        })
        .collect()
}

/// The Runden-Rewind of `round_id` for `reader`: the round and the cards, or
/// `None` when the round runs, belongs to another line or the reader held no
/// seat at its cutoff (checked on every read, as in nova-imperium).
///
/// # Errors
///
/// Fails when the store does.
pub async fn rewind_of(reader: &User, round_id: i64) -> laravel::Result<Option<(Round, Vec<Card>)>> {
    let Some(own) = reader.round_id else {
        return Ok(None);
    };
    let reader_id = i64::try_from(reader.id).unwrap_or(i64::MAX);
    let seat = db::query!("SELECT seat FROM round_participants WHERE round_id = {round_id} AND user_id = {reader_id}")
        .select_one()
        .await?;
    let Some(seat) = seat else {
        return Ok(None);
    };
    let seat: i64 = seat.try_get("seat")?;
    let round = load(round_id).await?;
    if !round.is_archived() || round.realm != load(own).await?.realm {
        return Ok(None);
    }
    let events = events_of(round_id).await?;
    let player = PlayerId(u32::try_from(seat).unwrap_or_default());
    Ok(Some((round, rewind::cards(&events, player))))
}

async fn events_of(round_id: i64) -> laravel::Result<Vec<Event>> {
    let records = db::query!(
        "SELECT seq, happened_ms, settings_version, payload FROM game_events WHERE round_id = {round_id} ORDER BY seq"
    )
    .select()
    .await?;
    records
        .into_iter()
        .map(|record| {
            let payload: serde_json::Value = record.try_get("payload")?;
            let kind: EventKind = serde_json::from_value(payload)?;
            Ok(Event {
                seq: u64::try_from(record.try_get::<i64>("seq")?).unwrap_or_default(),
                happened: GameMs(record.try_get("happened_ms")?),
                settings_version: u64::try_from(record.try_get::<i64>("settings_version")?).unwrap_or_default(),
                kind,
            })
        })
        .collect()
}

/// The German word of a state.
#[must_use]
pub fn state_label(state: &str) -> &'static str {
    if state == RUNNING { "läuft" } else { "abgeschlossen" }
}

/// A card as the page shows it: the facts plus the game times as text.
#[must_use]
pub fn card_view(card: &Card) -> serde_json::Value {
    let mut view = serde_json::to_value(card).unwrap_or_default();
    if let (Card::Round { length, joined, .. }, Some(fields)) = (card, view.as_object_mut()) {
        fields.insert("length_label".to_owned(), game_time_label(*length).into());
        fields.insert("joined_label".to_owned(), game_time_label(*joined).into());
    }
    view
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_states_read_in_german() {
        assert_eq!(state_label(RUNNING), "läuft");
        assert_eq!(state_label(CLOSED), "abgeschlossen");
        assert_eq!(state_label(ENDED), "abgeschlossen");
    }

    #[test]
    fn a_round_card_carries_its_times_as_text() {
        let card = Card::Round {
            length: GameMs(93_784_000),
            joined: GameMs(0),
            participants: 2,
        };
        let view = card_view(&card);
        assert_eq!(view["kind"], "round");
        assert_eq!(view["length_label"], "1d 2h 3m 4s");
        assert_eq!(view["joined_label"], "0s");
        assert_eq!(card_view(&Card::Standing { ore: 5, mines: 1 })["ore"], 5);
    }
}
