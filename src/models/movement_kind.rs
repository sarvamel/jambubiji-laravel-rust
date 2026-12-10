use laravel::Enum;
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
