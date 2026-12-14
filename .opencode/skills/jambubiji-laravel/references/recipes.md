# Recipes

Concrete tasks for `jambubiji-laravel` `0.1.1`.

## 1. Install and register

```toml
[dependencies]
jambubiji-laravel = "0.1"
laravel-rust = { version = "0.3", features = ["database-postgres"] }
```

```rust
use laravel::Application;
use jambubiji_laravel::JambubijiServiceProvider;

let _app = Application::configure()
    .with_providers(|providers| {
        providers.add(JambubijiServiceProvider);
    })
    .create();
```

Run `laravel migrate`. The provider registers migrations and the `Ledger` singleton.

## 2. Receive stock

```rust
use jambubiji_laravel::{ApplyStock, Ledger};

let result = ledger
    .apply(
        ApplyStock::new("sku:TEA-01", "main", 10, "receive")
            .reference("PO-1")
            .idempotency_key("po-1:line-3"),
    )
    .await?;

println!("balance={} movement={}", result.balance.quantity, result.movement.id);
```

Use a positive delta. A new `(item, location)` row is created on first use.

## 3. Issue stock safely

```rust
let result = ledger
    .apply(
        ApplyStock::new("sku:TEA-01", "main", -2, "issue")
            .reference("ORDER-9")
            .idempotency_key("order:9:issue:tea"),
    )
    .await?;
```

A negative delta fails with `InsufficientBalance` when balance minus claims active at `now` cannot
cover it. It does not check future claims.

## 4. Transfer between locations

```rust
use jambubiji_laravel::TransferStock;

let moved = ledger
    .transfer(
        TransferStock::new("sku:TEA-01", "main", "shop", 3)
            .kind("stock_move")
            .reference("TR-4")
            .idempotency_key("transfer:tr-4"),
    )
    .await?;

assert_eq!(moved.outgoing.pair_id, Some(moved.incoming.id));
```

Use a key unique per transfer. The key is stored on the outgoing movement.

## 5. Hold capacity for a booking/order

```rust
use laravel::time::{Dates, ToSpan};
use jambubiji_laravel::ClaimStock;

let starts_at = laravel::now().timestamp();
let ends_at = starts_at.plus(2.hours());

let claim = ledger
    .claim(
        ClaimStock::new("pool:CHAIR", "branch:bandung", 4, starts_at, ends_at, "booking:01J8Z")
            .reference("BOOK-12")
            .idempotency_key("booking:01J8Z:claim"),
    )
    .await?;
```

The claim checks peak overlap on the interval. It does not change the balance.

## 6. Check availability before a flow

```rust
let now = laravel::now().timestamp();
let later = now.plus(1.hours());

let free_now = ledger.available("pool:CHAIR", "branch:bandung", now).await?;
let free_window = ledger
    .available_between("pool:CHAIR", "branch:bandung", now, later)
    .await?;
```

`available_between` returns the tightest point in the window (peak concurrency), not the sum.

## 7. Consume a claim at pickup/ship

```rust
use jambubiji_laravel::ConsumeClaim;

let consumed = ledger
    .consume(
        ConsumeClaim::new(claim.id, 2)
            .kind("pickup")
            .reference("BOOK-12")
            .idempotency_key("booking:01J8Z:consume:1"),
    )
    .await?;
```

`consume` lowers balance and claim open units and writes a movement. It can be called in parts.
An `Expired` claim can still be consumed (late pickup).

## 8. Release a claim

```rust
use jambubiji_laravel::ReleaseClaim;

// Release all open units.
ledger.release(claim.id).await?;

// Release a cumulative total (idempotent).
ledger.release(ReleaseClaim::new(claim.id).released_total(3)).await?;
```

No movement is written. A fully released claim becomes `Released`; a fully consumed claim stays
`Consumed`.

## 9. Expire overdue claims from a job

```rust
let closed = ledger.expire_claims(laravel::now().timestamp()).await?;
println!("expired {closed} claims");
```

This is bookkeeping. Availability already ignores passed windows. Run it from a wrapper scheduler
or console command.

## 10. Read claims and movements

```rust
use jambubiji_laravel::{ClaimQuery, ClaimStatus, MovementQuery};

let held = ledger
    .claims(
        ClaimQuery::new()
            .owner("booking:01J8Z")
            .status(ClaimStatus::Held)
            .limit(20),
    )
    .await?;

let page = ledger
    .movements(MovementQuery::new().item("sku:TEA-01").kind("receive").limit(20))
    .await?;

let next = ledger
    .movements(MovementQuery::new().before(page.last().unwrap().id))
    .await?;
```

## 11. Integrate a consumer record

```rust
use jambubiji_laravel::{HasLedgerAccount, LedgerOwner, ledger_owner_column};

struct StockLine {
    ledger_owner: Option<String>,
}

impl HasLedgerAccount for StockLine {
    fn ledger_owner(&self) -> Option<LedgerOwner> {
        self.ledger_owner.clone().map(LedgerOwner::new)
    }
}

// Migration fragment:
table.string("ledger_owner").length(191).nullable();
table.index(["ledger_owner"]);
// or: jambubiji_laravel::ledger_owner_column(&mut table);

// Lookup:
let balance = ledger.balance_for(&line, "outlet:kemang").await?;
let rows = ledger
    .balances_for(&[LedgerOwner::new("stock:latte")], "outlet:kemang")
    .await?;
```

The consumer stores the opaque item key. No foreign key crosses packages.

## 12. Listen for apply events

```rust
use laravel::event::{Event, listener};
use jambubiji_laravel::LedgerEntryPosted;

#[listener]
async fn on_ledger_entry(event: Event<LedgerEntryPosted>) {
    let _movement_id = event.movement_id;
    let _item = event.item.clone();
}
```

Only `apply` dispatches this event, after commit. A failing listener means `apply` returns an
error after the write committed; retry with the same idempotency key.

## 13. Handle errors in a wrapper

```rust
use jambubiji_laravel::LedgerError;

match ledger.apply(change).await {
    Ok(ok) => Ok(ok),
    Err(LedgerError::InsufficientBalance(item, loc, requested, available)) => {
        Err(format!("{item}@{loc}: need {requested}, have {available}"))
    }
    Err(LedgerError::KeyConflict(key)) => Err(format!("duplicate key {key}")),
    Err(LedgerError::Database(err)) => Err(err.to_string()),
    Err(other) => Err(other.to_string()),
}
```

Map variants to your API's statuses. The kernel carries none.
