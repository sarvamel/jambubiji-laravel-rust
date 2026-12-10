use super::prelude::*;

impl Inventory {
    /// The location operations use when the caller names none.
    pub fn default_location(&self) -> &str {
        &self.default_location
    }
}
