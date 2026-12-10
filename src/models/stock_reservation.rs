use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Where a reservation stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReservationStatus {
    /// The stock is held and still counts against availability.
    Held,
    /// The stock left the level.
    Committed,
    /// The hold was dropped and the stock is available again.
    Released,
    /// The hold passed its expiry and was dropped by the pruner.
    Expired,
}

/// A time-limited hold on stock.
#[model(table = "karung_reservations")]
pub struct StockReservation {
    /// The primary key.
    pub id: i64,
    /// The item that is held.
    pub item_id: i64,
    /// The location the hold applies to.
    pub location: String,
    /// The number of units held.
    pub quantity: i64,
    /// The kind of record that holds the stock, such as `order`, trimmed and
    /// lower-cased.
    pub owner_type: String,
    /// The key of the record that holds the stock.
    pub owner_id: i64,
    /// Where the reservation stands.
    pub status: ReservationStatus,
    /// When the hold stops counting, if it ever does.
    pub expires_at: Option<Timestamp>,
    /// When the reservation was created.
    pub created_at: Timestamp,
    /// When the reservation was last updated.
    pub updated_at: Timestamp,
}
