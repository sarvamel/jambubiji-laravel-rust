use super::prelude::*;

/// Find or create two levels and lock them in key order, so two transfers in
/// opposite directions cannot deadlock.
pub(crate) async fn locked_pair(item_id: i64, from: &str, to: &str) -> laravel::Result<(StockLevel, StockLevel)> {
    let left = ensure_level(item_id, from).await?;
    let right = ensure_level(item_id, to).await?;

    let (low, high) = if left.id <= right.id {
        (left.id, right.id)
    } else {
        (right.id, left.id)
    };

    let low = lock_level(low)
        .await?
        .ok_or_else(|| StockError::LevelNotFound(item_id, from.to_owned()))?;

    let high = lock_level(high)
        .await?
        .ok_or_else(|| StockError::LevelNotFound(item_id, to.to_owned()))?;

    Ok(if low.location == from { (low, high) } else { (high, low) })
}
