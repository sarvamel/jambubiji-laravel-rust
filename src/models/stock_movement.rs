use laravel::model::model;
use laravel::time::Timestamp;

use super::MovementKind;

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
