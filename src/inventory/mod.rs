//! The inventory engine: stock levels, movements, and reservations.

mod add_item;
mod adjust;
mod available;
mod closed;
mod commit;
mod ensure_level;
mod expire;
mod expire_locked;
mod expires_at;
mod find_item;
mod has_expired;
mod issue;
mod level;
mod levels;
mod location;
mod lock_level;
mod locked_level;
mod locked_pair;
mod locked_reservation;
mod movements;
mod open_reservations;
mod positive;
mod prelude;
mod receive;
mod release;
mod reservations;
mod reserve;
mod take;
mod transfer;
mod unpack;

use laravel::config::Section;
use laravel::container::singleton;

use crate::config::KarungConfig;

/// Tracks stock levels, records movements, and holds stock for callers.
///
/// Resolve the engine from the container (`Inject<Inventory>`) or build one
/// with [`Inventory::new`]. The service provider registers a singleton that
/// reads `KARUNG_DEFAULT_LOCATION` and `KARUNG_RESERVATION_TTL_MINUTES`.
#[derive(Clone, Debug)]
pub struct Inventory {
    default_location: String,
    reservation_ttl_minutes: i64,
}

impl Inventory {
    /// Build an engine. `default_location` is used when an operation passes no
    /// location, and `reservation_ttl_minutes` is the default hold time.
    pub fn new(default_location: impl Into<String>, reservation_ttl_minutes: i64) -> Self {
        Self {
            default_location: default_location.into().trim().to_owned(),
            reservation_ttl_minutes,
        }
    }
}

#[singleton]
async fn inventory(config: Section<KarungConfig>) -> laravel::Result<Inventory> {
    Ok(Inventory::new(
        config.default_location.clone(),
        config.reservation_ttl_minutes,
    ))
}
