//! Stock levels, movements, and reservations for
//! [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! `KarungServiceProvider` registers the package's configuration, migrations,
//! the [`Inventory`] service, and its console commands. Register it in your
//! application:
//!
//! ```no_run
//! use laravel::Application;
//! use karung_laravel::KarungServiceProvider;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(KarungServiceProvider);
//!     })
//!     .create();
//! ```
//!
//! Reserve stock at checkout, then commit the hold once payment clears. The
//! engine locks the level row, checks availability, and records the movement in
//! one transaction:
//!
//! ```no_run
//! use laravel::container::Inject;
//! use karung_laravel::{Inventory, NewItem, Owner};
//!
//! async fn checkout(inventory: Inject<Inventory>) -> laravel::Result<String> {
//!     inventory
//!         .add_item(NewItem::new("TEA-01", "Black tea").unit("box"))
//!         .await?;
//!     inventory.receive("TEA-01", None, 10, None).await?;
//!
//!     let order = Owner::new("order", 42);
//!     let hold = inventory.reserve("TEA-01", None, 2, &order, None).await?;
//!     inventory.commit(hold.id).await?;
//!
//!     Ok(format!("Order {} took 2 boxes", order.id))
//! }
//! ```
//!
//! [`StockError`] carries an HTTP status, so a handler can return it with `?`
//! and let Laravel render the response.
//!
//! See `docs/` for configuration, the engine API, and the console commands.

mod config;
mod console;
mod error;
mod models;
mod provider;
mod services;
mod support;

pub use config::KarungConfig;
pub use error::{StockError, StockResult};
pub use models::{MovementKind, ReservationStatus, StockItem, StockLevel, StockMovement, StockReservation};
pub use provider::KarungServiceProvider;
pub use services::inventory::Inventory;
pub use support::{NewItem, Owner};
