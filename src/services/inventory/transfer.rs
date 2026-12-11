use super::prelude::*;

impl Inventory {
    /// Move stock between two locations of the same item.
    pub async fn transfer(
        &self,
        sku: &str,
        from: &str,
        to: &str,
        quantity: i64,
        reference: Option<&str>,
    ) -> StockResult<StockLevel> {
        positive(quantity)?;

        let item = self.find_item(sku).await?;
        let from = normalize_location(from)?;
        let to = normalize_location(to)?;

        if from == to {
            return Err(StockError::SameLocation(from));
        }

        let reference = normalize_reference(reference);

        let outcome = db::transaction(async |_| -> laravel::Result<StockLevel> {
            let (mut from_level, mut to_level) = locked_pair(item.id, &from, &to).await?;

            take(&from_level, &item.sku, &from, quantity)?;

            update!(from_level { quantity -= quantity }).await?;
            update!(to_level { quantity += quantity }).await?;

            create!(StockMovement {
                item_id: item.id,
                location: from.clone(),
                kind: MovementKind::TransferOut,
                quantity: -quantity,
                reason: None,
                reference: reference.clone(),
            })
            .await?;

            create!(StockMovement {
                item_id: item.id,
                location: to.clone(),
                kind: MovementKind::TransferIn,
                quantity,
                reason: None,
                reference,
            })
            .await?;

            Ok(to_level)
        })
        .await;

        unpack(outcome)
    }
}
