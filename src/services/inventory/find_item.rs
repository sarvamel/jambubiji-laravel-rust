use super::prelude::*;

impl Inventory {
    /// Look an item up by SKU.
    pub async fn find_item(&self, sku: &str) -> StockResult<StockItem> {
        let sku = normalize_sku(sku)?;

        StockItem::query()
            .filter(StockItem::sku.eq(sku.as_str()))
            .first()
            .await?
            .ok_or(StockError::NotFound(sku))
    }
}
