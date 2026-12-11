use super::prelude::*;

impl Inventory {
    /// Drop a held reservation and free its stock. Releasing an expired hold
    /// also frees it, and reports the reservation as expired.
    pub async fn release(&self, reservation_id: i64) -> StockResult<StockReservation> {
        let outcome = db::transaction(async |_| -> laravel::Result<StockReservation> {
            let reservation = locked_reservation(reservation_id).await?;

            if reservation.status != ReservationStatus::Held {
                return Err(closed(&reservation).into());
            }

            if self.has_expired(&reservation) {
                return expire_locked(reservation).await;
            }

            let mut level = locked_level(reservation.item_id, &reservation.location).await?;
            let quantity = reservation.quantity;
            let freed = quantity.min(level.reserved);

            update!(level { reserved -= freed }).await?;

            let mut reservation = reservation;
            update!(reservation {
                status: ReservationStatus::Released
            })
            .await?;

            Ok(reservation)
        })
        .await;

        unpack(outcome)
    }
}
