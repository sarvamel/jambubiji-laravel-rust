# Contributing

Thanks for helping improve `pisangkempes-laravel`. The crate owns stock levels, the movement ledger, and
holds, so changes should keep the domain small and the tests honest.

## Setup

```sh
just db-up       # PostgreSQL, MySQL, and Redis; optional for the SQLite suite
just setup       # creates playground/.env and a fresh APP_KEY
just migrate
```

If you do not use `just`, run the commands from the `justfile` directly.

## Checks

Run the pull-request checks before opening a pull request:

```sh
just lint
just test
just test-playground
just docs
just publish-dry-run
```

With Docker available, also run:

```sh
just test-pg
just test-mysql
```

## Guidelines

- Keep the package backend-only. Routes, views, and UI belong in applications.
- Keep the invariants: `quantity >= 0`, `reserved >= 0`, `reserved <= quantity`, and one movement per
  quantity change. A change that cannot hold an invariant needs a design discussion first.
- Holds change `reserved`, not `quantity`; only commit takes stock out. Do not record a movement for a
  hold or a release.
- Any change to locking, availability, or expiry needs an integration test that covers the success and
  the failure, including a test where two holds compete for the same units.
- Keep `missing_docs` and the workspace lints clean. Public items need documentation.
- Update `README.md`, `docs/`, and `CHANGELOG.md` when behavior, commands, or the public API change.
- Keep the table prefix. Rust modules separate the model types, but a database has one namespace.
- Do not commit `playground/.env`, database volumes, or `target/`.
- Do not add a `rust-toolchain.toml` that pins an older toolchain. The MSRV is declared in
  `Cargo.toml` and checked by CI.

## Pull requests

Describe the problem, the change, and how you verified it. Include the database engines you tested.
Small, focused pull requests are easiest to review.

By participating, you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md).
