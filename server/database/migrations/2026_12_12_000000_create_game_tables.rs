use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("rounds", |table| {
            table.id();
            table.string("state");
            table.big_integer("started_ms");
            table.jsonb("clock");
            table.jsonb("world");
            table.jsonb("settings");
            table.timestamps();
        })
        .await?;
    tx.schema()
        .alter("users", |table| {
            table.string("role").default("spieler");
            table.foreign_id("round_id").nullable().constrained().cascade_on_delete();
            table.big_integer("seat").nullable();
            table.string("invited_name").nullable();
            table.string("login_token").nullable().unique();
        })
        .await?;
    tx.schema()
        .create("game_events", |table| {
            table.id();
            table.foreign_id("round_id").constrained().cascade_on_delete();
            table.big_integer("seq");
            table.big_integer("happened_ms");
            table.big_integer("settings_version");
            table.string("actor");
            table.string("action");
            table.string("detail");
            table.jsonb("payload");
            table.timestamp("created_at").use_current();
            table.unique(["round_id", "seq"]);
        })
        .await?;
    tx.schema()
        .create("audit_entries", |table| {
            table.id();
            table.foreign_id("round_id").constrained().cascade_on_delete();
            table.string("role");
            table.string("actor");
            table.string("action");
            table.string("subject");
            table.text("detail");
            table.timestamp("created_at").use_current();
            table.index(["round_id", "id"]);
        })
        .await
}
