use super::prelude::*;

/// Reject a take that the level cannot cover.
pub(crate) fn take(level: &StockLevel, sku: &str, location: &str, quantity: i64) -> StockResult<()> {
    if level.available() < quantity {
        return Err(StockError::InsufficientStock(
            sku.to_owned(),
            location.to_owned(),
            quantity,
            level.available(),
        ));
    }

    Ok(())
}
