use super::prelude::*;

impl Inventory {
    /// The level for an item at a location.
    pub async fn level(&self, sku: &str, location: Option<&str>) -> StockResult<StockLevel> {
        let item = self.find_item(sku).await?;
        let location = self.location(location)?;

        StockLevel::query()
            .filter(StockLevel::item_id.eq(item.id))
            .filter(StockLevel::location.eq(location.as_str()))
            .first()
            .await?
            .ok_or(StockError::LevelNotFound(item.id, location))
    }
}
