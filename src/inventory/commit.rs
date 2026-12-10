use super::prelude::*;

impl Inventory {
    /// Take a held reservation out of stock and record the movement.
    ///
    /// Committing an expired hold frees it and returns
    /// [`StockError::ReservationExpired`], so a caller that retries reserves
    /// again instead of taking stock behind someone else's hold.
    pub async fn commit(&self, reservation_id: i64) -> StockResult<StockReservation> {
        let outcome = db::transaction(async |_| -> laravel::Result<CommitOutcome> {
            let reservation = locked_reservation(reservation_id).await?;

            if reservation.status != ReservationStatus::Held {
                return Err(closed(&reservation).into());
            }

            if self.has_expired(&reservation) {
                // Commit the expiry, then report it outside the transaction. Returning
                // the error here would roll the freed stock back.
                let expired = expire_locked(reservation).await?;

                return Ok(CommitOutcome::Expired(expired));
            }

            let mut level = locked_level(reservation.item_id, &reservation.location).await?;
            let quantity = reservation.quantity;

            if level.reserved < quantity {
                return Err(StockError::ReservationMismatch(reservation_id).into());
            }

            update!(level {
                quantity -= quantity,
                reserved -= quantity,
            })
            .await?;

            create!(StockMovement {
                item_id: reservation.item_id,
                location: reservation.location.clone(),
                kind: MovementKind::Commit,
                quantity: -quantity,
                reason: Some(format!("reservation {reservation_id}")),
                reference: None,
            })
            .await?;

            let mut reservation = reservation;
            update!(reservation {
                status: ReservationStatus::Committed
            })
            .await?;

            Ok(CommitOutcome::Committed(reservation))
        })
        .await;

        match unpack(outcome)? {
            CommitOutcome::Committed(reservation) => Ok(reservation),
            CommitOutcome::Expired(reservation) => Err(StockError::ReservationExpired(
                reservation.id,
                reservation.expires_at.unwrap_or_else(|| now().timestamp()),
            )),
        }
    }
}

/// What a commit did to the reservation it locked.
enum CommitOutcome {
    /// The hold left the level.
    Committed(StockReservation),
    /// The hold had expired, so it was freed instead.
    Expired(StockReservation),
}
