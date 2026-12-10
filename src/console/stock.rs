use std::collections::HashMap;

use laravel::console::command;

use super::prelude::*;

/// List stock levels.
#[command("karung:stock")]
pub async fn stock(
    /// Only show levels at or below their item's low-stock threshold.
    #[arg(long)]
    low: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    let items = StockItem::query().order_by(StockItem::sku).get().await?;

    if items.is_empty() {
        console.info("No items.");

        return Ok(());
    }

    let mut items: HashMap<i64, StockItem> = items.into_iter().map(|item| (item.id, item)).collect();

    let mut levels = StockLevel::query().order_by(StockLevel::location).get().await?;

    levels.sort_by_key(|level| {
        items
            .get(&level.item_id)
            .map_or_else(String::new, |item| item.sku.clone())
    });

    let mut rows = Vec::new();

    for level in levels {
        let Some(item) = items.remove(&level.item_id) else {
            continue;
        };

        let low_stock = item
            .low_stock_threshold
            .is_some_and(|threshold| level.quantity <= threshold);

        if low && !low_stock {
            continue;
        }

        let location = level.location.clone();

        rows.push([
            item.sku,
            location,
            level.quantity.to_string(),
            level.reserved.to_string(),
            level.available().to_string(),
            if low_stock { "low" } else { "" }.to_owned(),
        ]);
    }

    if rows.is_empty() {
        console.info("No stock levels.");

        return Ok(());
    }

    console.table(["SKU", "LOCATION", "ON HAND", "RESERVED", "AVAILABLE", "FLAG"], rows);

    Ok(())
}
