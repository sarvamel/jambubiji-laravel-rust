use laravel::model::model;
use laravel::time::Timestamp;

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

impl StockLevel {
    /// The units a new reservation may take: quantity minus reserved.
    pub fn available(&self) -> i64 {
        (self.quantity - self.reserved).max(0)
    }
}
