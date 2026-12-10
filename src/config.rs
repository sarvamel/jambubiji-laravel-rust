use laravel::config::Section;

/// Configuration for the package, read from `KARUNG_*` environment variables.
#[derive(Clone, Debug, Section)]
pub struct KarungConfig {
    /// The location stock operations use when the caller names none.
    #[env("KARUNG_DEFAULT_LOCATION", default = "main")]
    pub default_location: String,
    /// How long a reservation is held when the caller passes no expiry, in minutes.
    #[env("KARUNG_RESERVATION_TTL_MINUTES", default = 30)]
    pub reservation_ttl_minutes: i64,
}
