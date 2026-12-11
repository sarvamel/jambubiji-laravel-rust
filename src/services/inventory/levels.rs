use super::prelude::*;

impl Inventory {
    /// Every level of an item, ordered by location.
    pub async fn levels(&self, sku: &str) -> StockResult<Vec<StockLevel>> {
        let item = self.find_item(sku).await?;

        Ok(StockLevel::query()
            .filter(StockLevel::item_id.eq(item.id))
            .order_by(StockLevel::location)
            .get()
            .await?)
    }
}
