//! The inventory engine: stock levels, movements, and reservations.

use laravel::config::Section;
use laravel::container::singleton;
use laravel::db;
use laravel::model::{create, update};
use laravel::now;
use laravel::prelude::{Dates, ToSpan};
use laravel::time::{Span, Timestamp};

use crate::config::KarungConfig;
use crate::error::{StockError, StockResult};
use crate::models::{
    MovementKind, NewItem, Owner, ReservationStatus, StockItem, StockLevel, StockMovement, StockReservation,
    normalize_location, normalize_reference, normalize_sku,
};

/// Tracks stock levels, records movements, and holds stock for callers.
///
/// Resolve the engine from the container (`Inject<Inventory>`) or build one
/// with [`Inventory::new`]. The service provider registers a singleton that
/// reads `KARUNG_DEFAULT_LOCATION` and `KARUNG_RESERVATION_TTL_MINUTES`.
#[derive(Clone, Debug)]
pub struct Inventory {
    default_location: String,
    reservation_ttl_minutes: i64,
}

impl Inventory {
    /// Build an engine. `default_location` is used when an operation passes no
    /// location, and `reservation_ttl_minutes` is the default hold time.
    pub fn new(default_location: impl Into<String>, reservation_ttl_minutes: i64) -> Self {
        Self {
            default_location: default_location.into().trim().to_owned(),
            reservation_ttl_minutes,
        }
    }

    /// The location operations use when the caller names none.
    pub fn default_location(&self) -> &str {
        &self.default_location
    }

    /// The default number of minutes a reservation is held.
    pub fn reservation_ttl_minutes(&self) -> i64 {
        self.reservation_ttl_minutes
    }

    /// Register a new item. Duplicate SKUs are rejected before the insert; the
    /// unique index covers the race.
    pub async fn add_item(&self, input: NewItem) -> StockResult<StockItem> {
        input.validate()?;

        let sku = input.normalized_sku()?;

        if StockItem::query()
            .filter(StockItem::sku.eq(sku.as_str()))
            .exists()
            .await?
        {
            return Err(StockError::AlreadyExists(sku));
        }

        let item = create!(StockItem {
            sku: sku.clone(),
            name: input.name.trim().to_owned(),
            unit: input.normalized_unit(),
            low_stock_threshold: input.low_stock_threshold,
        })
        .await;

        match item {
            Ok(item) => Ok(item),
            Err(error) => {
                let exists = StockItem::query()
                    .filter(StockItem::sku.eq(sku.as_str()))
                    .exists()
                    .await
                    .unwrap_or(false);

                if exists {
                    Err(StockError::AlreadyExists(sku))
                } else {
                    Err(StockError::Database(error))
                }
            }
        }
    }

    /// Look an item up by SKU.
    pub async fn find_item(&self, sku: &str) -> StockResult<StockItem> {
        let sku = normalize_sku(sku)?;

        StockItem::query()
            .filter(StockItem::sku.eq(sku.as_str()))
            .first()
            .await?
            .ok_or(StockError::NotFound(sku))
    }

    /// Add stock at a location and record the movement.
    pub async fn receive(
        &self,
        sku: &str,
        location: Option<&str>,
        quantity: i64,
        reference: Option<&str>,
    ) -> StockResult<StockLevel> {
        positive(quantity)?;

        let item = self.find_item(sku).await?;
        let location = self.location(location)?;
        let reference = normalize_reference(reference);

        let outcome = db::transaction(async |_| -> laravel::Result<StockLevel> {
            let mut level = locked_level(item.id, &location).await?;

            update!(level { quantity += quantity }).await?;

            create!(StockMovement {
                item_id: item.id,
                location: location.clone(),
                kind: MovementKind::Receive,
                quantity,
                reason: None,
                reference,
            })
            .await?;

            Ok(level)
        })
        .await;

        unpack(outcome)
    }

    /// Remove stock that no reservation holds and record the movement.
    pub async fn issue(
        &self,
        sku: &str,
        location: Option<&str>,
        quantity: i64,
        reference: Option<&str>,
    ) -> StockResult<StockLevel> {
        positive(quantity)?;

        let item = self.find_item(sku).await?;
        let location = self.location(location)?;
        let reference = normalize_reference(reference);

        let outcome = db::transaction(async |_| -> laravel::Result<StockLevel> {
            let mut level = locked_level(item.id, &location).await?;

            take(&level, &item.sku, &location, quantity)?;

            update!(level { quantity -= quantity }).await?;

            create!(StockMovement {
                item_id: item.id,
                location: location.clone(),
                kind: MovementKind::Issue,
                quantity: -quantity,
                reason: None,
                reference,
            })
            .await?;

            Ok(level)
        })
        .await;

        unpack(outcome)
    }

    /// Correct a level by `delta`, positive or negative, without dropping below
    /// the reserved count.
    pub async fn adjust(
        &self,
        sku: &str,
        location: Option<&str>,
        delta: i64,
        reason: Option<&str>,
    ) -> StockResult<StockLevel> {
        if delta == 0 {
            return Err(StockError::InvalidQuantity(delta));
        }

        let item = self.find_item(sku).await?;
        let location = self.location(location)?;
        let reason = normalize_reference(reason);

        let outcome = db::transaction(async |_| -> laravel::Result<StockLevel> {
            let mut level = locked_level(item.id, &location).await?;

            if level.quantity + delta < level.reserved {
                return Err(StockError::ReservedStock(item.sku.clone(), location.clone(), level.reserved).into());
            }

            update!(level { quantity += delta }).await?;

            create!(StockMovement {
                item_id: item.id,
                location: location.clone(),
                kind: MovementKind::Adjust,
                quantity: delta,
                reason,
                reference: None,
            })
            .await?;

            Ok(level)
        })
        .await;

        unpack(outcome)
    }

    /// Move stock between two locations of the same item.
    pub async fn transfer(
        &self,
        sku: &str,
        from: &str,
        to: &str,
        quantity: i64,
        reference: Option<&str>,
    ) -> StockResult<StockLevel> {
        positive(quantity)?;

        let item = self.find_item(sku).await?;
        let from = normalize_location(from)?;
        let to = normalize_location(to)?;

        if from == to {
            return Err(StockError::SameLocation(from));
        }

        let reference = normalize_reference(reference);

        let outcome = db::transaction(async |_| -> laravel::Result<StockLevel> {
            let (mut from_level, mut to_level) = locked_pair(item.id, &from, &to).await?;

            take(&from_level, &item.sku, &from, quantity)?;

            update!(from_level { quantity -= quantity }).await?;
            update!(to_level { quantity += quantity }).await?;

            create!(StockMovement {
                item_id: item.id,
                location: from.clone(),
                kind: MovementKind::TransferOut,
                quantity: -quantity,
                reason: None,
                reference: reference.clone(),
            })
            .await?;

            create!(StockMovement {
                item_id: item.id,
                location: to.clone(),
                kind: MovementKind::TransferIn,
                quantity,
                reason: None,
                reference,
            })
            .await?;

            Ok(to_level)
        })
        .await;

        unpack(outcome)
    }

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

    /// The level for an item at a location.
    pub async fn level(&self, sku: &str, location: Option<&str>) -> StockResult<StockLevel> {
        let item = self.find_item(sku).await?;
        let location = self.location(location)?;

        StockLevel::query()
            .filter(StockLevel::item_id.eq(item.id))
            .filter(StockLevel::location.eq(location.as_str()))
            .first()
            .await?
            .ok_or(StockError::LevelNotFound(item.id, location))
    }

    /// Every level of an item, ordered by location.
    pub async fn levels(&self, sku: &str) -> StockResult<Vec<StockLevel>> {
        let item = self.find_item(sku).await?;

        Ok(StockLevel::query()
            .filter(StockLevel::item_id.eq(item.id))
            .order_by(StockLevel::location)
            .get()
            .await?)
    }

    /// The units a new reservation may take, or zero when the item has no level
    /// at the location yet.
    pub async fn available(&self, sku: &str, location: Option<&str>) -> StockResult<i64> {
        let item = self.find_item(sku).await?;
        let location = self.location(location)?;

        let level = StockLevel::query()
            .filter(StockLevel::item_id.eq(item.id))
            .filter(StockLevel::location.eq(location.as_str()))
            .first()
            .await?;

        Ok(level.map_or(0, |level| level.available()))
    }

    /// The most recent movements for an item, newest first. `limit` is clamped
    /// to 1–100.
    pub async fn movements(&self, sku: &str, limit: i64) -> StockResult<Vec<StockMovement>> {
        let item = self.find_item(sku).await?;
        let limit = u64::try_from(limit.clamp(1, 100)).unwrap_or(100);

        Ok(StockMovement::query()
            .filter(StockMovement::item_id.eq(item.id))
            .order_by(StockMovement::created_at.desc())
            .limit(limit)
            .get()
            .await?)
    }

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

    fn location(&self, location: Option<&str>) -> StockResult<String> {
        normalize_location(location.unwrap_or(&self.default_location))
    }

    fn expires_at(&self, ttl: Option<Span>) -> Timestamp {
        let span = ttl.unwrap_or_else(|| self.reservation_ttl_minutes.minutes());

        now().plus(span).timestamp()
    }

    fn has_expired(&self, reservation: &StockReservation) -> bool {
        reservation
            .expires_at
            .is_some_and(|expires_at| expires_at <= now().timestamp())
    }
}

/// What a commit did to the reservation it locked.
enum CommitOutcome {
    /// The hold left the level.
    Committed(StockReservation),
    /// The hold had expired, so it was freed instead.
    Expired(StockReservation),
}

/// Reject a zero or negative quantity.
fn positive(quantity: i64) -> StockResult<()> {
    if quantity <= 0 {
        return Err(StockError::InvalidQuantity(quantity));
    }

    Ok(())
}

/// Reject a take that the level cannot cover.
fn take(level: &StockLevel, sku: &str, location: &str, quantity: i64) -> StockResult<()> {
    if level.available() < quantity {
        return Err(StockError::InsufficientStock(
            sku.to_owned(),
            location.to_owned(),
            quantity,
            level.available(),
        ));
    }

    Ok(())
}

/// Mark a reservation expired and free its units.
async fn expire_locked(mut reservation: StockReservation) -> laravel::Result<StockReservation> {
    let mut level = locked_level(reservation.item_id, &reservation.location).await?;
    let freed = reservation.quantity.min(level.reserved);

    update!(level { reserved -= freed }).await?;
    update!(reservation {
        status: ReservationStatus::Expired
    })
    .await?;

    Ok(reservation)
}

fn closed(reservation: &StockReservation) -> StockError {
    StockError::ReservationClosed(reservation.id, status_label(reservation.status))
}

fn status_label(status: ReservationStatus) -> &'static str {
    match status {
        ReservationStatus::Held => "held",
        ReservationStatus::Committed => "committed",
        ReservationStatus::Released => "released",
        ReservationStatus::Expired => "expired",
    }
}

/// Find or create a level row.
async fn ensure_level(item_id: i64, location: &str) -> laravel::Result<StockLevel> {
    StockLevel::first_or_create(
        StockLevel::item_id.eq(item_id) & StockLevel::location.eq(location),
        create!(StockLevel {
            quantity: 0,
            reserved: 0,
            ..
        }),
    )
    .await
}

/// Lock one level row by its key.
async fn lock_level(id: i64) -> laravel::Result<Option<StockLevel>> {
    StockLevel::query()
        .filter(StockLevel::id.eq(id))
        .lock_for_update()
        .first()
        .await
}

/// Find or create a level and lock its row.
async fn locked_level(item_id: i64, location: &str) -> laravel::Result<StockLevel> {
    let level = ensure_level(item_id, location).await?;

    lock_level(level.id)
        .await?
        .ok_or_else(|| StockError::LevelNotFound(item_id, location.to_owned()).into())
}

/// Find or create two levels and lock them in key order, so two transfers in
/// opposite directions cannot deadlock.
async fn locked_pair(item_id: i64, from: &str, to: &str) -> laravel::Result<(StockLevel, StockLevel)> {
    let left = ensure_level(item_id, from).await?;
    let right = ensure_level(item_id, to).await?;

    let (low, high) = if left.id <= right.id {
        (left.id, right.id)
    } else {
        (right.id, left.id)
    };

    let low = lock_level(low)
        .await?
        .ok_or_else(|| StockError::LevelNotFound(item_id, from.to_owned()))?;

    let high = lock_level(high)
        .await?
        .ok_or_else(|| StockError::LevelNotFound(item_id, to.to_owned()))?;

    Ok(if low.location == from { (low, high) } else { (high, low) })
}

async fn locked_reservation(id: i64) -> laravel::Result<StockReservation> {
    StockReservation::query()
        .filter(StockReservation::id.eq(id))
        .lock_for_update()
        .first()
        .await?
        .ok_or_else(|| StockError::ReservationNotFound(id).into())
}

fn unpack<T>(outcome: laravel::Result<T>) -> StockResult<T> {
    outcome.map_err(|error| match error.downcast_ref::<StockError>() {
        Some(error) => error.clone(),
        None => StockError::Database(error),
    })
}

#[singleton]
async fn inventory(config: Section<KarungConfig>) -> laravel::Result<Inventory> {
    Ok(Inventory::new(
        config.default_location.clone(),
        config.reservation_ttl_minutes,
    ))
}
