use super::prelude::*;

impl Inventory {
    /// Add stock at a location and record the movement.
    pub async fn receive(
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

            update!(level { quantity += quantity }).await?;

            create!(StockMovement {
                item_id: item.id,
                location: location.clone(),
                kind: MovementKind::Receive,
                quantity,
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
