use crate::error::{StockError, StockResult};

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
