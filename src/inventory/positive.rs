use super::prelude::*;

/// Reject a zero or negative quantity.
pub(crate) fn positive(quantity: i64) -> StockResult<()> {
    if quantity <= 0 {
        return Err(StockError::InvalidQuantity(quantity));
    }

    Ok(())
}
