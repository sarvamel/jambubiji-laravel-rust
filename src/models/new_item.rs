use crate::error::{StockError, StockResult};
use crate::support::normalize_sku;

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
