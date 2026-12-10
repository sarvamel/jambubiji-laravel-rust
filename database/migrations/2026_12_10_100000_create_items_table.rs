use laravel::db::Transaction;

/// Create the stock items table.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("karung_items", |table| {
            table.id();
            table.string("sku").unique();
            table.string("name");
            table.string("unit").default("unit");
            table.integer("low_stock_threshold").nullable();
            table.timestamps();
        })
        .await
}
