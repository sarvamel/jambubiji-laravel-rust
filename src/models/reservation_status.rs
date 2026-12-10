use laravel::Enum;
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
