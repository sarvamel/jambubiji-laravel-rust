use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Why a stock movement happened.
///
/// Only movements change a level's quantity. Holds and releases change the
/// reserved count on the level, so they are recorded on the reservation instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MovementKind {
    /// Stock arrived.
    Receive,
    /// Stock left without being reserved first.
    Issue,
    /// A manual correction, positive or negative.
    Adjust,
    /// Stock arrived at a location from another one.
    TransferIn,
    /// Stock left a location for another one.
    TransferOut,
    /// A reservation was committed and the stock left.
    Commit,
}

/// One change to a level's quantity, kept for auditing.
#[model(table = "karung_movements")]
pub struct StockMovement {
    /// The primary key.
    pub id: i64,
    /// The item that moved.
    pub item_id: i64,
    /// The location the movement happened at.
    pub location: String,
    /// Why the quantity changed.
    pub kind: MovementKind,
    /// The signed change: positive for stock in, negative for stock out.
    pub quantity: i64,
    /// A free-form note.
    pub reason: Option<String>,
    /// An external reference, such as an order number.
    pub reference: Option<String>,
    /// When the movement happened.
    pub created_at: Timestamp,
}
