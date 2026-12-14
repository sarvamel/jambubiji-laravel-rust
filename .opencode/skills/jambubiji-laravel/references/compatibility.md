# Compatibility

Reference summary for `jambubiji-laravel` `0.1.1` (`0a27b6d`). The full table lives in
[docs/compatibility.md](../../../../docs/compatibility.md).

## Versions

| Item | Value |
| --- | --- |
| Package | `jambubiji-laravel` 0.1.1 (`Cargo.toml:1-3`, `Cargo.lock:1508-1509`) |
| Library | `jambubiji_laravel` (`Cargo.toml:23-24`) |
| MSRV / edition | Rust 1.99 / 2024 (`Cargo.toml:4-5`) |
| Framework | `laravel-rust` 0.3.0, feature `database` (`Cargo.toml:43`, `Cargo.lock:1692-1693`) |
| serde / thiserror | 1.0.230 / 2.0.21 (`Cargo.lock:3171-3172`, `3501-3502`) |

## Features and drivers

| Feature | Forwards to |
| --- | --- |
| `sqlite` | `laravel-rust/database-sqlite` |
| `postgres` | `laravel-rust/database-postgres` |
| `mysql` | `laravel-rust/database-mysql` |

No default driver. docs.rs builds with `sqlite`.

## CI coverage

- `test`: fmt, clippy -D warnings, all-target tests, doctests, all-features check, rustdoc -D
  warnings, publish dry-run (`.github/workflows/ci.yml:20-53`).
- `postgres`: PostgreSQL 18 service, tests + doctests (`55-86`).
- `mysql`: MySQL 8.4 service, tests + doctests (`88-120`).
- `playground`: smoke test (`122-135`).
- `msrv`: Rust 1.99.0 check, with and without postgres (`137-153`).
- `package`: `cargo package --list` (`155-164`).

## Release history

- 0.1.0 (2026-12-11, changelog): first kernel release.
- 0.1.1 (2026-12-13, commits `1ee3271`, `a9ed6e1`, `b36f083`, `6a24c73`): added `expire_claims`,
  consumer integration surface (`HasLedgerAccount`, `LedgerOwner`, `balance_for`, `balances_for`),
  and `LedgerEntryPosted` event. Additive.
- Unreleased: wordmark/docs assets.

## Known drift

- D-001: changelog has no 0.1.1 entry.
- D-002: `v0.1.0` tag points at pre-kernel `f1d255a`; no kernel 0.1.0/0.1.1 tag.
- D-003: `docs/introduction.md` omits `Expired` status and `expire_claims` (fixed in this docs pass).
- D-004: `docs/architecture.md` listed removed helper files and omitted new modules (fixed in this docs pass).
- D-005: `docs/usage.md` said claims never expire (fixed in this docs pass).
- D-006: only `apply` dispatches `LedgerEntryPosted`.
- D-007: listener failure after `apply` commit returns `Database` after write committed.
- D-008: `release` maps non-positive ID to `ClaimNotFound`.
- D-009: owner column max 191 bytes, claim owner allows 255.
- D-010: `expire_claims` loads all matching claims into memory.
- D-011: `balances_for` returns balance ID order.
- D-012: README did not list errors/compatibility docs (fixed in this docs pass).
