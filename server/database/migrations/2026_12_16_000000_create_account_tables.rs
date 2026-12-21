use laravel::db::Transaction;

/// Login with email and password, links by mail and the second factor (issue #169).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.timestamp("second_factor_at").nullable();
        })
        .await?;
    tx.schema()
        .create("account_links", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("purpose");
            table.string("token_hash").unique();
            table.big_integer("expires_ms");
            table.big_integer("used_ms").nullable();
            table.timestamps();
        })
        .await?;
    tx.schema()
        .create("second_factors", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("kind");
            table.text("secret");
            table.big_integer("last_step").nullable();
            table.big_integer("confirmed_ms").nullable();
            table.timestamps();
        })
        .await?;
    tx.schema()
        .create("recovery_codes", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("code_hash");
            table.big_integer("used_ms").nullable();
            table.timestamps();
            table.unique(["user_id", "code_hash"]);
        })
        .await
}
