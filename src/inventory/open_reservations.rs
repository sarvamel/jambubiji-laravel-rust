use super::prelude::*;

impl Inventory {
    /// The held reservations for an item, newest first.
    pub async fn open_reservations(&self, sku: &str) -> StockResult<Vec<StockReservation>> {
        let item = self.find_item(sku).await?;

        Ok(StockReservation::query()
            .filter(StockReservation::item_id.eq(item.id))
            .filter(StockReservation::status.eq(ReservationStatus::Held))
            .order_by(StockReservation::id.desc())
            .get()
            .await?)
    }
}
