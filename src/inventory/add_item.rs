use super::prelude::*;

impl Inventory {
    /// Register a new item. Duplicate SKUs are rejected before the insert; the
    /// unique index covers the race.
    pub async fn add_item(&self, input: NewItem) -> StockResult<StockItem> {
        input.validate()?;

        let sku = input.normalized_sku()?;

        if StockItem::query()
            .filter(StockItem::sku.eq(sku.as_str()))
            .exists()
            .await?
        {
            return Err(StockError::AlreadyExists(sku));
        }

        let item = create!(StockItem {
            sku: sku.clone(),
            name: input.name.trim().to_owned(),
            unit: input.normalized_unit(),
            low_stock_threshold: input.low_stock_threshold,
        })
        .await;

        match item {
            Ok(item) => Ok(item),
            Err(error) => {
                let exists = StockItem::query()
                    .filter(StockItem::sku.eq(sku.as_str()))
                    .exists()
                    .await
                    .unwrap_or(false);

                if exists {
                    Err(StockError::AlreadyExists(sku))
                } else {
                    Err(StockError::Database(error))
                }
            }
        }
    }
}
