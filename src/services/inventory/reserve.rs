use super::prelude::*;

impl Inventory {
    /// Hold stock for an owner so a later [`commit`](Self::commit) can take it.
    ///
    /// `ttl` overrides the engine's default hold time. The level row is locked
    /// with `SELECT ... FOR UPDATE`, so two concurrent holds cannot take the
    /// same units. SQLite serializes writers instead of locking rows.
    pub async fn reserve(
        &self,
        sku: &str,
        location: Option<&str>,
        quantity: i64,
        owner: &Owner,
        ttl: Option<Span>,
    ) -> StockResult<StockReservation> {
        positive(quantity)?;
        owner.validate()?;

        let item = self.find_item(sku).await?;
        let location = self.location(location)?;
        let owner_type = owner.normalized_class();
        let expires_at = self.expires_at(ttl);

        let outcome = db::transaction(async |_| -> laravel::Result<StockReservation> {
            let mut level = locked_level(item.id, &location).await?;

            take(&level, &item.sku, &location, quantity)?;

            update!(level { reserved += quantity }).await?;

            let reservation = create!(StockReservation {
                item_id: item.id,
                location: location.clone(),
                quantity,
                owner_type: owner_type.clone(),
                owner_id: owner.id,
                status: ReservationStatus::Held,
                expires_at: Some(expires_at),
            })
            .await?;

            Ok(reservation)
        })
        .await;

        unpack(outcome)
    }
}
