# Contributing to SorobanScope Contracts

Thanks for helping build reusable Soroban infrastructure. This doc covers setup, conventions and the review process.

## Setup

```bash
git clone https://github.com/sorobanscope/sorobanscope-contracts
cd sorobanscope-contracts
rustup target add wasm32v1-none
cargo test          # or: make test
```

You also need the [Stellar CLI](https://developers.stellar.org/docs/tools/developer-tools/cli/stellar-cli) `>= 30.0.0` for `make build` / `make deploy-testnet`.

Useful targets:

| Command | What it does |
| --- | --- |
| `make build` | Build optimized Wasm |
| `make test` | Run unit tests |
| `make lint` | clippy with `-D warnings` |
| `make fmt` | Format |
| `make deploy-testnet` | Deploy + initialize on testnet |
| `make bindings` | Generate TS bindings into the api/web repos |

## Branching

- Fork the repo and branch from `main`.
- Use a descriptive branch name: `feat/registry-search`, `fix/ttl-bump`, `docs/sac-notes`.

## Commit messages (Conventional Commits)

```
<type>(<scope>): <short summary>

[optional body]
[optional footer: Closes #123]
```

Allowed types: `feat`, `fix`, `docs`, `test`, `refactor`, `perf`, `build`, `ci`, `chore`, `revert`.

Examples:

- `feat(registry): add fuzzy name search`
- `fix(counter): reject labels longer than 32 bytes`
- `test(token-events): cover burn auth failure`

## Claiming an issue

1. Browse [`ISSUES.md`](./ISSUES.md) for scoped work.
2. Comment on the issue to claim it and get it assigned.
3. Keep the issue updated if scope changes.

## Pull request checklist

- [ ] Linked to an issue with `Closes #N`.
- [ ] `make test` passes.
- [ ] `make lint` passes (clippy, warnings denied).
- [ ] `make fmt-check` passes.
- [ ] New behaviour is covered by unit tests (happy path, auth failure, boundaries, error variants).
- [ ] Events are emitted for every state change and documented in the README.
- [ ] `require_auth()` is called on privileged / user-specific entry points.
- [ ] No `unwrap()` / `panic!` in contract logic; arithmetic is checked.
- [ ] Docs (README / rustdoc) updated when interfaces change.

## Code guidelines

- No `unwrap()`, `expect()` or `panic!` in contract logic — return typed `#[contracterror]` errors.
- Use checked arithmetic (`checked_add`, `checked_sub`, ...) and map failures to an error variant.
- Extend storage TTLs whenever instance or persistent storage is written.
- Prefer moving value through the **SAC** (`token::TokenClient`, `token::StellarAssetClient`) over custom balances.
- Emit an event (`#[contractevent]`) for every state change.

## Code of conduct

By participating you agree to the [Code of Conduct](./CODE_OF_CONDUCT.md).
