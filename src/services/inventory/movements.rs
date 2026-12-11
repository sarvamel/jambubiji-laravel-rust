use super::prelude::*;

impl Inventory {
    /// The most recent movements for an item, newest first. `limit` is clamped
    /// to 1–100.
    pub async fn movements(&self, sku: &str, limit: i64) -> StockResult<Vec<StockMovement>> {
        let item = self.find_item(sku).await?;
        let limit = u64::try_from(limit.clamp(1, 100)).unwrap_or(100);

        Ok(StockMovement::query()
            .filter(StockMovement::item_id.eq(item.id))
            .order_by(StockMovement::created_at.desc())
            .limit(limit)
            .get()
            .await?)
    }
}
