use super::prelude::*;

impl Inventory {
    pub(crate) fn location(&self, location: Option<&str>) -> StockResult<String> {
        normalize_location(location.unwrap_or(&self.default_location))
    }
}
