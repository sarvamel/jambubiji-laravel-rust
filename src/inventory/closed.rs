use super::prelude::*;

pub(crate) fn closed(reservation: &StockReservation) -> StockError {
    StockError::ReservationClosed(reservation.id, status_label(reservation.status))
}
