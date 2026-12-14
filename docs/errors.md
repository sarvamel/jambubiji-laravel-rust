# Errors

`LedgerError` is the only error type the ledger returns. It derives `thiserror::Error`, is
`#[non_exhaustive]`, and carries no HTTP status or response body. A wrapper package maps the
variants to the statuses and messages its API uses.

The enum lives in [`src/error.rs:10-101`](../src/error.rs#L10-L101). The matching `LedgerResult<T>`
alias is [`src/error.rs:1-2`](../src/error.rs#L1-L2).

## How an error travels

1. Every operation normalizes its input before it opens a transaction
   ([`src/services/ledger/apply.rs:10-19`](../src/services/ledger/apply.rs#L10-L19)). A key that is
   empty, too long, or a quantity that is zero or negative fails here, so a validation error never
   locks a row.
2. The operation runs inside one `db::transaction`. `LedgerError` values travel inside the generic
   `laravel::Error` the transaction carries.
3. `unpack` unwraps the outcome. A `LedgerError` comes back unchanged; anything else becomes
   `LedgerError::Database` ([`src/services/ledger/unpack.rs:3-8`](../src/services/ledger/unpack.rs#L3-L8)).
4. `apply` dispatches `LedgerEntryPosted` after the transaction commits
   ([`src/services/ledger/apply.rs:111-120`](../src/services/ledger/apply.rs#L111-L120)). A failing
   listener surfaces through the same `?` and becomes `LedgerError::Database`, although the write has
   already committed. This is the one case where a returned error does not mean "nothing was
   written".

Because the kernel calls no owner package, it has no nested domain errors. `Database` always means
the framework or the driver, and the inner `laravel::Error` keeps the detail.

## Variants

| Variant | Message | Raised when |
| --- | --- | --- |
| `InvalidItem` | An item key can't be empty or longer than 191 bytes. | `item` trims to empty or exceeds 191 bytes |
| `InvalidLocation` | A location key can't be empty or longer than 191 bytes. | `location` trims to empty or exceeds 191 bytes |
| `InvalidKind` | A movement kind can't be empty or longer than 64 bytes. | `kind` trims to empty or exceeds 64 bytes |
| `InvalidOwner` | A claim owner can't be empty or longer than 255 bytes. | `owner` trims to empty or exceeds 255 bytes |
| `InvalidReference` | A reference can't be longer than 255 bytes. | a non-empty `reference` exceeds 255 bytes |
| `InvalidKey` | An idempotency key can't be longer than 191 bytes. | a non-empty `idempotency_key` exceeds 191 bytes |
| `InvalidQuantity(i64)` | A quantity was zero or negative, or it was `{0}`. | `apply` delta is zero; a claim, transfer, or consume quantity is zero or negative; a negative release total |
| `InvalidInterval` | A time interval needs a start before its end. | a claim, `available_between`, or query interval has `start >= end` |
| `SameLocation(String)` | A transfer needs two different locations, but both were `{0}`. | `TransferStock` names the same location twice |
| `BalanceNotFound(String, String)` | The balance for `{0}` at `{1}` does not exist. | a locked balance disappeared between lookup and lock |
| `InsufficientBalance(item, location, requested, available)` | The balance for `{0}` at `{1}` is `{3}`, but `{2}` were requested. | a negative change, a transfer, or a claim cannot fit next to the active or peak claims |
| `ClaimNotFound(i64)` | Claim `{0}` does not exist. | `consume` or `release` has no row with that ID, or `release` gets a non-positive ID |
| `ClaimClosed(i64, &'static str)` | Claim `{0}` is `{1}`, not held. | `consume` targets a claim that is `consumed` or `released` |
| `ClaimOverConsumed(claim, requested, open)` | Claim `{0}` has `{2}` open units, but `{1}` were requested. | `consume` asks for more than `quantity - consumed - released` |
| `ClaimOverReleased(claim, requested, releasable)` | Claim `{0}` can release at most `{2}` units, but `{1}` were requested. | a release total exceeds `quantity - consumed` |
| `MovementNotFound(i64)` | Movement `{0}` does not exist. | a replayed transfer cannot load the incoming leg its outgoing row points at |
| `KeyConflict(String)` | The idempotency key `{0}` already belongs to a different operation. | the stored row for the key has different item, location, quantity, kind, reference, owner, interval, or claim |
| `QuantityOverflow` | A quantity would overflow. | an addition, subtraction, or negation leaves the `i64` range |
| `InvalidCursor(i64)` | A cursor must be a positive ID, but it was `{0}`. | `ClaimQuery::before` or `MovementQuery::before` receives zero or a negative ID |
| `Database(laravel::Error)` | The ledger store failed: `{0}` | the driver rejects a statement, a lock fails, or an event listener fails |

The exact match on an idempotency key is the block in
[`src/services/ledger/apply.rs:24-48`](../src/services/ledger/apply.rs#L24-L48) for movements and
[`src/services/ledger/claim.rs:31-52`](../src/services/ledger/claim.rs#L31-L52) for claims. A
transfer compares the outgoing leg and requires a non-null `pair_id`
([`src/services/ledger/transfer.rs:34-66`](../src/services/ledger/transfer.rs#L34-L66)).

## Which operation returns what

| Operation | Variants it can return |
| --- | --- |
| `apply` | `InvalidItem`, `InvalidLocation`, `InvalidKind`, `InvalidReference`, `InvalidKey`, `InvalidQuantity`, `InsufficientBalance`, `QuantityOverflow`, `KeyConflict`, `Database` |
| `transfer` | `InvalidItem`, `InvalidLocation`, `InvalidKind`, `InvalidReference`, `InvalidKey`, `InvalidQuantity`, `SameLocation`, `InsufficientBalance`, `QuantityOverflow`, `KeyConflict`, `MovementNotFound`, `BalanceNotFound`, `Database` |
| `claim` | `InvalidItem`, `InvalidLocation`, `InvalidOwner`, `InvalidReference`, `InvalidKey`, `InvalidQuantity`, `InvalidInterval`, `InsufficientBalance`, `KeyConflict`, `Database` |
| `get_claim` | `Database` |
| `claims` | `InvalidItem`, `InvalidLocation`, `InvalidOwner`, `InvalidInterval`, `InvalidCursor`, `Database` |
| `expire_claims` | `Database` |
| `release` | `ClaimNotFound`, `InvalidQuantity`, `ClaimOverReleased`, `Database` |
| `consume` | `InvalidKind`, `InvalidReference`, `InvalidKey`, `InvalidQuantity`, `ClaimNotFound`, `ClaimClosed`, `ClaimOverConsumed`, `InsufficientBalance`, `QuantityOverflow`, `KeyConflict`, `Database` |
| `available` | `InvalidItem`, `InvalidLocation`, `Database` |
| `available_between` | `InvalidItem`, `InvalidLocation`, `InvalidInterval`, `Database` |
| `balance` | `InvalidItem`, `InvalidLocation`, `Database` |
| `movements` | `InvalidItem`, `InvalidLocation`, `InvalidKind`, `InvalidInterval`, `InvalidCursor`, `Database` |
| `balance_for` | `InvalidLocation`, `Database` through `balance` |
| `balances_for` | `InvalidLocation`, `Database` |

`get_claim` returns `Ok(None)` for an unknown ID. `consume` and `release` return `ClaimNotFound`
instead, because they need the row.

## Retry rules

| Situation | Retry |
| --- | --- |
| `apply`, `transfer`, `claim`, `consume` with the same key and payload | Safe. The call returns the current records and the first call's movements |
| Same key, different payload | Do not retry. `KeyConflict` names the key; use a new key or correct the payload |
| `release` with the same cumulative `released_total` | Safe. The call returns the claim unchanged |
| `InsufficientBalance` | Recompute `available` or `available_between`, then decide whether to shrink or wait |
| `ClaimClosed`, `ClaimOverConsumed`, `ClaimOverReleased` | Re-read the claim with `get_claim`; the local copy is stale |
| `InvalidCursor` | Pass the ID of the last row of the previous page |
| `Database` from `apply` | The row may have committed before a listener failed. Retry with the same key or reconcile against the movement log |

Payment or order flows should run their own row write and the ledger call in one
`db::transaction`, or reconcile after a crash. Idempotency keys make the ledger call safe to retry;
they do not make a two-step write atomic.

## Mapping for a wrapper

The kernel does not choose statuses. A common mapping:

| Variant group | Suggested status |
| --- | --- |
| `Invalid*`, `SameLocation`, `InvalidInterval`, `InvalidQuantity`, `InvalidCursor`, `KeyConflict` | 422 |
| `InsufficientBalance`, `ClaimClosed`, `ClaimOverConsumed`, `ClaimOverReleased` | 409 |
| `ClaimNotFound`, `MovementNotFound` | 404 |
| `Database`, `BalanceNotFound`, `QuantityOverflow` | 500 |

`KeyConflict` can also be treated as 409 when the caller is retrying a different payload. Decide
per endpoint and document it in the wrapper.

## What the kernel does not decide

- The meaning of an item, location, kind, or owner key.
- Whether an expired claim may still be consumed. It may, and `expire_claims` is bookkeeping only.
- Whether a future claim should block a physical movement today. It does not; only claims active at
  `now` constrain `apply` and `transfer`.
- The HTTP status, response body, log level, or user message.
