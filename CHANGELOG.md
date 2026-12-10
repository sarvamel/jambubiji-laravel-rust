# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.1.0 - 2026-12-10

### Added

- `Inventory` with `add_item`, `find_item`, `receive`, `issue`, `adjust`, `transfer`, `reserve`,
  `release`, `commit`, `expire`, `level`, `levels`, `available`, `movements`, `reservations`, and
  `open_reservations`.
- One level per item and location, with `quantity`, `reserved`, and a computed `available`.
- SKUs normalized to upper-case, locations and owner classes to lower-case, so uniqueness behaves
  the same on SQLite, PostgreSQL, and MySQL.
- An append-only movement ledger for receive, issue, adjust, transfer, and commit.
- Time-limited reservations with `Held`, `Committed`, `Released`, and `Expired` states.
- Row locking with `lock_for_update` so two holds cannot take the same units.
- A scheduled `karung:expire` task that frees holds whose time passed.
- `karung:item:create`, `karung:receive`, `karung:issue`, `karung:adjust`, `karung:transfer`,
  `karung:reserve`, `karung:release`, `karung:commit`, `karung:stock`, `karung:show`, and
  `karung:expire` commands.
- `karung_items`, `karung_levels`, `karung_movements`, and `karung_reservations` migrations.
- `KARUNG_DEFAULT_LOCATION` and `KARUNG_RESERVATION_TTL_MINUTES` configuration.
- `StockError` with HTTP statuses for expected failures.
- SQLite, PostgreSQL, and MySQL test jobs, a playground smoke test, rustdoc with warnings denied, and
  a publish dry run in CI.
