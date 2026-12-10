use crate::error::{StockError, StockResult};

/// Trim a location, lower-case it, and reject it when it cannot identify a
/// shelf. Lower-casing gives the same portable uniqueness as SKUs.
pub(crate) fn normalize_location(location: &str) -> StockResult<String> {
    let location = location.trim();

    if location.is_empty() || location.len() > 64 {
        return Err(StockError::InvalidLocation);
    }

    Ok(location.to_lowercase())
}
