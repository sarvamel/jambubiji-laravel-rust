use super::prelude::*;

impl Inventory {
    /// The units a new reservation may take, or zero when the item has no level
    /// at the location yet.
    pub async fn available(&self, sku: &str, location: Option<&str>) -> StockResult<i64> {
        let item = self.find_item(sku).await?;
        let location = self.location(location)?;

        let level = StockLevel::query()
            .filter(StockLevel::item_id.eq(item.id))
            .filter(StockLevel::location.eq(location.as_str()))
            .first()
            .await?;

        Ok(level.map_or(0, |level| level.available()))
    }
}
