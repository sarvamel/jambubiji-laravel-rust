use super::prelude::*;

/// Mark a reservation expired and free its units.
pub(crate) async fn expire_locked(mut reservation: StockReservation) -> laravel::Result<StockReservation> {
    let mut level = locked_level(reservation.item_id, &reservation.location).await?;
    let freed = reservation.quantity.min(level.reserved);

    update!(level { reserved -= freed }).await?;
    update!(reservation {
        status: ReservationStatus::Expired
    })
    .await?;

    Ok(reservation)
}
