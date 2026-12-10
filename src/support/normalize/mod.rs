//! Pure normalization for values that must compare portably across databases.

mod normalize_location;
mod normalize_reference;
mod normalize_sku;

pub(crate) use normalize_location::normalize_location;
pub(crate) use normalize_reference::normalize_reference;
pub(crate) use normalize_sku::normalize_sku;
