use laravel::db::Transaction;

/// The overview and the filters of the Protokoll read the newest entries by
/// time (#170, okf/architecture/surfaces.md).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("game_events", |table| {
            table.index(["round_id", "created_at"]);
        })
        .await?;
    tx.schema()
        .alter("audit_entries", |table| {
            table.index(["round_id", "created_at"]);
        })
        .await
}
