# Installation

## In an application

Add the crate and register the provider:

```toml
[dependencies]
karung-laravel = "0.1"
```

```rust
use laravel::Application;
use karung_laravel::KarungServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(KarungServiceProvider);
    })
    .create();
```

Run the application's migrations:

```sh
laravel migrate
```

The provider registers the package's migration directory, the `Inventory` singleton, the console
commands, and the every-five-minutes expiry task. The package creates four prefixed tables:
`karung_items`, `karung_levels`, `karung_movements`, and `karung_reservations`.

The package does not select a database driver. The application enables the driver it uses on its own
`laravel-rust` dependency, such as `database-postgres` or `database-sqlite`.

## Configuration

| Variable | Default | Purpose |
| --- | --- | --- |
| `KARUNG_DEFAULT_LOCATION` | `main` | Location used when a call passes none |
| `KARUNG_RESERVATION_TTL_MINUTES` | `30` | Default hold time in minutes |

Set them in the application environment, or override the section:

```rust
config.section_mut::<KarungConfig>().default_location = "warehouse-a".into();
```

## While developing the package

Use a path dependency from an application:

```toml
[dependencies]
karung-laravel = { path = "../karung-laravel-rust" }
```

To test a local checkout against an application that already depends on the registry version, use a
temporary patch:

```toml
[patch.crates-io]
karung-laravel = { path = "../karung-laravel-rust" }
```

Do not commit the patch unless the application is intentionally tracking the local checkout.

## Requirements

- Rust 1.99 or newer.
- A database. The package tests default to SQLite in memory; the playground and the PostgreSQL/MySQL
  recipes need Docker.
- A `laravel-rust` version that provides `db::Transaction`, `lock_for_update`, `first_or_create`,
  `#[singleton]`, and `#[command]` discovery. The crate targets `laravel-rust = "0.3"`.
