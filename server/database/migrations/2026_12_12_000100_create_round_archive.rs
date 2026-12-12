use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("rounds", |table| {
            table.big_integer("realm_id").nullable();
            table.big_integer("number").default(1);
            table.big_integer("closed_ms").nullable();
            table.index(["realm_id", "number"]);
        })
        .await?;
    tx.schema()
        .create("round_participants", |table| {
            table.id();
            table.foreign_id("round_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.big_integer("seat");
            table.string("name");
            table.unique(["round_id", "seat"]);
            table.index(["user_id"]);
        })
        .await
}
