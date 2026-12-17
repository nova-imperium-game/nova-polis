use laravel::db::Transaction;

/// The detection of multiple accounts (Kat/L-10): one switch for the whole
/// server, marks of salted address hashes per account and minute, contacts
/// between accounts and the cases the hourly sweep reports.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("server_settings", |table| {
            table.id();
            table.string("name").unique();
            table.string("value");
            table.timestamps();
        })
        .await?;
    tx.schema()
        .create("account_marks", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.big_integer("minute_ms");
            table.string("address");
            table.unique(["user_id", "minute_ms", "address"]);
            table.index(["minute_ms"]);
        })
        .await?;
    tx.schema()
        .create("account_cases", |table| {
            table.id();
            table.foreign_id("account_a").nullable().references("users").null_on_delete();
            table.foreign_id("account_b").nullable().references("users").null_on_delete();
            table.integer("times");
            table.big_integer("first_ms");
            table.big_integer("last_ms");
            table.big_integer("closed_ms").nullable();
            table.index(["account_a", "account_b"]);
        })
        .await?;
    tx.schema()
        .create("account_contacts", |table| {
            table.id();
            table.foreign_id("from_user").references("users").cascade_on_delete();
            table.foreign_id("to_user").references("users").cascade_on_delete();
            table.string("kind");
            table.big_integer("at_ms");
            table.foreign_id("case_id").nullable().references("account_cases").cascade_on_delete();
            table.index(["at_ms"]);
        })
        .await
}
