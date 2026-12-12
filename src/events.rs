//! Ledger events dispatched after the write commits.

use laravel::event::Event;

/// A movement changed a balance.
#[derive(Clone, Debug, Event)]
pub struct LedgerEntryPosted {
    /// The movement written by the change.
    pub movement_id: i64,
    /// The opaque item key.
    pub item: String,
    /// The opaque location key.
    pub location: String,
    /// The signed quantity that was applied.
    pub quantity: i64,
}
