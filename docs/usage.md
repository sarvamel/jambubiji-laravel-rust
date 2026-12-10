# Usage

`Inventory` is the entry point. Resolve it from the container in a handler or a command:

```rust
use laravel::container::Inject;
use karung_laravel::Inventory;

async fn stock(inventory: Inject<Inventory>) -> laravel::Result<String> {
    let available = inventory.available("TEA-01", None).await?;

    Ok(format!("{available} boxes available"))
}
```

Outside a container, build one with `Inventory::new("main", 30)`, where the arguments are the default
location and the default hold time in minutes.

## Items

```rust
use karung_laravel::{Inventory, NewItem};

let inventory = Inventory::new("main", 30);

inventory
    .add_item(NewItem::new("TEA-01", "Black tea").unit("box").low_stock_threshold(5))
    .await?;
```

`NewItem` validates before it reaches the database: a SKU is 1–128 characters after trimming, a name is
1–255, a unit is 1–64, and a threshold is zero or more. `add_item` rejects a duplicate SKU with
`StockError::AlreadyExists`, and the unique index covers the race between two inserts.

SKUs are upper-cased and locations are lower-cased before they are stored or compared, so `tea-01`
and `TEA-01` are the same item on every database. MySQL's default collation would otherwise decide
that for us, and it disagrees with SQLite and PostgreSQL.

## Receiving, issuing, and adjusting

```rust
inventory.receive("TEA-01", None, 10, Some("PO-1")).await?;
inventory.issue("TEA-01", Some("shop"), 2, Some("ORDER-9")).await?;
inventory.adjust("TEA-01", None, -1, Some("damaged")).await?;
```

- `receive` adds stock and writes a `receive` movement.
- `issue` removes stock only when `available` covers it, and writes an `issue` movement.
- `adjust` applies a signed delta, refuses zero, and refuses to leave `quantity < reserved`. It writes
  an `adjust` movement with the delta it applied.

A zero or negative quantity is rejected with `StockError::InvalidQuantity`. A take that the level
cannot cover returns `StockError::InsufficientStock` with the requested and available numbers.

## Transfers

```rust
inventory.transfer("TEA-01", "main", "shop", 3, Some("TR-4")).await?;
```

A transfer locks both levels in key order, so two transfers in opposite directions cannot deadlock. It
checks the source's availability, writes a `transfer_out` movement at the source and a
`transfer_in` movement at the destination. Both locations must differ; `SameLocation` otherwise.

## Holds

Reserve stock when a checkout starts, then commit it when payment clears:

```rust
use karung_laravel::{Owner, ReservationStatus};

let order = Owner::new("order", 42);

let hold = inventory.reserve("TEA-01", None, 2, &order, None).await?;
assert_eq!(hold.status, ReservationStatus::Held);

// Payment failed, or the customer cancelled.
inventory.release(hold.id).await?;
```

or:

```rust
let hold = inventory.reserve("TEA-01", None, 2, &order, None).await?;

// Payment cleared.
inventory.commit(hold.id).await?;
```

`reserve` locks the level, checks availability, increments `reserved`, and writes the reservation in
one transaction. Pass `Some(15.minutes())` to override the engine's default hold time. The owner's
class is trimmed and lower-cased with the reservation.

`release` frees the hold and leaves the stock in place. `commit` takes the units out of `quantity` and
`reserved` and writes a `commit` movement. Both reject a reservation that is not `Held` with
`StockError::ReservationClosed`.

## Expiry

The provider schedules `karung:expire` every five minutes:

```rust
let expired = inventory.expire().await?;
```

`expire` frees every `Held` reservation whose `expires_at` passed and marks it `Expired`. Committing
or releasing an expired hold also frees it; `commit` then returns
`StockError::ReservationExpired`.

## Reading

```rust
let level = inventory.level("TEA-01", None).await?;
let all = inventory.levels("TEA-01").await?;             // ordered by location
let open = inventory.open_reservations("TEA-01").await?; // held, newest first
let mine = inventory.reservations(&order).await?;        // one owner, newest first
let recent = inventory.movements("TEA-01", 20).await?;   // newest first, limit 1–100
```

`StockLevel::available()` returns `quantity - reserved`. `available(sku, location)` returns zero when
the item has no level at that location yet.

## Errors

`StockError` derives `thiserror::Error` and `laravel::errors::Status`, so each expected failure carries
an HTTP status:

| Error | Status | When |
| --- | --- | --- |
| `InvalidSku`, `InvalidName`, `InvalidUnit`, `InvalidLocation` | 422 | A value cannot identify its record |
| `InvalidQuantity`, `NegativeThreshold` | 422 | A number is out of range |
| `AlreadyExists` | 409 | The SKU is taken |
| `NotFound`, `LevelNotFound` | 404 | The item or level is missing |
| `InsufficientStock`, `ReservedStock` | 409 | The level cannot cover the operation |
| `SameLocation` | 422 | A transfer names one location twice |
| `ReservationNotFound` | 404 | The reservation ID is unknown |
| `ReservationClosed`, `ReservationMismatch` | 409 | The hold is not usable |
| `ReservationExpired` | 422 | The hold's time passed |
| `InvalidOwner` | 422 | The owner is malformed |
| `Database` | 500 | The database rejected the write |

## Console

```sh
laravel karung:item:create TEA-01 "Black tea" --unit box --low-stock 5
laravel karung:receive TEA-01 10 --reference PO-1
laravel karung:issue TEA-01 2 --location shop
laravel karung:adjust TEA-01 -1 --reason damaged
laravel karung:transfer TEA-01 3 --from main --to shop
laravel karung:reserve TEA-01 2 --owner-id 42 --ttl-minutes 60
laravel karung:release 1
laravel karung:commit 1
laravel karung:stock --low
laravel karung:show TEA-01
laravel karung:expire
```

`karung:show` prints the item, its levels, its held reservations, and its five latest movements.
