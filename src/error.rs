use laravel::errors::Status;
use laravel::time::Timestamp;

/// A `Result` whose error is [`StockError`].
pub type StockResult<T> = Result<T, StockError>;

/// Why a stock operation did not succeed.
///
/// The variants that describe an expected outcome carry an HTTP status, so a
/// handler can return the error with `?` and let Laravel render it.
#[derive(Clone, Debug, thiserror::Error, Status)]
pub enum StockError {
    /// The SKU was empty after trimming.
    #[error("A SKU can't be empty.")]
    #[status(422)]
    InvalidSku,

    /// The item name was empty.
    #[error("An item name can't be empty.")]
    #[status(422)]
    InvalidName,

    /// The unit was empty.
    #[error("A unit can't be empty.")]
    #[status(422)]
    InvalidUnit,

    /// A location was empty.
    #[error("A location can't be empty.")]
    #[status(422)]
    InvalidLocation,

    /// A quantity was zero or negative.
    #[error("A quantity must be positive, but it was {0}.")]
    #[status(422)]
    InvalidQuantity(i64),

    /// A low-stock threshold was negative.
    #[error("A low-stock threshold must be zero or more, but it was {0}.")]
    #[status(422)]
    NegativeThreshold(i64),

    /// The SKU already belongs to another item.
    #[error("Item `{0}` already exists.")]
    #[status(409)]
    AlreadyExists(String),

    /// No item has this SKU.
    #[error("Item `{0}` does not exist.")]
    #[status(404)]
    NotFound(String),

    /// An item has no level at this location.
    #[error("Item {0} has no level at `{1}`.")]
    #[status(404)]
    LevelNotFound(i64, String),

    /// The available stock is below what the operation needs.
    ///
    /// The fields are the SKU, the location, the number requested, and the
    /// number available.
    #[error("Item `{0}` at `{1}` has {3} available, but {2} were requested.")]
    #[status(409)]
    InsufficientStock(String, String, i64, i64),

    /// An adjustment would leave the level below its reserved count.
    #[error("Adjusting item `{0}` at `{1}` would drop it below {2} reserved units.")]
    #[status(409)]
    ReservedStock(String, String, i64),

    /// A transfer used the same location twice.
    #[error("A transfer needs two different locations, but both were `{0}`.")]
    #[status(422)]
    SameLocation(String),

    /// No reservation has this ID.
    #[error("Reservation {0} does not exist.")]
    #[status(404)]
    ReservationNotFound(i64),

    /// The reservation was already committed, released, or expired.
    #[error("Reservation {0} is {1}, not held.")]
    #[status(409)]
    ReservationClosed(i64, &'static str),

    /// The reservation's expiry passed before the caller committed it.
    #[error("Reservation {0} expired at {1}.")]
    #[status(422)]
    ReservationExpired(i64, Timestamp),

    /// The reservation holds more units than the level has reserved.
    #[error("Reservation {0} holds more units than its level has reserved.")]
    #[status(409)]
    ReservationMismatch(i64),

    /// The owner that holds a reservation was malformed.
    #[error("A reservation owner needs a non-empty class and a key of zero or more.")]
    #[status(422)]
    InvalidOwner,

    /// The database rejected the operation.
    #[error("The stock store failed: {0}")]
    #[status(500)]
    Database(laravel::Error),
}

impl From<laravel::Error> for StockError {
    fn from(error: laravel::Error) -> Self {
        Self::Database(error)
    }
}
