# Architecture

`src/` is grouped by responsibility, and each file holds one implementation. A file that grows a
second type, command, or operation is a misplaced directory, not a longer file. The one exception is
`models/`: only a model stands alone as a file there, and an enum that types a model column lives in
that model's file. Stock levels, movements, and reservations live in the same engine; no file owns
more than one operation.

## Tree

```text
src/
├── lib.rs                     module declarations and public re-exports
├── provider.rs                KarungServiceProvider: config, migrations, schedule
├── config.rs                  KarungConfig and the KARUNG_* keys
├── error.rs                   StockError and StockResult
├── models/
│   ├── mod.rs
│   ├── stock_item.rs          StockItem
│   ├── stock_level.rs         StockLevel and available()
│   ├── stock_movement.rs      StockMovement and MovementKind
│   └── stock_reservation.rs   StockReservation and ReservationStatus
├── services/
│   └── inventory/
│       ├── mod.rs                 Inventory, new(), singleton registration
│       ├── prelude.rs             imports shared by the engine modules
│       ├── add_item.rs            one public operation per file
│       ├── adjust.rs
│       ├── available.rs
│       ├── commit.rs              commit() and its private CommitOutcome
│       ├── default_location.rs
│       ├── expire.rs
│       ├── find_item.rs
│       ├── has_expired.rs
│       ├── issue.rs
│       ├── level.rs
│       ├── levels.rs
│       ├── location.rs
│       ├── movements.rs
│       ├── open_reservations.rs
│       ├── receive.rs
│       ├── release.rs
│       ├── reservation_ttl_minutes.rs
│       ├── reservations.rs
│       ├── reserve.rs
│       ├── transfer.rs
│       ├── closed.rs              shared private helper
│       ├── ensure_level.rs
│       ├── expire_locked.rs
│       ├── expires_at.rs
│       ├── lock_level.rs
│       ├── locked_level.rs
│       ├── locked_pair.rs
│       ├── locked_reservation.rs
│       ├── positive.rs
│       ├── take.rs
│       └── unpack.rs
├── console/
│   ├── mod.rs
│   ├── prelude.rs
│   ├── create_item.rs         one #[command] per file
│   ├── receive.rs
│   ├── issue.rs
│   ├── adjust.rs
│   ├── transfer.rs
│   ├── reserve.rs
│   ├── release.rs
│   ├── commit.rs
│   ├── expire.rs
│   ├── stock.rs
│   ├── show.rs
│   └── report_level.rs        shared output helper
└── support/
    ├── mod.rs
    ├── label/
    │   ├── mod.rs
    │   ├── kind_label.rs          MovementKind display name
    │   └── status_label.rs        ReservationStatus display name
    ├── normalize/
    │   ├── mod.rs
    │   ├── normalize_location.rs  pure: trim and lower-case a location
    │   ├── normalize_reference.rs pure: trim a reference, empty becomes None
    │   └── normalize_sku.rs       pure: trim and upper-case a SKU
    └── types/
        ├── mod.rs
        ├── new_item.rs            NewItem and its validation
        └── owner.rs               Owner
```

## Rules

- `models/`: one model per file, named after the model in snake_case, with its inherent `impl` in
  the same file. Only a model stands alone here. An enum that types a model column lives in that
  model's file (`MovementKind` in `stock_movement.rs`). A value type the engine accepts as input
  lives in `support/types/`.
- `services/inventory/`: one public operation per file, named after the operation. A private helper shared by
  several operations gets its own file named after the helper (`locked_pair.rs`). A helper used by
  one operation stays in that operation's file (`commit.rs` holds `CommitOutcome`).
- `console/`: one `#[command]` function per file, named after the command verb.
- `support/`: one small pure function per file, plus the input value types under `types/`. Anything
  that opens a transaction or locks a row belongs to `services/inventory/`, not here.
- `mod.rs` declares modules and re-exports. It holds the type declaration and constructor, not
  operations.
- Every module is declared in `lib.rs` or its parent `mod.rs`. An undeclared file is not compiled,
  and its command attributes never run.

## Where new code goes

| Addition | File |
| --- | --- |
| Model | `models/<model>.rs` and `models/mod.rs` |
| Enum for a model column | the model's file, next to the field it types |
| Input value type (`NewItem`, `Owner`) | `support/types/<type>.rs` and `support/types/mod.rs` |
| Engine operation | `services/inventory/<operation>.rs` and `services/inventory/mod.rs` |
| Console command | `console/<verb>.rs` and `console/mod.rs` |
| Pure helper used by more than one layer | `support/<concern>/<function>.rs` and the concern's `mod.rs` |
| Database helper used by more than one operation | `services/inventory/<helper>.rs` and `services/inventory/mod.rs` |
| Migration | `database/migrations/` |

## Adding a feature

A new engine operation touches three places: the operation file, its `mod` declaration, and a test.
A new command adds the command file, its `mod` declaration, and the command name to the provider's
schedule only when it runs on a timer.
