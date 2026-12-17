//! The support tickets (Sys/Tickets, #729): the categories the admin keeps,
//! the tickets players file with the context they stood in, and the
//! conversation between player and game master. Tickets live in the store
//! beside the world, not in it; a round only keys them.

use laravel::db;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::Value;

use super::audit;

/// A ticket nobody answered yet, or whose player wrote last.
pub const OPEN: &str = "open";
/// A ticket whose game master wrote last.
pub const ANSWERED: &str = "answered";
/// A ticket the game master closed.
pub const CLOSED: &str = "closed";

/// What the game master is called to a player, never the name of the account.
pub const MASTER: &str = "Spielleitung";

/// A category a ticket is filed under.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Category {
    /// The record id.
    pub id: i64,
    /// The name the player picks.
    pub name: String,
    /// Whether the player is offered it.
    pub active: bool,
}

/// One line of a list of tickets.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Entry {
    /// The record id.
    pub id: i64,
    /// What the player wrote first.
    pub text: String,
    /// The name of the category.
    pub category: String,
    /// The seat of the player.
    pub seat: i64,
    /// The name of the realm when the ticket was filed.
    pub realm: String,
    /// `open`, `answered` or `closed`.
    pub status: String,
    /// When it was filed, as text (UTC).
    pub when: String,
}

/// One message of a conversation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Message {
    /// Whether the game master wrote it.
    pub master: bool,
    /// The text.
    pub text: String,
    /// When, as text (UTC).
    pub when: String,
}

/// A ticket with its context and its conversation.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Detail {
    /// The line of the list.
    #[serde(flatten)]
    pub entry: Entry,
    /// The account of the player.
    pub user: i64,
    /// The realm, the open windows, the round and the game time of the filing.
    pub context: Value,
    /// The conversation, oldest first; the first message is the text.
    pub messages: Vec<Message>,
}

fn entry_of(record: &db::Row) -> laravel::Result<Entry> {
    let context: Value = record.try_get("context")?;
    let created: Timestamp = record.try_get("created_at")?;
    Ok(Entry {
        id: record.try_get("id")?,
        text: record.try_get("text")?,
        category: record.try_get("category")?,
        seat: record.try_get("seat")?,
        realm: context["realm"].as_str().unwrap_or_default().to_owned(),
        status: record.try_get("status")?,
        when: audit::label(created),
    })
}

/// The categories in the order they are offered; `every` includes those that
/// are switched off.
///
/// # Errors
///
/// Fails when the store does.
pub async fn categories(every: bool) -> laravel::Result<Vec<Category>> {
    let records =
        db::query!("SELECT id, name, active FROM ticket_categories WHERE active OR {every} ORDER BY position, id")
            .select()
            .await?;
    records
        .iter()
        .map(|record| {
            Ok(Category {
                id: record.try_get("id")?,
                name: record.try_get("name")?,
                active: record.try_get("active")?,
            })
        })
        .collect()
}

/// Adds a category at the end of the list.
///
/// # Errors
///
/// Fails when the store does.
pub async fn add_category(name: &str) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO ticket_categories (name, active, position)
         VALUES ({name}, true, (SELECT COALESCE(MAX(position), 0) + 1 FROM ticket_categories))"
    )
    .insert()
    .await?;
    Ok(())
}

/// Renames a category; whether it exists.
///
/// # Errors
///
/// Fails when the store does.
pub async fn rename_category(category: i64, name: &str) -> laravel::Result<bool> {
    let changed = db::query!("UPDATE ticket_categories SET name = {name} WHERE id = {category}")
        .update()
        .await?;
    Ok(changed > 0)
}

/// Switches a category on or off; whether it exists.
///
/// # Errors
///
/// Fails when the store does.
pub async fn set_category(category: i64, active: bool) -> laravel::Result<bool> {
    let changed = db::query!("UPDATE ticket_categories SET active = {active} WHERE id = {category}")
        .update()
        .await?;
    Ok(changed > 0)
}

/// Whether the player is offered the category.
///
/// # Errors
///
/// Fails when the store does.
pub async fn offered(category: i64) -> laravel::Result<bool> {
    Ok(categories(false)
        .await?
        .iter()
        .any(|candidate| candidate.id == category))
}

/// What a player files.
#[derive(Clone, Debug)]
pub struct Filing {
    /// The round.
    pub round: i64,
    /// The account of the player.
    pub user: i64,
    /// The seat of the player.
    pub seat: i64,
    /// The category.
    pub category: i64,
    /// The text.
    pub text: String,
    /// The context recorded with it.
    pub context: Value,
}

/// Files a ticket, its text the first message; its record id.
///
/// # Errors
///
/// Fails when the store does.
pub async fn file(filing: Filing) -> laravel::Result<i64> {
    let Filing {
        round,
        user,
        seat,
        category,
        text,
        context,
    } = filing;
    let status = OPEN;
    let ticket = db::query!(
        "INSERT INTO support_tickets (round_id, user_id, seat, category_id, text, context, status)
         VALUES ({round}, {user}, {seat}, {category}, {text}, {context}, {status}) RETURNING id"
    )
    .insert_returning_id()
    .await?
    .ok_or_else(|| laravel::Error::msg("no ticket id"))?;
    write(ticket, false, user, &text).await?;
    Ok(ticket)
}

async fn write(ticket: i64, master: bool, author: i64, text: &str) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO ticket_messages (ticket_id, from_master, author, text)
         VALUES ({ticket}, {master}, {author}, {text})"
    )
    .insert()
    .await?;
    Ok(())
}

/// Adds a message to a ticket in one transaction; a game master's makes it
/// answered, a player's makes it open again. A closed ticket takes no more
/// messages: the player files a new one.
///
/// # Errors
///
/// Fails when the store does.
pub async fn speak(ticket: i64, master: bool, author: i64, text: &str) -> laravel::Result<bool> {
    let status = if master { ANSWERED } else { OPEN };
    let closed = CLOSED;
    let text = text.to_owned();
    db::transaction(async move |transaction| {
        let changed = db::query!(
            transaction,
            "UPDATE support_tickets SET status = {status} WHERE id = {ticket} AND status <> {closed}"
        )
        .update()
        .await?;
        if changed == 0 {
            return Ok(false);
        }
        db::query!(
            transaction,
            "INSERT INTO ticket_messages (ticket_id, from_master, author, text)
             VALUES ({ticket}, {master}, {author}, {text})"
        )
        .insert()
        .await?;
        Ok(true)
    })
    .await
}

/// Whether the account still holds the seat in the round.
///
/// # Errors
///
/// Fails when the store does.
pub async fn holds(user: i64, round: i64, seat: i64) -> laravel::Result<bool> {
    let found = db::query!("SELECT id FROM users WHERE id = {user} AND round_id = {round} AND seat = {seat}")
        .select_one()
        .await?;
    Ok(found.is_some())
}

/// Closes a ticket.
///
/// # Errors
///
/// Fails when the store does.
pub async fn close(ticket: i64) -> laravel::Result<()> {
    let status = CLOSED;
    db::query!("UPDATE support_tickets SET status = {status} WHERE id = {ticket}")
        .update()
        .await?;
    Ok(())
}

/// The newest tickets of a round, for the game master.
///
/// # Errors
///
/// Fails when the store does.
pub async fn of_round(round: i64, rows: i64) -> laravel::Result<Vec<Entry>> {
    let records = db::query!(
        "SELECT t.id, t.text, t.seat, t.status, t.created_at, t.context, c.name AS category FROM support_tickets t JOIN ticket_categories c ON c.id = t.category_id
         WHERE t.round_id = {round} ORDER BY t.id DESC LIMIT {rows}"
    )
    .select()
    .await?;
    records.iter().map(entry_of).collect()
}

/// The newest tickets of one player in a round.
///
/// # Errors
///
/// Fails when the store does.
pub async fn of_user(user: i64, round: i64, rows: i64) -> laravel::Result<Vec<Entry>> {
    let records = db::query!(
        "SELECT t.id, t.text, t.seat, t.status, t.created_at, t.context, c.name AS category FROM support_tickets t JOIN ticket_categories c ON c.id = t.category_id
         WHERE t.user_id = {user} AND t.round_id = {round} ORDER BY t.id DESC LIMIT {rows}"
    )
    .select()
    .await?;
    records.iter().map(entry_of).collect()
}

/// How many tickets of a round wait for the game master.
///
/// # Errors
///
/// Fails when the store does.
pub async fn waiting(round: i64) -> laravel::Result<i64> {
    let status = OPEN;
    let record =
        db::query!("SELECT COUNT(*) AS number FROM support_tickets WHERE round_id = {round} AND status = {status}")
            .select_one()
            .await?
            .ok_or_else(|| laravel::Error::msg("no count"))?;
    record.try_get("number")
}

/// One ticket of a round with its conversation.
///
/// # Errors
///
/// Fails when the store does.
pub async fn detail(round: i64, ticket: i64) -> laravel::Result<Option<Detail>> {
    let Some(record) = db::query!(
        "SELECT t.id, t.text, t.seat, t.status, t.created_at, t.context, c.name AS category, t.user_id FROM support_tickets t JOIN ticket_categories c ON c.id = t.category_id
         WHERE t.id = {ticket} AND t.round_id = {round}"
    )
    .select_one()
    .await?
    else {
        return Ok(None);
    };
    let records =
        db::query!("SELECT from_master, text, created_at FROM ticket_messages WHERE ticket_id = {ticket} ORDER BY id")
            .select()
            .await?;
    let mut messages = Vec::with_capacity(records.len());
    for line in &records {
        let created: Timestamp = line.try_get("created_at")?;
        messages.push(Message {
            master: line.try_get("from_master")?,
            text: line.try_get("text")?,
            when: audit::label(created),
        });
    }
    Ok(Some(Detail {
        entry: entry_of(&record)?,
        user: record.try_get("user_id")?,
        context: record.try_get("context")?,
        messages,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_game_master_is_never_named_by_account() {
        assert_eq!(MASTER, "Spielleitung");
        assert_ne!(OPEN, ANSWERED);
        assert_ne!(ANSWERED, CLOSED);
    }
}
