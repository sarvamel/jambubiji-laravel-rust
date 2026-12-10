//! Small shared types and pure functions.

mod label;
mod normalize;
mod types;

pub(crate) use label::{kind_label, status_label};
pub(crate) use normalize::{normalize_location, normalize_reference, normalize_sku};
pub use types::{NewItem, Owner};
