use laravel::db::Transaction;

/// Create the stock reservations table.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("karung_reservations", |table| {
            table.id();
            table.foreign_id("item_id").references("karung_items");
            table.string("location");
            table.integer("quantity");
            table.string("owner_type");
            table.integer("owner_id");
            table.string("status");
            table.timestamp("expires_at").nullable();
            table.timestamps();

            table.index(["item_id", "location", "status"]);
            table.index(["status", "expires_at"]);
        })
        .await
}
