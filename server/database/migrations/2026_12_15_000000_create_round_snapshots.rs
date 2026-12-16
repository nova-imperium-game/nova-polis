use laravel::db::Transaction;

/// The snapshots of the worlds live apart from the rounds: the leader writes
/// one (megabytes) without holding the row of the round that every action
/// locks (okf/architecture/ha.md).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("round_snapshots", |table| {
            table.foreign_id("round_id").primary().constrained().cascade_on_delete();
            table.big_integer("version");
            table.big_integer("seq");
            table.jsonb("world");
            table.timestamp("updated_at").use_current();
        })
        .await
}
