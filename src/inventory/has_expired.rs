use super::prelude::*;

impl Inventory {
    pub(crate) fn has_expired(&self, reservation: &StockReservation) -> bool {
        reservation
            .expires_at
            .is_some_and(|expires_at| expires_at <= now().timestamp())
    }
}
