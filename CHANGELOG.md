# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.1.8 - 2026-12-15

### Changed

- Bump crate and internal dependency versions for release consistency.

## 0.1.2 - 2026-12-15

### Changed

- Update crate dependencies (lockfile refresh).

## Unreleased

### Changed

- Replace the placeholder `karung` wordmark with the `jambubiji` wordmark, mark, and app icon, and
  show it in the README.

## 0.1.0 - 2026-12-11

First release of `jambubiji-laravel`. The kernel was developed as `karung-laravel` 0.2.0 before
the package split; that version was never published. The old `karung-laravel` 0.1.0 inventory engine
is a separate crate and is not migrated.

### Added

- `Ledger` with balances, an append-only movement log, and time-interval capacity claims. It does not
  know what an item, location, kind, or owner means.
- `item`, `location`, `kind`, and `owner` as opaque, trimmed strings. A wrapper defines conventions
  such as `sku:TEA-01`, `lot:TEA-01:LOT-9`, or `asset:CAM-001`.
- `Ledger::apply`, `transfer`, `claim`, `get_claim`, `claims`, `release`, `consume`, `available`,
  `available_between`, `balance`, and `movements`.
- `ApplyStock`, `TransferStock`, `ClaimStock`, `ReleaseClaim`, `ConsumeClaim`, `ClaimQuery`, and
  `MovementQuery` input types.
- `ApplyResult`, `TransferResult`, and `ConsumeResult` return types, with the balance or claim and the
  movement rows an operation wrote.
- Availability derived from a balance and the open claims active at a requested time. A claim holds
  capacity on `[starts_at, ends_at)` and never changes the balance.
- `consume` turns part of a claim into a movement and lowers the balance. `release` drops the open
  units without a movement, in full or in part.
- Idempotency keys on `apply`, `transfer`, `claim`, and `consume`, backed by unique indexes. A retry
  returns the current records plus the movements written by the first call; a changed payload
  returns `KeyConflict`.
- Claim reads by ID and by query, with item, location, owner, status, interval, and ID filters.
- Movement queries with item, location, kind, and time filters and ID-based paging.
- Balance and movement locks, with transfers locking both balances in primary-key order, and a
  `pair_id` linking the two sides of a transfer.
- Tables `jambubiji_balances`, `jambubiji_claims`, and `jambubiji_movements`.
- `LedgerError` without HTTP status. A wrapper maps its variants.
- SQLite, PostgreSQL, and MySQL test coverage.

### Not included

- Item masters, SKUs, lots, serials, suppliers, purchase orders, costing, pricing, stocktakes,
  bookings, and order status. They belong to a wrapper package.
- Automatic migration from the old `karung-laravel` 0.1.0 inventory engine. See
  [Installation](docs/installation.md#relationship-to-karung-laravel).
