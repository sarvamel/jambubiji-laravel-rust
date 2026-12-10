use super::prelude::*;

pub(crate) async fn locked_reservation(id: i64) -> laravel::Result<StockReservation> {
    StockReservation::query()
        .filter(StockReservation::id.eq(id))
        .lock_for_update()
        .first()
        .await?
        .ok_or_else(|| StockError::ReservationNotFound(id).into())
}
