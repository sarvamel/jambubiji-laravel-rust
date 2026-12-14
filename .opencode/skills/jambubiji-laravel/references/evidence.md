# Evidence

## Scope boundary

- In scope: `jambubiji-laravel` 0.1.1 (`/root/project/jambubiji-laravel-rust`) source, tests,
  migrations, Cargo/lock, CI, README/docs, and the skill at `.opencode/skills/jambubiji-laravel/`.
- Out of scope: changing source/tests/Cargo manifests/gates; fixing historical drift in code;
  committing or pushing.
- No `AGENTS.md` or `AGENT.md` found in this package (searched by path).

## Sources read

- `Cargo.toml`, `Cargo.lock` (versions/lock lines), `CHANGELOG.md`, `justfile`, `.github/workflows/ci.yml`.
- `README.md`, `docs/introduction.md`, `docs/installation.md`, `docs/usage.md`,
  `docs/architecture.md`, `docs/brand.md`, `docs/releasing.md`, notes.
- `src/lib.rs`, `src/provider.rs`, `src/error.rs`, `src/events.rs`, `src/integration.rs`.
- `src/models/{balance,claim,movement}.rs`, `src/services/ledger/*.rs`, `src/support/normalize/*.rs`,
  `src/support/types/*.rs`.
- `database/migrations/*.rs`, `tests/common/mod.rs`, `tests/integration.rs`, `tests/ledger.rs` (line counts / test names).
- Runtime docs: `laravel-rust-events-0.3.0` listener/Event signatures from local cargo registry.

## Coverage ledger

| Area | Covered | Evidence |
| --- | --- | --- |
| Public API / exports | Yes | `src/lib.rs:70-82`, `README.md` operations table |
| Provider / migrations | Yes | `src/provider.rs:4-18`, 3 migration files |
| Models and schema | Yes | model files + migration files |
| Ledger operations | Yes | `src/services/ledger/*.rs` |
| Idempotency behavior | Yes | apply/transfer/claim/consume/release source |
| Concurrency/locks | Yes | lock helpers, transfer PK-order lock, claim/consume lock ordering |
| Events | Yes | `src/events.rs`, `src/services/ledger/apply.rs:111-120` |
| Consumer integration | Yes | `src/integration.rs`, `src/services/ledger/integration.rs`, integration test |
| Errors | Yes | `src/error.rs`, `docs/errors.md` |
| CI/drivers/MSRV | Yes | `.github/workflows/ci.yml`, `Cargo.toml`, `justfile` |
| Docs/skill links and anchors | Yes | anchor probe (below) |
| PostgreSQL/MySQL runtime | Not run locally | CI jobs cover; no local Docker probe run |

## Evidence table

| Claim | Anchor |
| --- | --- |
| Package/lib/version/MSRV | `Cargo.toml:1-5`, `Cargo.toml:23-24` |
| Provider registers migrations + discover | `src/provider.rs:4-18` |
| Public exports include integration + event | `src/lib.rs:70-82` |
| Balance unique item/location | `database/migrations/2026_12_11_000000_create_balances_table.rs:13` |
| Claim has released/status/idempotency/indexes | `database/migrations/2026_12_11_000001_create_claims_table.rs:12-22` |
| Movement has pair_id/idempotency/indexes | `database/migrations/2026_12_11_000002_create_movements_table.rs:14-20` |
| apply validates, locks, checks active claims, dispatches event after commit | `src/services/ledger/apply.rs:10-123` |
| transfer locks pair in PK order, stores key on outgoing, links pair_id | `src/services/ledger/transfer.rs:32-176` |
| claim truncates timestamps and checks headroom | `src/services/ledger/claim.rs:10-107`, `src/support/normalize/normalize_timestamp.rs:8-10` |
| consume accepts Held/Expired, writes movement, updates balance+claim atomically | `src/services/ledger/consume.rs:13-142` |
| release is cumulative/idempotent, no movement | `src/services/ledger/release.rs:16-62` |
| expire_claims marks overdue Held as Expired | `src/services/ledger/expire_claims.rs:14-39` |
| availability uses active/overlapping claims and headroom | `src/services/ledger/available.rs`, `src/services/ledger/available_between.rs`, `src/services/ledger/active_claims.rs`, `src/services/ledger/overlapping_claims.rs`, `src/services/ledger/headroom.rs` |
| integration surface and no FK | `src/integration.rs`, `src/services/ledger/integration.rs` |
| errors are non-exhaustive and no HTTP status | `src/error.rs:4-107` |
| CI jobs and commands | `.github/workflows/ci.yml:20-164` |

## Drift table

| ID | Status | Detail |
| --- | --- | --- |
| D-001 | open | No 0.1.1 section in `CHANGELOG.md` |
| D-002 | open | `v0.1.0` tag points to pre-kernel `f1d255a`; no kernel 0.1.0/0.1.1 tag |
| D-003 | fixed in docs pass | `docs/introduction.md` now documents `Expired`/`expire_claims` |
| D-004 | fixed in docs pass | `docs/architecture.md` tree updated for events/integration/expire_claims and transfer-local helpers |
| D-005 | fixed in docs pass | `docs/usage.md` now documents `expire_claims` |
| D-006 | open | Only `apply` dispatches `LedgerEntryPosted` |
| D-007 | open | Listener failure after `apply` commit returns `Database` after durable write |
| D-008 | open | `release` maps non-positive ID to `ClaimNotFound` |
| D-009 | open | Owner column max 191 bytes; claim owner allows 255 |
| D-010 | open | `expire_claims` loads all matching rows into memory |
| D-011 | open | `balances_for` returns balance ID order |
| D-012 | fixed in docs pass | README links errors/compatibility docs |

## Probe log

Run from `/root/project/jambubiji-laravel-rust` on 2026-12-14.

| Probe | Command | Result |
| --- | --- | --- |
| Tests (all targets) | `cargo test -p jambubiji-laravel --all-targets --features sqlite` | pass (0 unit, 1 integration, 24 ledger) exit 0 |
| Doctests | `cargo test -p jambubiji-laravel --doc --features sqlite` | pass (2 doctests) exit 0 |
| Format | `cargo fmt --all -- --check` | pass exit 0 |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | pass exit 0 |
| Anchor/link probe | `bash /tmp/opencode/jambubiji-anchor-probe.sh` | pass (no missing links/anchors after fixes) |
| Markdown lint | `npx --yes markdownlint-cli2@0.23.2 --no-globs --config /root/project/manifesting/.markdownlint-cli2.yaml <docs+skill files>` | pass, 0 errors |

Anchor probe command: `/tmp/opencode/jambubiji-anchor-probe.sh` (read-only; checks markdown links and backtick file:line anchors).

## Decision log

- Followed lecibangkok/sirsakratu skill shape: the skill entry file + `references/{api,recipes,errors-and-pitfalls,internals,compatibility,evidence}.md`.
- Kept evidence factual: cited code/docs lines and recorded unfixed drift.
- Did not change source/tests/Cargo/CI/gates; only docs/README/skill files changed.
- Recorded no `AGENTS.md`/`AGENT.md` in package.
- Did not run PostgreSQL/MySQL/playground locally; reported as not run and cited CI coverage.
- Used `/tmp/opencode` for probe script (allowed temp area).
- Did not commit or push.
