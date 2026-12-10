use laravel::db::Transaction;

/// Create the stock levels table.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("karung_levels", |table| {
            table.id();
            table
                .foreign_id("item_id")
                .references("karung_items")
                .cascade_on_delete();
            table.string("location");
            table.integer("quantity").default(0);
            table.integer("reserved").default(0);
            table.timestamps();

            table.unique(["item_id", "location"]);
        })
        .await
}
