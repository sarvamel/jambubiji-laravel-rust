# Installation

## In an application

Add the crate and register the provider:

```toml
[dependencies]
pisangkempes-laravel = "0.1"
```

```rust
use laravel::Application;
use pisangkempes_laravel::PisangkempesServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(PisangkempesServiceProvider);
    })
    .create();
```

Run the application's migrations:

```sh
laravel migrate
```

The provider registers the package's migration directory and the `Ledger` singleton. It registers
nothing else: no configuration section, no console commands, and no scheduled task. A wrapper package
owns those.

The package creates three prefixed tables:

- `pisangkempes_balances`: one row per opaque item and location.
- `pisangkempes_claims`: capacity held on `[starts_at, ends_at)`.
- `pisangkempes_movements`: the append-only movement log.

The package does not select a database driver. The application enables the driver it uses on its own
`laravel-rust` dependency, such as `database-postgres` or `database-sqlite`.

## Relationship to `karung-laravel`

This crate is a new package, not a version of `karung-laravel`. The kernel was developed as
`karung-laravel` 0.2.0, but 0.2.0 was never published; the first public release of this code is
`pisangkempes-laravel` 0.1.0. The old `karung-laravel` 0.1.0 inventory engine stays on crates.io as
a separate package and is not migrated.

A project that used the old engine should either start from an empty database or move its data in an
explicit, reviewed migration: import each old level as a balance, each old movement as a movement,
and decide which reservations become claims or are dropped.

The old `Inventory` type, `StockError`, commands, and `KARUNG_*` environment variables do not exist
in this crate. Use the `Ledger` operations in [Usage](usage.md), and map `LedgerError` in the
wrapper.

## While developing the package

Use a path dependency from an application:

```toml
[dependencies]
pisangkempes-laravel = { path = "../pisangkempes-laravel-rust" }
```

To test a local checkout against an application that already depends on the registry version, use a
temporary patch:

```toml
[patch.crates-io]
pisangkempes-laravel = { path = "../pisangkempes-laravel-rust" }
```

Do not commit the patch unless the application is intentionally tracking the local checkout.

## Requirements

- Rust 1.99 or newer.
- A database. The package tests default to SQLite in memory; the playground and the PostgreSQL/MySQL
  recipes need Docker.
- A `laravel-rust` version that provides `db::Transaction`, `lock_for_update`, `first_or_create`, and
  `#[singleton]`. The crate targets `laravel-rust = "0.3"`.
