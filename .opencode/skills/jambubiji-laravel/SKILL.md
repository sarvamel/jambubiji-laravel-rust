---
name: jambubiji-laravel
description: Use when adding a quantity ledger to a Laravel for Rust application with jambubiji-laravel 0.1.1: apply signed stock changes, transfer between locations, hold capacity with time claims, release or consume claims, expire closed windows, read availability, query movements, or resolve balances through the HasLedgerAccount integration.
---

# jambubiji-laravel usage

`jambubiji-laravel` is a low-level quantity ledger for `laravel-rust` 0.3.0. It stores a balance
per opaque item and location, an append-only movement log, and claims that hold capacity on a time
interval. It does not own an item master, SKU, lot, booking, supplier, HTTP status, or schedule.

Package `jambubiji-laravel` `0.1.1` (library `jambubiji_laravel`), commit `0a27b6d`, no git tag,
Rust 1.99, edition 2024. This skill is the short path; the source and the docs below are the
authority.

## Use it when

- The app needs a safe quantity number for an opaque item at an opaque location.
- Stock can move in, out, or between locations and every change must leave a movement.
- A wrapper needs to hold capacity on `[starts_at, ends_at)` without changing the balance.
- A wrapper needs idempotent retries for apply, transfer, claim, or consume.
- A consumer record stores a ledger owner key and needs `balance_for` / `balances_for`.

## Do not use it when

- The problem needs lots, serials, FEFO, expiry dates, costing, pricing, suppliers, or purchase
  orders. The wrapper owns those and can encode them in opaque keys or side tables.
- The problem needs a domain workflow such as checkout, booking, or picking. Build that in the
  wrapper and call `Ledger`.
- The caller needs overbooking or negative balances. The kernel rejects both.

## Fast path

1. Add `jambubiji-laravel = "0.1"` and a `laravel-rust` driver feature (`database-postgres` or
   `database-sqlite`).
2. Register `JambubijiServiceProvider` and run migrations. The provider adds migrations and the
   `Ledger` singleton; it adds no commands, config, or schedule.
3. Pick opaque key conventions for `item`, `location`, `kind`, and `owner`. The kernel trims and
   stores them; it never parses them.
4. Apply stock with `ApplyStock`. A negative delta checks claims active at `now`.
5. Hold capacity with `ClaimStock`. Claims do not move stock; `consume` does.
6. Read `available` or `available_between` before creating a claim in a wrapper flow that needs a
   friendly error before the transaction.
7. Use idempotency keys on retriable writes. Reuse the same key only for the same payload.
8. Run `expire_claims(at)` from a wrapper job if you want overdue held claims marked `Expired`.

## Read next

- [README.md](../../../README.md)
- [Introduction](../../../docs/introduction.md)
- [Installation](../../../docs/installation.md)
- [Usage](../../../docs/usage.md)
- [Architecture](../../../docs/architecture.md)
- [Errors](../../../docs/errors.md)
- [Compatibility](../../../docs/compatibility.md)
- [References](references/api.md)
- [Recipes](references/recipes.md)
- [Pitfalls](references/errors-and-pitfalls.md)
- [Internals](references/internals.md)
- [Compatibility reference](references/compatibility.md)
- [Evidence](references/evidence.md)

## Core rules

- A balance is `(item, location)` and never drops below zero. A missing balance reads as zero
  availability, not an error.
- A movement is append-only. Every balance change writes one movement (`transfer` writes two linked
  rows).
- A claim holds capacity on `[starts_at, ends_at)`. End equals start is not overlap.
- `available = quantity - open held claims at time`, clamped at zero. It is derived, never stored.
- `apply` and `transfer` check claims active at `now`. Future claims do not block a physical move
  today.
- `consume` lowers both balance and claim open units. `release` frees units without a movement.
- `expire_claims` marks overdue `Held` claims as `Expired`; it does not move stock and it does not
  block a late consume or release.
- `apply`, `transfer`, `claim`, and `consume` accept idempotency keys. Same key + same payload
  returns the original result; same key + different payload returns `KeyConflict`.
- `apply` dispatches `LedgerEntryPosted` after commit. A listener error is returned after the write
  committed; retry with the same key.
- `LedgerError` has no HTTP status. The wrapper maps it.

## Footguns

- **Keys are bytes, trimmed.** Item/location max 191 bytes, kind 64, owner/reference 255,
  idempotency key 191. Empty required keys fail; empty optional key/reference become `None`.
- **Transfer key is on the outgoing movement.** Use a key unique per transfer, not one derived only
  from the source row.
- **`release` total is cumulative.** `ReleaseClaim::released_total(3)` means "three units released
  total", not "release three more".
- **`expire_claims` is bookkeeping.** It does not free capacity (capacity was already free after
  `ends_at`) and it does not stop `consume`.
- **Only `apply` emits an event.** Do not wait for `LedgerEntryPosted` from transfer/claim/consume.
- **A listener failure after `apply` can look like a failed write.** The movement is already
  committed. Reconcile by key.
- **`balances_for` order is by balance ID**, not input order.
- **Timestamps are truncated to whole seconds** before validation and storage. A sub-second interval
  can become invalid.

## Verification

```sh
cargo test -p jambubiji-laravel --all-targets --features sqlite
cargo test -p jambubiji-laravel --doc --features sqlite
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

Observed at `0a27b6d` on 2026-12-14: 25 target tests (1 integration, 24 ledger) and 2 doctests
passed; fmt and clippy exited 0. PostgreSQL and MySQL were not probed locally (CI covers them).
See [references/evidence.md](references/evidence.md).
