use super::prelude::*;

/// Find or create a level and lock its row.
pub(crate) async fn locked_level(item_id: i64, location: &str) -> laravel::Result<StockLevel> {
    let level = ensure_level(item_id, location).await?;

    lock_level(level.id)
        .await?
        .ok_or_else(|| StockError::LevelNotFound(item_id, location.to_owned()).into())
}
