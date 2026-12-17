use laravel::db::{self, Transaction};

/// The first categories of a ticket, in the order they are offered.
const START_CATEGORIES: [&str; 5] = ["Fehler", "Hänge fest", "Spieler melden", "Frage", "Sonstiges"];

/// The support tickets (Sys/Tickets, #729): the categories the admin keeps,
/// the tickets of the players and the messages of their conversations.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ticket_categories", |table| {
            table.id();
            table.string("name");
            table.boolean("active").default(true);
            table.big_integer("position");
        })
        .await?;
    for (position, name) in (1_i64..).zip(START_CATEGORIES) {
        db::query!(
            tx,
            "INSERT INTO ticket_categories (name, active, position) VALUES ({name}, true, {position})"
        )
        .insert()
        .await?;
    }
    tx.schema()
        .create("support_tickets", |table| {
            table.id();
            table.foreign_id("round_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.big_integer("seat");
            table.foreign_id("category_id").references("ticket_categories");
            table.text("text");
            table.jsonb("context");
            table.string("status");
            table.timestamp("created_at").use_current();
            table.index(["round_id", "id"]);
        })
        .await?;
    tx.schema()
        .create("ticket_messages", |table| {
            table.id();
            table.foreign_id("ticket_id").references("support_tickets").cascade_on_delete();
            table.boolean("from_master");
            table.foreign_id("author").references("users");
            table.text("text");
            table.timestamp("created_at").use_current();
            table.index(["ticket_id", "id"]);
        })
        .await
}
