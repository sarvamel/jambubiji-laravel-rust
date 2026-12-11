use super::prelude::*;

impl Inventory {
    /// Correct a level by `delta`, positive or negative, without dropping below
    /// the reserved count.
    pub async fn adjust(
        &self,
        sku: &str,
        location: Option<&str>,
        delta: i64,
        reason: Option<&str>,
    ) -> StockResult<StockLevel> {
        if delta == 0 {
            return Err(StockError::InvalidQuantity(delta));
        }

        let item = self.find_item(sku).await?;
        let location = self.location(location)?;
        let reason = normalize_reference(reason);

        let outcome = db::transaction(async |_| -> laravel::Result<StockLevel> {
            let mut level = locked_level(item.id, &location).await?;

            if level.quantity + delta < level.reserved {
                return Err(StockError::ReservedStock(item.sku.clone(), location.clone(), level.reserved).into());
            }

            update!(level { quantity += delta }).await?;

            create!(StockMovement {
                item_id: item.id,
                location: location.clone(),
                kind: MovementKind::Adjust,
                quantity: delta,
                reason,
                reference: None,
            })
            .await?;

            Ok(level)
        })
        .await;

        unpack(outcome)
    }
}
