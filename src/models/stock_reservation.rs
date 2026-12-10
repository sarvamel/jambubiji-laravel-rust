use laravel::model::model;
use laravel::time::Timestamp;

use super::ReservationStatus;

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
