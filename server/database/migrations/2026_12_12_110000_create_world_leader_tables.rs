use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("rounds", |table| {
            table.big_integer("version").default(0);
            table.big_integer("snapshot_version").default(0);
            table.big_integer("snapshot_seq").default(0);
            table.big_integer("seq").default(0);
            table.string("world_key").default("");
        })
        .await?;
    tx.schema()
        .create("round_commands", |table| {
            table.id();
            table.foreign_id("round_id").constrained().cascade_on_delete();
            table.big_integer("version");
            table.big_integer("moment_ms");
            table.big_integer("settings_version");
            table.jsonb("command");
            table.timestamp("created_at").use_current();
            table.unique(["round_id", "version"]);
        })
        .await?;
    tx.schema()
        .create("round_leaders", |table| {
            table.foreign_id("round_id").primary().constrained().cascade_on_delete();
            table.string("node");
            table.big_integer("epoch");
            table.big_integer("expires_ms");
            table.timestamp("updated_at").use_current();
        })
        .await
}
