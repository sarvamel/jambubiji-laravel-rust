# Architecture

`src/` is grouped by responsibility, and each file holds one implementation. A file that grows a
second type or operation is a misplaced directory, not a longer file. The one exception is
`models/`: only a model stands alone as a file there, and an enum that types a model column lives in
that model's file.

The package is a kernel. It has no console commands, configuration section, schedule, or routes. A
wrapper package adds those and depends on the ledger.

## Tree

```text
src/
├── lib.rs                     module declarations and public re-exports
├── provider.rs                JambubijiServiceProvider: migrations and the Ledger singleton
├── error.rs                   LedgerError and LedgerResult
├── events.rs                  LedgerEntryPosted
├── integration.rs             HasLedgerAccount, LedgerOwner, owner column helpers
├── models/
│   ├── mod.rs
│   ├── balance.rs             Balance
│   ├── claim.rs               Claim and ClaimStatus
│   └── movement.rs            Movement
├── services/
│   ├── mod.rs
│   └── ledger/
│       ├── mod.rs                 Ledger, new(), singleton registration
│       ├── prelude.rs             imports shared by the ledger modules
│       ├── apply.rs               one public operation per file
│       ├── transfer.rs
│       ├── claim.rs
│       ├── claims.rs
│       ├── get_claim.rs
│       ├── release.rs
│       ├── consume.rs
│       ├── available.rs
│       ├── available_between.rs
│       ├── balance.rs
│       ├── movements.rs
│       ├── expire_claims.rs        mark closed claim windows
│       ├── integration.rs          balance_for and balances_for
│       ├── active_claims.rs       shared private helpers
│       ├── ensure_balance.rs
│       ├── headroom.rs
│       ├── lock_balance.rs
│       ├── locked_balance.rs
│       ├── locked_claim.rs
│       ├── overlapping_claims.rs
│       ├── sum_open.rs
│       └── unpack.rs
└── support/
    ├── mod.rs
    ├── normalize/
    │   ├── mod.rs
    │   ├── normalize_idempotency_key.rs  pure: trim, empty becomes None
    │   ├── normalize_item.rs             pure: trim an item key
    │   ├── normalize_kind.rs             pure: trim a movement kind
    │   ├── normalize_location.rs         pure: trim a location key
    │   ├── normalize_owner.rs            pure: trim a claim owner
    │   ├── normalize_reference.rs        pure: trim, empty becomes None
    │   └── normalize_timestamp.rs        pure: cut an interval to whole seconds
    └── types/
        ├── mod.rs
        ├── apply_result.rs               ApplyResult
        ├── apply_stock.rs                ApplyStock
        ├── claim_query.rs                ClaimQuery
        ├── claim_stock.rs                ClaimStock
        ├── consume_claim.rs              ConsumeClaim
        ├── consume_result.rs             ConsumeResult
        ├── movement_query.rs             MovementQuery
        ├── release_claim.rs              ReleaseClaim
        ├── transfer_result.rs            TransferResult
        └── transfer_stock.rs             TransferStock
```

## Rules

- `models/`: one model per file, named after the model in snake_case, with its inherent `impl` in
  the same file. Only a model stands alone here. An enum that types a model column lives in that
  model's file (`ClaimStatus` in `src/models/claim.rs`). A value type the ledger accepts as input lives in
  `support/types/`.
- `services/ledger/`: one public operation per file, named after the operation. A private helper
  shared by several operations gets its own file named after the helper (`src/services/ledger/locked_balance.rs`). A
  helper used by one operation stays in that operation's file (`find_movement` and `locked_pair`
  live in `src/services/ledger/transfer.rs`).
- `support/normalize/`: one small pure function per file. Anything that opens a transaction or locks
  a row belongs to `services/ledger/`, not here.
- `support/types/`: one value type per file. Input types carry their constructors and builders;
  result types group the records an operation returns.
- Module index files (`mod` files) declare modules and re-exports. They hold type declarations and constructors, not
  operations.
- Every module is declared in `src/lib.rs` or its parent module file. An undeclared file is not compiled.

## Where new code goes

| Addition | File |
| --- | --- |
| Model | `src/models/<model>.rs` and `src/models/mod.rs` |
| Enum for a model column | the model's file, next to the field it types |
| Input or result value type | `src/support/types/<type>.rs` and `src/support/types/mod.rs` |
| Ledger operation | `src/services/ledger/<operation>.rs` and its `mod` declaration |
| Pure helper used by more than one layer | `src/support/<concern>/<function>.rs` and the concern module index |
| Database helper used by more than one operation | `src/services/ledger/<helper>.rs` and its `mod` declaration |
| Migration | `database/migrations/` |
| Wrapper command, config, or schedule | the wrapper package, not this crate |

## Adding an operation

A new operation touches four places: the operation file, its `mod` declaration, the prelude if it
shares helpers, and a test in `tests/ledger.rs`. If the operation accepts input or returns a group of
records, it also needs a type in `src/support/types/` and a re-export in `src/lib.rs`.

Keep the operation in one transaction. Lock the rows it reads before it reads them, and lock multiple
balances in primary-key order. Normalize input at the edge, before the transaction, so a validation
error does not open one.

## Adding a wrapper

Put the wrapper in its own crate. It depends on `jambubiji-laravel`, defines its own keys and kinds, and
maps `LedgerError` to its API. It may add models for orders, bookings, assets, suppliers, or recipes,
but it should not add a second quantity source: the ledger's balance and movements stay the only
record of how much stock exists and why.
