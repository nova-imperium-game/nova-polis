use laravel::db::Transaction;

/// The realm a game master looks at, as its player sees it (#168).
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.big_integer("viewing_seat").nullable();
        })
        .await
}
