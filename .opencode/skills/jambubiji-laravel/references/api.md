# API

Public surface of `jambubiji-laravel` `0.1.1` (`0a27b6d`).

## Crate and provider

| Item | Value | Source |
| --- | --- | --- |
| Package | `jambubiji-laravel` 0.1.1 | `Cargo.toml:1-3` |
| Library | `jambubiji_laravel` | `Cargo.toml:23-24` |
| Provider | `JambubijiServiceProvider` | `src/provider.rs:10-18` |
| Migrations | package `database/migrations` via `laravel::db::migrations!` | `src/provider.rs:4-15` |
| Discovery | `app.discover(env!("CARGO_CRATE_NAME"))` | `src/provider.rs:16-16` |
| Ledger service | `Ledger` singleton | `src/services/ledger/mod.rs:36-49` |

`Ledger::new()` builds a stateless handle; the database holds the state.

## Public exports

From [`src/lib.rs:70-82`](../../../../src/lib.rs#L70-L82):

- Errors: `LedgerError`, `LedgerResult`
- Event: `LedgerEntryPosted`
- Integration: `HasLedgerAccount`, `LEDGER_ACCOUNT_TABLE`, `LEDGER_OWNER_COLUMN`,
  `LEDGER_OWNER_MAX_BYTES`, `LedgerOwner`, `ledger_owner_column`
- Models: `Balance`, `Claim`, `ClaimStatus`, `Movement`
- Provider: `JambubijiServiceProvider`
- Service: `Ledger`
- Types: `ApplyResult`, `ApplyStock`, `ClaimQuery`, `ClaimStock`, `ConsumeClaim`, `ConsumeResult`,
  `MovementQuery`, `ReleaseClaim`, `TransferResult`, `TransferStock`

## Ledger methods

| Method | Signature | Returns | Notes |
| --- | --- | --- | --- |
| `apply` | `(&self, change: ApplyStock)` | `LedgerResult<ApplyResult>` | Signed delta; negative checks claims active at `now`; dispatches `LedgerEntryPosted` after commit |
| `transfer` | `(&self, transfer: TransferStock)` | `LedgerResult<TransferResult>` | Moves between two locations of one item; locks balances in key order; two movements linked by `pair_id` |
| `claim` | `(&self, claim: ClaimStock)` | `LedgerResult<Claim>` | Holds capacity on `[starts_at, ends_at)`; does not change balance |
| `get_claim` | `(&self, claim_id: i64)` | `LedgerResult<Option<Claim>>` | Read only |
| `claims` | `(&self, query: ClaimQuery)` | `LedgerResult<Vec<Claim>>` | Newest first, ID-paged |
| `expire_claims` | `(&self, at: Timestamp)` | `LedgerResult<u64>` | Marks overdue `Held` claims `Expired`; no movement |
| `release` | `(&self, release: impl Into<ReleaseClaim>)` | `LedgerResult<Claim>` | Frees open units; no movement; accepts `i64` |
| `consume` | `(&self, input: ConsumeClaim)` | `LedgerResult<ConsumeResult>` | Lowers balance and claim open units; writes movement |
| `available` | `(&self, item: &str, location: &str, at: Timestamp)` | `LedgerResult<i64>` | Derived, clamped to zero |
| `available_between` | `(&self, item: &str, location: &str, start: Timestamp, end: Timestamp)` | `LedgerResult<i64>` | Peak concurrency on interval |
| `balance` | `(&self, item: &str, location: &str)` | `LedgerResult<Option<Balance>>` | Stored row or `None` |
| `movements` | `(&self, query: MovementQuery)` | `LedgerResult<Vec<Movement>>` | Newest first, ID-paged |
| `balance_for` | `(&self, owner: &impl HasLedgerAccount, location: &str)` | `LedgerResult<Option<Balance>>` | Resolves owner key then reads balance |
| `balances_for` | `(&self, owners: &[LedgerOwner], location: &str)` | `LedgerResult<Vec<Balance>>` | One query; balance ID order |

Sources: `src/services/ledger/*.rs`.

## Input types

### `ApplyStock`

```rust
ApplyStock::new(item, location, delta, kind)
    .reference(reference)
    .idempotency_key(key)
```

- `delta == 0` => `InvalidQuantity`.
- Negative delta checks available at `now` (balance minus active held claims).
- Positive delta adds stock; creates balance row on first use.

Source: [`src/support/types/apply_stock.rs`](../../../../src/support/types/apply_stock.rs).

### `TransferStock`

```rust
TransferStock::new(item, from, to, quantity)
    .kind(kind)           // default "transfer"
    .reference(reference)
    .idempotency_key(key)
```

- `quantity <= 0` => `InvalidQuantity`. Same location => `SameLocation`.
- Checks source availability at `now`.
- Locks balances in primary-key order.
- Writes outgoing (`-quantity`) then incoming (`+quantity`) and links them with `pair_id`.
- Idempotency key is stored on the outgoing movement.

Source: [`src/support/types/transfer_stock.rs`](../../../../src/support/types/transfer_stock.rs).

### `ClaimStock`

```rust
ClaimStock::new(item, location, quantity, starts_at, ends_at, owner)
    .reference(reference)
    .idempotency_key(key)
```

- `quantity <= 0` => `InvalidQuantity`.
- Interval is truncated to whole seconds; `starts_at >= ends_at` after truncation => `InvalidInterval`.
- Locks balance and checks peak headroom on the interval.

Source: [`src/support/types/claim_stock.rs`](../../../../src/support/types/claim_stock.rs).

### `ReleaseClaim`

```rust
ReleaseClaim::new(claim_id).released_total(total)
// or: ledger.release(claim_id)
```

- `released_total` is cumulative. `None` means release every open unit.
- A total below or equal to already released is idempotent (returns unchanged claim).
- A total above `quantity - consumed` => `ClaimOverReleased`.
- No movement is written.

Source: [`src/support/types/release_claim.rs`](../../../../src/support/types/release_claim.rs).

### `ConsumeClaim`

```rust
ConsumeClaim::new(claim_id, quantity)
    .kind(kind)           // default "consume"
    .reference(reference)
    .idempotency_key(key)
```

- `quantity <= 0` => `InvalidQuantity`.
- Claim must be `Held` or `Expired`; `Consumed`/`Released` => `ClaimClosed`.
- More than open units => `ClaimOverConsumed`.
- Lowers balance and claim together; writes a negative movement with `claim_id`.

Source: [`src/support/types/consume_claim.rs`](../../../../src/support/types/consume_claim.rs).

### `ClaimQuery`

```rust
ClaimQuery::new()
    .item(item)
    .location(location)
    .owner(owner)
    .status(ClaimStatus::Held)
    .overlapping(start, end)
    .before(id)
    .limit(n) // clamped 1..100, default 50
```

Overlap filter: `starts_at < end && ends_at > start`.
Source: [`src/support/types/claim_query.rs`](../../../../src/support/types/claim_query.rs).

### `MovementQuery`

```rust
MovementQuery::new()
    .item(item)
    .location(location)
    .kind(kind)
    .from(at)       // inclusive
    .to(at)         // exclusive
    .between(start, end)
    .before(id)
    .limit(n) // clamped 1..100, default 50
```

`from >= to` => `InvalidInterval`. Timestamps truncated to whole seconds.
Source: [`src/support/types/movement_query.rs`](../../../../src/support/types/movement_query.rs).

## Result types

| Type | Fields | Source |
| --- | --- | --- |
| `ApplyResult` | `balance: Balance`, `movement: Movement` | `src/support/types/apply_result.rs` |
| `TransferResult` | `source: Balance`, `destination: Balance`, `outgoing: Movement`, `incoming: Movement` | `src/support/types/transfer_result.rs` |
| `ConsumeResult` | `claim: Claim`, `movement: Movement` | `src/support/types/consume_result.rs` |

## Models

### `Balance` (`jambubiji_balances`)

Fields: `id`, `item`, `location`, `quantity` (default 0), `created_at`, `updated_at`.
Unique `(item, location)`. Source: [`src/models/balance.rs`](../../../../src/models/balance.rs).

### `Claim` (`jambubiji_claims`)

Fields: `id`, `item`, `location`, `quantity`, `consumed` (default 0), `released` (default 0),
`starts_at`, `ends_at`, `status`, `owner`, `reference`, `idempotency_key`, `created_at`,
`updated_at`.

Method: `open() -> i64` returns `max(quantity - consumed - released, 0)`.
Source: [`src/models/claim.rs`](../../../../src/models/claim.rs).

### `ClaimStatus`

`Held`, `Expired`, `Consumed`, `Released` (serde `snake_case`, `as_str()`).
Source: [`src/models/claim.rs:6-30`](../../../../src/models/claim.rs#L6-L30).

### `Movement` (`jambubiji_movements`)

Fields: `id`, `item`, `location`, `quantity` (signed), `kind`, `reference`, `claim_id`,
`pair_id`, `idempotency_key`, `created_at`.
Source: [`src/models/movement.rs`](../../../../src/models/movement.rs).

## Event

`LedgerEntryPosted { movement_id, item, location, quantity }` derives `laravel::event::Event`.
Dispatched by `apply` after commit only.
Source: [`src/events.rs`](../../../../src/events.rs), [`src/services/ledger/apply.rs:111-120`](../../../../src/services/ledger/apply.rs#L111-L120).

## Consumer integration

- `LedgerOwner::new(value)` / `as_str()` / `From<String|&str|LedgerOwner>`.
- `HasLedgerAccount::ledger_owner(&self) -> Option<LedgerOwner>`.
- `ledger_owner_column(table)` adds nullable string(191) `ledger_owner` + index.
- Constants: `LEDGER_ACCOUNT_TABLE = "jambubiji_balances"`, `LEDGER_OWNER_COLUMN = "ledger_owner"`,
  `LEDGER_OWNER_MAX_BYTES = 191`.

Source: [`src/integration.rs`](../../../../src/integration.rs).

## Error

`LedgerError` is `#[non_exhaustive]`, derives `thiserror::Error` and `Clone + Debug`, and has no
HTTP status. `From<laravel::Error>` maps to `Database`. See [errors.md](../../../../docs/errors.md).
