use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Where a claim stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ClaimStatus {
    /// The claim still holds its open units.
    Held,
    /// The claim has been consumed in full.
    Consumed,
    /// The claim was released before all its units were consumed.
    Released,
}

impl ClaimStatus {
    /// The name stored in the `status` column.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Held => "held",
            Self::Consumed => "consumed",
            Self::Released => "released",
        }
    }
}

/// A capacity hold on an interval of time.
///
/// A claim does not change a balance. It promises that up to `quantity` units
/// are spoken for on `[starts_at, ends_at)`. `consumed` records how many of
/// those units have already left the balance.
#[model(table = "karung_claims")]
pub struct Claim {
    /// The primary key.
    pub id: i64,
    /// The opaque item key.
    pub item: String,
    /// The opaque location key.
    pub location: String,
    /// The number of units the claim holds before any consumption.
    pub quantity: i64,
    /// How many units the claim has already consumed.
    #[default]
    pub consumed: i64,
    /// The first moment the claim holds capacity.
    pub starts_at: Timestamp,
    /// The moment the claim stops holding capacity.
    pub ends_at: Timestamp,
    /// Where the claim stands.
    pub status: ClaimStatus,
    /// The opaque owner key, such as `order:42` or `booking:01J...`.
    pub owner: String,
    /// An external reference, such as a contract number.
    pub reference: Option<String>,
    /// The key that makes a retried claim idempotent.
    pub idempotency_key: Option<String>,
    /// When the claim was created.
    pub created_at: Timestamp,
    /// When the claim was last updated.
    pub updated_at: Timestamp,
}

impl Claim {
    /// The units the claim still holds: `quantity - consumed`, never below zero.
    pub fn open(&self) -> i64 {
        (self.quantity - self.consumed).max(0)
    }
}
