# Internals

Implementation map for `jambubiji-laravel` `0.1.1` (`0a27b6d`).

## Module map

```text
src/
├── lib.rs                      exports
├── provider.rs                 migrations + singleton registration
├── error.rs                    LedgerError / LedgerResult
├── events.rs                   LedgerEntryPosted
├── integration.rs              HasLedgerAccount, LedgerOwner, column helpers
├── models/
│   ├── balance.rs              Balance
│   ├── claim.rs                Claim + ClaimStatus
│   └── movement.rs             Movement
├── services/ledger/
│   ├── mod.rs                  Ledger handle + singleton
│   ├── prelude.rs              shared imports
│   ├── apply.rs                apply
│   ├── transfer.rs             transfer + locked_pair/find_movement
│   ├── claim.rs                claim
│   ├── claims.rs               paged query
│   ├── get_claim.rs            by id
│   ├── expire_claims.rs        sweep overdue held claims
│   ├── release.rs              release
│   ├── consume.rs              consume
│   ├── available.rs            point-in-time availability
│   ├── available_between.rs    peak availability
│   ├── balance.rs              balance read
│   ├── movements.rs            movement query
│   ├── integration.rs          balance_for / balances_for
│   ├── active_claims.rs        held claims covering at
│   ├── overlapping_claims.rs   held claims overlapping interval
│   ├── headroom.rs             peak-concurrency sweep
│   ├── sum_open.rs             sum open units
│   ├── ensure_balance.rs       find_or_create balance row
│   ├── lock_balance.rs         SELECT ... FOR UPDATE by id
│   ├── locked_balance.rs       ensure + lock
│   ├── locked_claim.rs         lock claim row
│   └── unpack.rs               laravel::Error -> LedgerError
└── support/
    ├── normalize/*             trim/length/timestamp normalization
    └── types/*                 input and result types
```

## Data model

### `jambubiji_balances`

| Column | Type | Notes |
| --- | --- | --- |
| `id` | id | PK |
| `item` | string | opaque key |
| `location` | string | opaque key |
| `quantity` | integer, default 0 | never negative |
| `created_at`, `updated_at` | timestamps | |

Unique `(item, location)`. Source: `database/migrations/2026_12_11_000000_create_balances_table.rs`.

### `jambubiji_claims`

| Column | Type | Notes |
| --- | --- | --- |
| `id` | id | PK |
| `item`, `location` | string | |
| `quantity` | integer | held units |
| `consumed` | integer, default 0 | |
| `released` | integer, default 0 | |
| `starts_at`, `ends_at` | timestamp | `[starts_at, ends_at)` |
| `status` | string | held/expired/consumed/released |
| `owner` | string | opaque |
| `reference` | nullable string | |
| `idempotency_key` | nullable string, unique | |
| timestamps | | |

Indexes: `(item, location, status)`, `(owner)`.
Source: `database/migrations/2026_12_11_000001_create_claims_table.rs`.

### `jambubiji_movements`

| Column | Type | Notes |
| --- | --- | --- |
| `id` | id | PK |
| `item`, `location` | string | |
| `quantity` | integer | signed |
| `kind` | string | opaque |
| `reference` | nullable string | |
| `claim_id` | nullable integer | set by consume |
| `pair_id` | nullable integer | links transfer legs |
| `idempotency_key` | nullable string, unique | |
| `created_at` | timestamp | no `updated_at` |

Indexes: `(item, location, id)`, `(item, id)`, `(created_at)`.
Source: `database/migrations/2026_12_11_000002_create_movements_table.rs`.

## Transaction and lock matrix

| Operation | Transaction | Locks | Notes |
| --- | --- | --- | --- |
| `apply` | yes | balance row `lock_for_update`; existing movement by key when replaying | negative delta checks `active_claims(now)` |
| `transfer` | yes | both balances in PK order; existing movement by key | checks source `active_claims(now)`; creates two movements |
| `claim` | yes | balance row; existing claim by key | checks `overlapping_claims` peak headroom |
| `consume` | yes | claim row, then balance row; existing movement by key | accepts Held/Expired |
| `release` | yes | claim row | no movement |
| `expire_claims` | yes | matching held claims `lock_for_update` | bulk status update |
| reads | no | none | `get_claim`, `claims`, `available*`, `balance`, `movements`, `balance_for`, `balances_for` |

## Availability math

- `active_claims` selects held claims where `starts_at <= at < ends_at`.
- `overlapping_claims` selects held claims where `starts_at < end && ends_at > start`.
- `sum_open` sums `claim.open()` with saturating add.
- `headroom` builds a sweep line over boundary events (`+open` at start, `-open` at end), tracks
  peak active units, and returns `max(balance - peak, 0)`.
- Boundaries are half-open: end == next start does not overlap.

Sources: `src/services/ledger/active_claims.rs`, `src/services/ledger/overlapping_claims.rs`, `src/services/ledger/sum_open.rs`, `src/services/ledger/headroom.rs`.

## Idempotency

- Keys are trimmed; empty becomes `None`; max 191 bytes.
- `apply`: compares item/location/quantity/kind/reference, and requires no claim_id/pair_id.
- `transfer`: compares outgoing row (item, from, -quantity, kind, reference, no claim, pair_id
  present) and loads incoming by `pair_id`.
- `claim`: compares item/location/quantity/owner/starts_at/ends_at/reference.
- `consume`: compares claim_id/quantity/kind/reference on the movement.
- `release`: no key; cumulative `released_total` gives idempotence.
- Movement/claim idempotency keys are unique per table. Namespace keys by operation.

## Events

Only `apply` dispatches:

```text
LedgerEntryPosted { movement_id, item, location, quantity }
```

It is dispatched after the transaction commits (`src/services/ledger/apply.rs:111-120`). A listener failure surfaces as
`LedgerError::Database` after the write committed.

## Integration surface

`src/integration.rs` defines `LedgerOwner`, `HasLedgerAccount`, owner column constants, and
`ledger_owner_column(table)`. `src/services/ledger/integration.rs` resolves the owner key and reads
balances. There is no foreign key and no consumer table read.

## Invariants

- Balance quantity never below zero.
- Claim quantity positive; interval starts before ends.
- `consumed + released <= quantity`.
- Every balance change writes a movement (transfer writes two).
- Availability is derived, not stored.
- Writes lock rows before mutation; transfer locks in PK order.
- Timestamps normalized to whole seconds.
