# Errors and pitfalls

## Error matrix

| Variant | When | Retry |
| --- | --- | --- |
| `InvalidItem` | item empty or > 191 bytes | Fix key |
| `InvalidLocation` | location empty or > 191 bytes | Fix key |
| `InvalidKind` | kind empty or > 64 bytes | Fix key |
| `InvalidOwner` | owner empty or > 255 bytes | Fix key |
| `InvalidReference` | reference > 255 bytes | Fix value |
| `InvalidKey` | idempotency key > 191 bytes | Fix key |
| `InvalidQuantity(i64)` | zero/negative where positive required, or bad release total | Fix quantity |
| `InvalidInterval` | `start >= end` | Fix interval |
| `SameLocation(String)` | transfer from == to | Fix locations |
| `BalanceNotFound(String,String)` | locked row disappeared | Investigate store integrity |
| `InsufficientBalance(item,loc,requested,available)` | balance minus active/peak claims cannot cover | Recompute availability; shrink, wait, or reject |
| `ClaimNotFound(i64)` | no claim row, or non-positive release ID | Re-read ID |
| `ClaimClosed(i64,status)` | consume on consumed/released claim | Re-read claim |
| `ClaimOverConsumed(id,requested,open)` | consume exceeds open units | Re-read claim |
| `ClaimOverReleased(id,requested,releasable)` | release total exceeds `quantity-consumed` | Re-read claim |
| `MovementNotFound(i64)` | replayed transfer missing paired movement | Investigate store integrity |
| `KeyConflict(String)` | same key, different payload | New key or correct payload |
| `QuantityOverflow` | i64 overflow | Investigate quantities |
| `InvalidCursor(i64)` | cursor <= 0 | Use last row ID from previous page |
| `Database(laravel::Error)` | driver/framework/listener error | See notes below |

## Operation to errors

- `apply`: InvalidItem/Location/Kind/Reference/Key, InvalidQuantity, InsufficientBalance,
  QuantityOverflow, KeyConflict, Database.
- `transfer`: above plus SameLocation, MovementNotFound, BalanceNotFound.
- `claim`: InvalidItem/Location/Owner/Reference/Key, InvalidQuantity, InvalidInterval,
  InsufficientBalance, KeyConflict, Database.
- `get_claim`: Database only (`None` for missing).
- `claims`: InvalidItem/Location/Owner, InvalidInterval, InvalidCursor, Database.
- `expire_claims`: Database.
- `release`: ClaimNotFound, InvalidQuantity, ClaimOverReleased, Database.
- `consume`: InvalidKind/Reference/Key, InvalidQuantity, ClaimNotFound, ClaimClosed,
  ClaimOverConsumed, InsufficientBalance, QuantityOverflow, KeyConflict, Database.
- `available` / `balance`: InvalidItem/Location, Database.
- `available_between`: InvalidItem/Location, InvalidInterval, Database.
- `movements`: InvalidItem/Location/Kind, InvalidInterval, InvalidCursor, Database.
- `balance_for` / `balances_for`: InvalidLocation (+ item validation through balance path), Database.

## Pitfalls

1. **Same idempotency key, different payload.** Returns `KeyConflict`. Keys are compared against the
   stored item/location/quantity/kind/reference/claim/owner/interval, not just presence.
2. **Transfer key identity.** The key sits on the outgoing movement. A "same key, different
   destination" retry cannot be distinguished; use a transfer-unique key.
3. **Apply listener failure after commit.** `apply` dispatches `LedgerEntryPosted` after the
   transaction commits. A listener error becomes `Database`, but the balance and movement are
   already written. Retry with the same key to get the committed result.
4. **Only `apply` dispatches an event.** `transfer`, `claim`, `consume`, `release`, and
   `expire_claims` do not dispatch `LedgerEntryPosted`.
5. **Future claims do not block physical moves.** `apply` negative and `transfer` check active
   claims at `now`. If a wrapper must protect a future promise, it must keep units out of
   circulation itself.
6. **`expire_claims` is not a release.** It marks status `Expired` for bookkeeping. It does not
   change balance or open units. Expired windows already do not count in availability.
7. **Expired claims can still be consumed.** `consume` accepts `Held` and `Expired`. A late pickup
   works; a wrapper that must forbid it needs its own policy check.
8. **`release` total is cumulative.** Passing `2` twice does not release 4. It releases up to 2
   total and the second call is a no-op.
9. **Timestamp truncation.** Timestamps are truncated to whole seconds. A 500ms interval becomes
   zero length and fails as `InvalidInterval`.
10. **`balances_for` returns ID order.** Do not assume the result matches the owners slice order.
11. **No cross-package foreign key.** `ledger_owner_column` stores an opaque string. The ledger does
    not validate that the owner exists in a consumer table.
12. **Movement log is append-only.** There is no delete or edit operation. Corrections are new
    movements (apply/transfer) recorded by the wrapper.
13. **`Database` is opaque.** The inner `laravel::Error` carries driver detail; the enum does not
    expose SQL codes. Map by variant, log the inner error.
