use super::prelude::*;

/// Find or create a level row.
pub(crate) async fn ensure_level(item_id: i64, location: &str) -> laravel::Result<StockLevel> {
    StockLevel::first_or_create(
        StockLevel::item_id.eq(item_id) & StockLevel::location.eq(location),
        create!(StockLevel {
            quantity: 0,
            reserved: 0,
            ..
        }),
    )
    .await
}
