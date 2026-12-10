//! Small pure functions shared across the package.

mod label;
mod normalize;

pub(crate) use label::{kind_label, status_label};
pub(crate) use normalize::{normalize_location, normalize_reference, normalize_sku};
