//! A low-level quantity ledger for
//! [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! `jambubiji` is a kernel, not an inventory application. It stores a balance per
//! opaque item and location, an append-only movement per change, and a claim
//! that holds capacity on a time interval. It never sees a SKU, a lot, a
//! supplier, a booking, or an HTTP status. A warehouse, rental, or cafe package
//! wraps the ledger and gives those words meaning.
//!
//! Writes return the records they created, including movement IDs, and claim
//! reads expose a filtered, paged view. Both exist so a wrapper can link its own
//! documents to the ledger without duplicating the log.
//!
//! `JambubijiServiceProvider` registers the package's migrations and the [`Ledger`]
//! service:
//!
//! ```no_run
//! use laravel::Application;
//! use jambubiji_laravel::JambubijiServiceProvider;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(JambubijiServiceProvider);
//!     })
//!     .create();
//! ```
//!
//! Apply a change, then hold capacity:
//!
//! ```no_run
//! use laravel::container::Inject;
//! use jambubiji_laravel::{ApplyStock, ClaimStock, Ledger};
//! use laravel::now;
//! use laravel::prelude::{Dates, ToSpan};
//!
//! async fn checkout(ledger: Inject<Ledger>) -> Result<(), jambubiji_laravel::LedgerError> {
//!     ledger
//!         .apply(ApplyStock::new("sku:TEA-01", "main", 10, "receive"))
//!         .await?;
//!
//!     let starts_at = now().timestamp();
//!     let ends_at = now().plus(30.minutes()).timestamp();
//!
//!     ledger
//!         .claim(ClaimStock::new(
//!             "sku:TEA-01",
//!             "main",
//!             2,
//!             starts_at,
//!             ends_at,
//!             "order:42",
//!         ))
//!         .await?;
//!
//!     Ok(())
//! }
//! ```
//!
//! [`LedgerError`] has no HTTP status, because the kernel cannot know how a
//! wrapper should answer. See `docs/` for the contract and the wrapper examples.

mod error;
mod events;
mod integration;
mod models;
mod provider;
mod services;
mod support;

pub use error::{LedgerError, LedgerResult};
pub use events::LedgerEntryPosted;
pub use integration::{
    HasLedgerAccount, LEDGER_ACCOUNT_TABLE, LEDGER_OWNER_COLUMN, LEDGER_OWNER_MAX_BYTES, LedgerOwner,
    ledger_owner_column,
};
pub use models::{Balance, Claim, ClaimStatus, Movement};
pub use provider::JambubijiServiceProvider;
pub use services::ledger::Ledger;
pub use support::{
    ApplyResult, ApplyStock, ClaimQuery, ClaimStock, ConsumeClaim, ConsumeResult, MovementQuery, ReleaseClaim,
    TransferResult, TransferStock,
};
