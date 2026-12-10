# Introduction

`karung-laravel` is a stock and reservation engine for
[Laravel for Rust](https://crates.io/crates/laravel-rust). It answers one question well: how many
units of a SKU may a caller take right now, and how do we hold them without overselling?

The package is backend-only. It owns the levels, the movement ledger, and the holds; the application
owns routes, checkout, and UI.

## The model

- `StockItem`: the SKU, a name, a unit, and an optional low-stock threshold. The SKU is unique,
  trimmed, and upper-cased, so a lookup works whatever case the caller uses.
- `StockLevel`: `quantity` on hand and `reserved` held, for one item at one location. The pair
  `(item_id, location)` is unique.
- `StockMovement`: an append-only record of every change to `quantity`. It carries the kind
  (`receive`, `issue`, `adjust`, `transfer_in`, `transfer_out`, `commit`), the signed change, an
  optional reason, and an optional external reference.
- `StockReservation`: a hold of a quantity for an owner (`owner_type`, `owner_id`) with a status and
  an expiry.

`available = quantity - reserved` is the number a new hold may take. It is computed, never stored, so
it cannot drift from its inputs.

## Invariants

1. `quantity >= 0`.
2. `reserved >= 0`.
3. `reserved <= quantity`.
4. Every change to `quantity` writes one movement.

Receiving, issuing, adjusting, transferring, reserving, releasing, and committing all run in a
transaction that locks the affected level with `SELECT ... FOR UPDATE`. A hold therefore cannot
read a stale `reserved` count. On SQLite, writers serialize instead of locking rows, which gives the
same guarantee.

## Two books, on purpose

Movements record changes to `quantity`. Holds and releases change only `reserved`, so they are
recorded as reservation status changes, not as movements. This keeps one source of truth per number:
the ledger explains the stock, and the reservation rows explain the claims on it.

`adjust` takes a signed delta and refuses to drop a level below its reserved count. There is no
"set to" operation, because a set would hide the size of the correction from the ledger.

## Time

A reservation can expire. The engine checks the clock when a caller commits or releases a hold, and
the scheduled `karung:expire` command frees holds whose time passed. Between a hold's expiry and the
next prune, its units still count as reserved; this delay is bounded by the schedule, which runs every
five minutes.

Committing an expired hold frees it and returns `StockError::ReservationExpired`. A caller that
retries should reserve again instead of assuming the old hold is still good.

## Why the tables are prefixed

The tables are `karung_items`, `karung_levels`, `karung_movements`, and `karung_reservations`. Rust
modules already keep `StockLevel` apart from an application's own types, but a database has one
namespace, so the prefix keeps migrations predictable.

## Drivers

The crate has no default database driver. Applications enable the one they use on their own
`laravel-rust` dependency. The crate's `sqlite`, `postgres`, and `mysql` features exist so the crate
can build on its own for CI, docs.rs, and `cargo publish`; they do not force a driver on an
application.
