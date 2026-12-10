//! Items, levels, movements, and reservations.

use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::error::{StockError, StockResult};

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

/// A product or part that the package tracks.
#[model(table = "karung_items")]
pub struct StockItem {
    /// The primary key.
    pub id: i64,
    /// The stock keeping unit, trimmed and upper-cased.
    pub sku: String,
    /// A human-readable name.
    pub name: String,
    /// The unit stock is counted in, such as `piece` or `box`.
    #[default]
    pub unit: String,
    /// Warn when a level's quantity drops to this number. `None` disables the warning.
    pub low_stock_threshold: Option<i64>,
    /// When the item was created.
    pub created_at: Timestamp,
    /// When the item was last updated.
    pub updated_at: Timestamp,
}

/// How much of one item sits at one location.
///
/// `quantity` is what is on hand and `reserved` is the part of it that held
/// reservations claim. The difference is what a new reservation may take.
#[model(table = "karung_levels")]
pub struct StockLevel {
    /// The primary key.
    pub id: i64,
    /// The item the level belongs to.
    pub item_id: i64,
    /// The place the stock sits, such as `main` or `warehouse-b`, trimmed and
    /// lower-cased.
    pub location: String,
    /// The number of units on hand.
    #[default]
    pub quantity: i64,
    /// The number of units held by reservations.
    #[default]
    pub reserved: i64,
    /// When the level was created.
    pub created_at: Timestamp,
    /// When the level was last updated.
    pub updated_at: Timestamp,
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

impl StockLevel {
    /// The units a new reservation may take: quantity minus reserved.
    pub fn available(&self) -> i64 {
        (self.quantity - self.reserved).max(0)
    }
}

/// The record that holds stock, used to look a reservation up later.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Owner {
    /// The kind of record, such as `order`. Trimmed and lower-cased on use.
    pub class: String,
    /// The record's key.
    pub id: i64,
}

impl Owner {
    /// Build an owner from a class name and a key.
    pub fn new(class: impl Into<String>, id: i64) -> Self {
        Self {
            class: class.into(),
            id,
        }
    }

    pub(crate) fn validate(&self) -> StockResult<()> {
        if self.class.trim().is_empty() || self.class.len() > 255 {
            return Err(StockError::InvalidOwner);
        }

        if self.id < 0 {
            return Err(StockError::InvalidOwner);
        }

        Ok(())
    }

    pub(crate) fn normalized_class(&self) -> String {
        self.class.trim().to_lowercase()
    }
}

/// The values needed to create an item.
#[derive(Clone, Debug)]
pub struct NewItem {
    /// The stock keeping unit.
    pub sku: String,
    /// A human-readable name.
    pub name: String,
    /// The unit stock is counted in.
    pub unit: String,
    /// Warn when a level's quantity drops to this number.
    pub low_stock_threshold: Option<i64>,
}

impl NewItem {
    /// An item counted in `unit`.
    pub fn new(sku: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            sku: sku.into(),
            name: name.into(),
            unit: String::from("unit"),
            low_stock_threshold: None,
        }
    }

    /// Set the unit stock is counted in, such as `box` or `kg`.
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }

    /// Warn when a level's quantity drops to `threshold`.
    pub fn low_stock_threshold(mut self, threshold: i64) -> Self {
        self.low_stock_threshold = Some(threshold);
        self
    }

    pub(crate) fn validate(&self) -> StockResult<()> {
        normalize_sku(&self.sku)?;

        let unit = self.unit.trim();

        if unit.is_empty() || unit.len() > 64 {
            return Err(StockError::InvalidUnit);
        }

        if self.name.trim().is_empty() || self.name.len() > 255 {
            return Err(StockError::InvalidName);
        }

        if let Some(threshold) = self.low_stock_threshold
            && threshold < 0
        {
            return Err(StockError::NegativeThreshold(threshold));
        }

        Ok(())
    }

    pub(crate) fn normalized_sku(&self) -> StockResult<String> {
        normalize_sku(&self.sku)
    }

    pub(crate) fn normalized_unit(&self) -> String {
        self.unit.trim().to_owned()
    }
}

/// Trim a SKU, upper-case it, and reject it when it cannot identify an item.
///
/// Upper-casing keeps lookups portable: MySQL's default collation compares
/// case-insensitively, while SQLite and PostgreSQL compare bytes.
pub(crate) fn normalize_sku(sku: &str) -> StockResult<String> {
    let sku = sku.trim();

    if sku.is_empty() || sku.len() > 128 {
        return Err(StockError::InvalidSku);
    }

    Ok(sku.to_uppercase())
}

/// Trim a location, lower-case it, and reject it when it cannot identify a
/// shelf. Lower-casing gives the same portable uniqueness as SKUs.
pub(crate) fn normalize_location(location: &str) -> StockResult<String> {
    let location = location.trim();

    if location.is_empty() || location.len() > 64 {
        return Err(StockError::InvalidLocation);
    }

    Ok(location.to_lowercase())
}

/// Trim a reference and turn an empty one into `None`.
pub(crate) fn normalize_reference(reference: Option<&str>) -> Option<String> {
    reference
        .map(str::trim)
        .filter(|reference| !reference.is_empty())
        .map(str::to_owned)
}
