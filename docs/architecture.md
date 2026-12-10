# Architecture

`src/` is grouped by responsibility, and each file holds one implementation. A file that grows a
second type, command, or operation is a misplaced directory, not a longer file. Bulk stock, lots, and
reservations live in the same engine; no file owns more than one of them.

## Tree

```text
src/
├── lib.rs                     module declarations and public re-exports
├── provider.rs                KarungServiceProvider: config, migrations, schedule
├── config.rs                  KarungConfig and the KARUNG_* keys
├── error.rs                   StockError and StockResult
├── models/
│   ├── mod.rs
│   ├── movement_kind.rs       MovementKind
│   ├── new_item.rs            NewItem and its validation
│   ├── owner.rs               Owner
│   ├── reservation_status.rs  ReservationStatus
│   ├── stock_item.rs          StockItem
│   ├── stock_level.rs         StockLevel and available()
│   ├── stock_movement.rs      StockMovement
│   └── stock_reservation.rs   StockReservation
├── inventory/
│   ├── mod.rs                 Inventory, new(), singleton registration
│   ├── prelude.rs             imports shared by the engine modules
│   ├── add_item.rs            one public operation per file
│   ├── adjust.rs
│   ├── available.rs
│   ├── commit.rs              commit() and its private CommitOutcome
│   ├── default_location.rs
│   ├── expire.rs
│   ├── find_item.rs
│   ├── has_expired.rs
│   ├── issue.rs
│   ├── level.rs
│   ├── levels.rs
│   ├── location.rs
│   ├── movements.rs
│   ├── open_reservations.rs
│   ├── receive.rs
│   ├── release.rs
│   ├── reservation_ttl_minutes.rs
│   ├── reservations.rs
│   ├── reserve.rs
│   ├── transfer.rs
│   ├── closed.rs              shared private helper
│   ├── ensure_level.rs
│   ├── expire_locked.rs
│   ├── expires_at.rs
│   ├── lock_level.rs
│   ├── locked_level.rs
│   ├── locked_pair.rs
│   ├── locked_reservation.rs
│   ├── positive.rs
│   ├── take.rs
│   └── unpack.rs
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
    └── normalize/
        ├── mod.rs
        ├── normalize_location.rs  pure: trim and lower-case a location
        ├── normalize_reference.rs pure: trim a reference, empty becomes None
        └── normalize_sku.rs       pure: trim and upper-case a SKU
```

## Rules

- `models/`: one public struct or enum per file, named after the type in snake_case. The type's
  inherent `impl` sits in the same file.
- `inventory/`: one public operation per file, named after the operation. A private helper shared by
  several operations gets its own file named after the helper (`locked_pair.rs`). A helper used by
  one operation stays in that operation's file (`commit.rs` holds `CommitOutcome`).
- `console/`: one `#[command]` function per file, named after the command verb.
- `support/`: one small pure function per file. Anything that opens a transaction or locks a row
  belongs to `inventory/`, not here.
- `mod.rs` declares modules and re-exports. It holds the type declaration and constructor, not
  operations.
- Every module is declared in `lib.rs` or its parent `mod.rs`. An undeclared file is not compiled,
  and its command attributes never run.

## Where new code goes

| Addition | File |
| --- | --- |
| Model, enum, or value type | `models/<type>.rs` and `models/mod.rs` |
| Engine operation | `inventory/<operation>.rs` and `inventory/mod.rs` |
| Console command | `console/<verb>.rs` and `console/mod.rs` |
| Pure helper used by more than one layer | `support/<function>.rs` and `support/mod.rs` |
| Database helper used by more than one operation | `inventory/<helper>.rs` and `inventory/mod.rs` |
| Migration | `database/migrations/` |

## Adding a feature

A new engine operation touches four places: the operation file, its `mod` declaration, the public
re-export in `lib.rs` when the type is new, and a test. A new command adds the command file, its
`mod` declaration, and the command name to the provider's schedule only when it runs on a timer.
