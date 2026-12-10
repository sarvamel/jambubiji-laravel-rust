use laravel::db::Transaction;

/// Create the append-only stock movements table.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("karung_movements", |table| {
            table.id();
            table.foreign_id("item_id").references("karung_items");
            table.string("location");
            table.string("kind");
            table.integer("quantity");
            table.string("reason").nullable();
            table.string("reference").nullable();
            table.timestamp("created_at");

            table.index(["item_id", "created_at"]);
        })
        .await
}
