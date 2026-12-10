use laravel::model::model;
use laravel::time::Timestamp;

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
