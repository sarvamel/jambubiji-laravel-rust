use super::prelude::*;

impl Inventory {
    /// Every reservation an owner made, newest first.
    pub async fn reservations(&self, owner: &Owner) -> StockResult<Vec<StockReservation>> {
        owner.validate()?;

        Ok(StockReservation::query()
            .filter(StockReservation::owner_type.eq(owner.normalized_class()))
            .filter(StockReservation::owner_id.eq(owner.id))
            .order_by(StockReservation::id.desc())
            .get()
            .await?)
    }
}
