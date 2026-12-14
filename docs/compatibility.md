# Compatibility

Versions, features, drivers, CI coverage, release history, and known drift for
`jambubiji-laravel` `0.1.1` at commit `0a27b6d`.

## Version matrix

| Item | Value | Source |
| --- | --- | --- |
| Package | `jambubiji-laravel` 0.1.1 | [`Cargo.toml:1-3`](../Cargo.toml#L1-L3), `Cargo.lock:1508-1509` |
| Library name | `jambubiji_laravel` | [`Cargo.toml:23-24`](../Cargo.toml#L23-L24) |
| Edition | 2024 | [`Cargo.toml:4-4`](../Cargo.toml#L4-L4) |
| MSRV | Rust 1.99 | [`Cargo.toml:5-5`](../Cargo.toml#L5-L5) |
| Framework | `laravel-rust` 0.3.0 | [`Cargo.toml:42-43`](../Cargo.toml#L42-L43), `Cargo.lock:1692-1693` |
| License | MIT | [`Cargo.toml:7-7`](../Cargo.toml#L7-L7) |

The package and library names differ by the hyphen: consumers write
`use jambubiji_laravel::...`.

## Dependencies

| Dependency | Manifest | Locked | Role |
| --- | --- | --- | --- |
| `laravel-rust` | 0.3.0, `database` only | 0.3.0 | Models, transactions, locks, events, migrations, container |
| `serde` | 1, `derive` | 1.0.230 | Claim status serialization |
| `thiserror` | 2 | 2.0.21 | `LedgerError` derive |

Sources: [`Cargo.toml:42-45`](../Cargo.toml#L42-L45), `Cargo.lock:3171-3172`, and
`Cargo.lock:3501-3502`.

Dev dependencies add `laravel-rust` with `database-sqlite` and `minijinja`, and `tokio` with
`macros` and `rt` ([`Cargo.toml:57-59`](../Cargo.toml#L57-L59)). The playground is a private
workspace member ([`Cargo.toml:26-28`](../Cargo.toml#L26-L28)).

## Feature flags

| Feature | Forwards to | Use |
| --- | --- | --- |
| `sqlite` | `laravel-rust/database-sqlite` | Local tests, docs.rs |
| `postgres` | `laravel-rust/database-postgres` | PostgreSQL builds |
| `mysql` | `laravel-rust/database-mysql` | MySQL builds |

The crate has no default driver. The features exist so the crate builds alone for CI,
`cargo publish`, and docs.rs; an application enables the driver on its own `laravel-rust`
dependency ([`Cargo.toml:47-52`](../Cargo.toml#L47-L52)). docs.rs builds with `sqlite`
([`Cargo.toml:54-55`](../Cargo.toml#L54-L55)).

## Database support

| Driver | Version | CI job | Local probe |
| --- | --- | --- | --- |
| SQLite | In memory | `test` | Yes |
| PostgreSQL | 18 | `postgres` | No |
| MySQL | 8.4 | `mysql` | No |

The test harness reads `TEST_DATABASE_URL`. Without it, it runs SQLite in memory
([`tests/common/mod.rs:16-31`](../tests/common/mod.rs#L16-L31)). The `justfile` maps PostgreSQL to
port 5433 and MySQL to port 3307 through Docker Compose
([`justfile:12-20`](../justfile#L12-L20)).

Every write locks the rows it reads. SQLite serializes writers; PostgreSQL and MySQL take row
locks. The same suite runs on all three drivers in CI ([`.github/workflows/ci.yml:55-120`](../.github/workflows/ci.yml#L55-L120)).

## Limits

| Value | Limit | Enforced by |
| --- | --- | --- |
| `item` | 191 bytes, non-empty | [`src/support/normalize/normalize_item.rs:4-12`](../src/support/normalize/normalize_item.rs#L4-L12) |
| `location` | 191 bytes, non-empty | [`src/support/normalize/normalize_location.rs:4-12`](../src/support/normalize/normalize_location.rs#L4-L12) |
| `kind` | 64 bytes, non-empty | [`src/support/normalize/normalize_kind.rs:4-12`](../src/support/normalize/normalize_kind.rs#L4-L12) |
| `owner` | 255 bytes, non-empty | [`src/support/normalize/normalize_owner.rs:4-12`](../src/support/normalize/normalize_owner.rs#L4-L12) |
| `reference` | 255 bytes, empty becomes `None` | [`src/support/normalize/normalize_reference.rs:4-10`](../src/support/normalize/normalize_reference.rs#L4-L10) |
| `idempotency_key` | 191 bytes, empty becomes `None` | [`src/support/normalize/normalize_idempotency_key.rs:4-10`](../src/support/normalize/normalize_idempotency_key.rs#L4-L10) |
| Consumer owner column | 191 bytes | [`src/integration.rs:16-17`](../src/integration.rs#L16-L17) |

Lengths are bytes, not characters. A multi-byte key reaches the limit earlier than its character
count suggests.

## CI

The workflow runs on a push to `main` and on a pull request
([`.github/workflows/ci.yml:3-6`](../.github/workflows/ci.yml#L3-L6)).

| Job | Steps | Lines |
| --- | --- | --- |
| `test` | fmt, clippy `-D warnings`, all-target tests, doctests, every feature, docs `-D warnings`, `cargo publish --dry-run` | 20-53 |
| `postgres` | tests and doctests against PostgreSQL 18 | 55-86 |
| `mysql` | tests and doctests against MySQL 8.4 | 88-120 |
| `playground` | `cargo test -p playground` | 122-135 |
| `msrv` | `cargo check` on Rust 1.99.0, with and without `postgres` | 137-153 |
| `package` | `cargo package -p jambubiji-laravel --list` | 155-164 |

## Release history

| Version | Date | Evidence | Notes |
| --- | --- | --- | --- |
| 0.1.0 | 2026-12-11 | `CHANGELOG.md:14-52` | First kernel release: balances, movements, claims, idempotency, paged reads |
| 0.1.1 | 2026-12-13 | `git show --stat 6a24c73`, `git show --stat 15c5bf2` | `expire_claims`, consumer integration surface, private helpers folded into callers |
| Unreleased | Not dated | `CHANGELOG.md:7-12` | `jambubiji` wordmark replaces the placeholder |

0.1.1 is the sum of three code commits: `1ee3271` (consumer integration surface and the
`LedgerEntryPosted` event), `a9ed6e1` (fold `find_movement` and `locked_pair` into `src/services/ledger/transfer.rs`),
and `b36f083` (`expire_claims`). The release commit changes only `Cargo.toml`; a second commit
updates `Cargo.lock` (`git show --stat 6a24c73`, `git show --stat 15c5bf2`).

The repository tag `v0.1.0` points at `f1d255a` from 2026-12-10, a commit from the pre-kernel
inventory history. It is not a tag on the kernel release described in the changelog. See D-002.

## Upgrade notes

- **0.1.0 to 0.1.1 is additive.** New public items: `Ledger::expire_claims`,
  `Ledger::balance_for`, `Ledger::balances_for`, `LedgerEntryPosted`, `LedgerOwner`,
  `HasLedgerAccount`, `ledger_owner_column`, and the `LEDGER_*` constants. No method signature or
  model field changed.
- **`laravel-rust` floor.** The crate requires `laravel-rust = "0.3.0"`. A later `0.3.x` is
  compatible by caret rule
  ([`Cargo.toml:43-43`](../Cargo.toml#L43-L43)). Raise the floor only after testing.
- **Tag before publishing.** `docs/releasing.md` describes the dry run and the release workflow.
  Publish a version only after `cargo publish --dry-run --features sqlite` passes.
- **Driver choice.** Applications enable the driver; the crate does not. A binary that depends on
  the crate without a driver fails at connect time, not at build time.

## Drift at `0a27b6d`

| ID | Observation | Anchor |
| --- | --- | --- |
| D-001 | No 0.1.1 entry in changelog | [`CHANGELOG.md:7-52`](../CHANGELOG.md#L7-L52) |
| D-002 | Tag `v0.1.0` points at pre-kernel commit `f1d255a` (2026-12-10); no tag exists for the kernel 0.1.0 or 0.1.1 | `git show -s v0.1.0` |
| D-003 | `docs/introduction.md` lists three claim statuses and says there is no expiry status, while `ClaimStatus::Expired` and `expire_claims` exist | `docs/introduction.md:20-21`, [`src/models/claim.rs:6-18`](../src/models/claim.rs#L6-L18) |
| D-004 | `docs/architecture.md` listed removed helper files and omitted new modules; fixed in this docs pass | `docs/architecture.md:11-73` |
| D-005 | `docs/usage.md` says the kernel never expires a claim, while `expire_claims` marks `Held` rows `Expired` | `docs/usage.md:154-156`, [`src/services/ledger/expire_claims.rs:14-39`](../src/services/ledger/expire_claims.rs#L14-L39) |
| D-006 | Only `apply` dispatches `LedgerEntryPosted`; `transfer`, `claim`, `consume`, and `release` write rows without an event | [`src/services/ledger/apply.rs:111-120`](../src/services/ledger/apply.rs#L111-L120) |
| D-007 | A listener failure after the `apply` commit returns `Database`, although the balance and movement are written | [`src/services/ledger/apply.rs:111-120`](../src/services/ledger/apply.rs#L111-L120) |
| D-008 | `release` maps a non-positive claim ID to `ClaimNotFound`, not to a quantity or cursor error | [`src/services/ledger/release.rs:21-23`](../src/services/ledger/release.rs#L21-L23) |
| D-009 | The consumer owner column limit is 191 bytes, while a claim owner allows 255 | [`src/integration.rs:16-17`](../src/integration.rs#L16-L17), [`src/support/normalize/normalize_owner.rs:7-7`](../src/support/normalize/normalize_owner.rs#L7-L7) |
| D-010 | `expire_claims` loads every matching claim into memory before updating, with no chunk limit | [`src/services/ledger/expire_claims.rs:18-32`](../src/services/ledger/expire_claims.rs#L18-L32) |
| D-011 | `balances_for` returns rows in balance ID order, not in the order of the input owners | [`src/services/ledger/integration.rs:17-30`](../src/services/ledger/integration.rs#L17-L30) |
| D-012 | README documentation list did not mention errors/compatibility docs (fixed in this docs pass) | [`README.md:221-230`](../README.md#L221-L230) |

These are recorded, not fixed. The documentation and skill work did not change source, tests,
migrations, manifests, or gates.

## Verification

```sh
cargo test -p jambubiji-laravel --all-targets --features sqlite
cargo test -p jambubiji-laravel --doc --features sqlite
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

The results, with timestamps and exit codes, are in
[`.opencode/skills/jambubiji-laravel/references/evidence.md`](../.opencode/skills/jambubiji-laravel/references/evidence.md).
