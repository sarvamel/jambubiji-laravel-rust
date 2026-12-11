use super::prelude::*;

impl Inventory {
    /// Remove stock that no reservation holds and record the movement.
    pub async fn issue(
        &self,
        sku: &str,
        location: Option<&str>,
        quantity: i64,
        reference: Option<&str>,
    ) -> StockResult<StockLevel> {
        positive(quantity)?;

        let item = self.find_item(sku).await?;
        let location = self.location(location)?;
        let reference = normalize_reference(reference);

        let outcome = db::transaction(async |_| -> laravel::Result<StockLevel> {
            let mut level = locked_level(item.id, &location).await?;

            take(&level, &item.sku, &location, quantity)?;

            update!(level { quantity -= quantity }).await?;

            create!(StockMovement {
                item_id: item.id,
                location: location.clone(),
                kind: MovementKind::Issue,
                quantity: -quantity,
                reason: None,
                reference,
            })
            .await?;

            Ok(level)
        })
        .await;

        unpack(outcome)
    }
}
