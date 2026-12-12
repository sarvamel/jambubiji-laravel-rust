//! The consumer integration surface for ledger accounts.
//!
//! A ledger account is the pair of an opaque item key and a location key. The
//! consumer stores the item key in its own row; the lookup service turns it
//! back into a [`Balance`](crate::Balance) at the location the consumer asks
//! for.

use laravel::db::schema::Blueprint;

/// The table that stores ledger balances.
pub const LEDGER_ACCOUNT_TABLE: &str = "jambubiji_balances";

/// The reference column a consumer adds for its ledger owner key.
pub const LEDGER_OWNER_COLUMN: &str = "ledger_owner";

/// The longest owner key the ledger accepts, in bytes.
pub const LEDGER_OWNER_MAX_BYTES: usize = 191;

/// A typed ledger owner: the opaque item key of an account.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LedgerOwner(String);

impl LedgerOwner {
    /// Wraps an opaque item key.
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// Returns the stored key.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<LedgerOwner> for String {
    fn from(owner: LedgerOwner) -> Self {
        owner.0
    }
}

impl From<String> for LedgerOwner {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

impl From<&str> for LedgerOwner {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

/// A consumer model that owns a ledger account.
pub trait HasLedgerAccount {
    /// The opaque item key the model owns, when one is set.
    fn ledger_owner(&self) -> Option<LedgerOwner>;
}

/// Adds the indexed nullable owner column to a consumer table.
pub fn ledger_owner_column(table: &mut Blueprint) {
    table.string(LEDGER_OWNER_COLUMN).length(191).nullable();
    table.index([LEDGER_OWNER_COLUMN]);
}
