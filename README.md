# karung-laravel

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-lockup-dark.svg">
    <img src="assets/logo-lockup.svg" alt="karung" width="420">
  </picture>
</p>

Stock levels, movements, and reservations for [Laravel for Rust](https://crates.io/crates/laravel-rust).
It keeps one level per item and location, an append-only movement ledger, and time-limited holds, so
a checkout can take stock without two orders claiming the same units.

`karung` is the Indonesian word for a sack. The package is backend-only: routes, views, and UI belong
in the application.

## Install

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

Run `laravel migrate`. The package creates `karung_items`, `karung_levels`, `karung_movements`, and
`karung_reservations`.

The package does not choose a database driver. Enable the driver you use on your own `laravel-rust`
dependency, such as `database-postgres` or `database-sqlite`.

## Quick start

```rust
use laravel::container::Inject;
use karung_laravel::{Inventory, NewItem, Owner};

async fn checkout(inventory: Inject<Inventory>) -> laravel::Result<String> {
    inventory
        .add_item(NewItem::new("TEA-01", "Black tea").unit("box"))
        .await?;
    inventory.receive("TEA-01", None, 10, None).await?;

    let order = Owner::new("order", 42);
    let hold = inventory.reserve("TEA-01", None, 2, &order, None).await?;

    // Take payment, then turn the hold into a real issue of stock.
    inventory.commit(hold.id).await?;

    Ok(format!("Order {} took 2 boxes", order.id))
}
```

`reserve` locks the level row, checks availability, and increments the reserved count in one
transaction, so two concurrent checkouts cannot both take the last unit. `commit` takes the units out
of the level and records the movement. If payment never clears, `release` frees the hold, and the
scheduled `karung:expire` command frees holds whose time passed.

`Inventory` returns [`StockError`], which carries the HTTP status Laravel needs, so a handler can
return it with `?`.

## Operations

| Method | Effect |
| --- | --- |
| `add_item(NewItem)` | Register a SKU |
| `find_item(sku)` | Load an item |
| `receive(sku, location, quantity, reference)` | Add stock and record a movement |
| `issue(sku, location, quantity, reference)` | Remove unreserved stock and record a movement |
| `adjust(sku, location, delta, reason)` | Correct a level without eating reserved stock |
| `transfer(sku, from, to, quantity, reference)` | Move stock between two locations |
| `reserve(sku, location, quantity, owner, ttl)` | Hold stock |
| `release(id)` | Drop a hold and free its stock |
| `commit(id)` | Take a hold out of stock |
| `expire()` | Free every hold whose time passed |
| `level(sku, location)` / `levels(sku)` | Read levels |
| `available(sku, location)` | Units a new hold may take |
| `movements(sku, limit)` | Recent movements, newest first |
| `reservations(owner)` / `open_reservations(sku)` | Holds by owner or item |

`location` parameters are `Option<&str>`; `None` uses `KARUNG_DEFAULT_LOCATION`. `ttl` is an
`Option<Span>`; `None` uses `KARUNG_RESERVATION_TTL_MINUTES`. A zero or negative quantity is rejected;
`adjust` takes a signed delta and rejects zero. SKUs are upper-cased and locations are lower-cased,
so lookups do not depend on the case the caller uses.

## Commands

```sh
laravel karung:item:create TEA-01 "Black tea" --unit box --low-stock 5
laravel karung:receive TEA-01 10 --reference PO-1
laravel karung:issue TEA-01 2
laravel karung:adjust TEA-01 -1 --reason "damaged"
laravel karung:transfer TEA-01 3 --from main --to shop
laravel karung:reserve TEA-01 2 --owner-id 42 --ttl-minutes 60
laravel karung:release 1
laravel karung:commit 1
laravel karung:stock --low
laravel karung:show TEA-01
laravel karung:expire
```

The provider schedules `karung:expire` every five minutes.

## Configuration

| Variable | Default | Purpose |
| --- | --- | --- |
| `KARUNG_DEFAULT_LOCATION` | `main` | Location used when a call passes none |
| `KARUNG_RESERVATION_TTL_MINUTES` | `30` | Default hold time |

## Tests

```sh
cargo test -p karung-laravel --all-targets --features sqlite
cargo test -p karung-laravel --doc --features sqlite
cargo test -p playground
```

With Docker available, `just test-pg` and `just test-mysql` run the same suite against PostgreSQL and
MySQL.

## Documentation

- [Introduction](docs/introduction.md): the domain model and its invariants.
- [Architecture](docs/architecture.md): how `src/` is grouped and where new files go.
- [Usage](docs/usage.md): the engine in detail.
- [Installation](docs/installation.md): configuration and local development.
- [Brand](docs/brand.md): logo assets, DNA values, and usage rules.
- [Releasing](docs/releasing.md): how a version is verified and published.

## License

MIT. See [LICENSE.md](LICENSE.md).
