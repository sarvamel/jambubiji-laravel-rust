use super::prelude::*;

impl Inventory {
    /// Expire every held reservation whose time has passed and free its stock.
    /// Returns how many reservations this run expired.
    pub async fn expire(&self) -> StockResult<usize> {
        let due = StockReservation::query()
            .filter(StockReservation::status.eq(ReservationStatus::Held))
            .filter(StockReservation::expires_at.is_not_null())
            .filter(StockReservation::expires_at.le(now()))
            .get()
            .await?;

        let mut expired = 0;

        for reservation in due {
            let id = reservation.id;

            let outcome = db::transaction(async |_| -> laravel::Result<bool> {
                let reservation = locked_reservation(id).await?;

                if reservation.status != ReservationStatus::Held || !self.has_expired(&reservation) {
                    return Ok(false);
                }

                expire_locked(reservation).await?;

                Ok(true)
            })
            .await;

            if unpack(outcome)? {
                expired += 1;
            }
        }

        Ok(expired)
    }
}
