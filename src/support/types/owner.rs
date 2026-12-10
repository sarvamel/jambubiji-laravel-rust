use crate::error::{StockError, StockResult};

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
