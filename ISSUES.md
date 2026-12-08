# SorobanScope Contracts — Issue Backlog

> **Draft only.** These are scoped issues for maintainers to review and post manually.
> Do **not** treat this file as the tracker; it is a planning document.
> Complexity is a rough size estimate: **Trivial** (hours), **Medium** (a day or two), **High** (several days).

---

### 1. Verify the claimed Wasm hash on-chain when the host exposes an executable-hash function

**Context.** `register` accepts a `wasm_hash` but the SDK 30.0.0 host exposes no way for a contract to read another contract's executable hash, so the value is stored as an unverified *claim*. This is documented, but it is the single biggest correctness gap in the registry.

**Acceptance criteria**
- [ ] When `soroban-sdk` exposes an executable-hash host function, `register`/`update` compare the claimed hash with the deployed contract's hash.
- [ ] A new error variant (`WasmHashMismatch`) is returned on mismatch.
- [ ] Unit test proving a wrong hash is rejected and a correct hash is accepted.
- [ ] README limitation note removed/replaced.

**Files:** `contracts/registry/src/lib.rs`, `contracts/registry/src/error.rs`, `contracts/registry/src/test.rs`, `README.md`
**Complexity:** High

---

### 2. Add `search` over name and source URL

**Context.** `list(start, limit)` is the only read path. Users and the web app need to find a contract by name or repo URL without paging everything.

**Acceptance criteria**
- [ ] `search(needle, start, limit) -> Vec<ContractEntry>` matches a substring against `name` and `source_url`.
- [ ] Case-insensitive matching.
- [ ] Pagination consistent with `list`.
- [ ] Tests: empty needle, no match, match in name, match in URL, `limit` boundary.

**Files:** `contracts/registry/src/lib.rs`, `contracts/registry/src/test.rs`, `README.md`
**Complexity:** Medium

---

### 3. Add an on-chain index of entries by owner

**Context.** Owners cannot currently discover their own entries without scanning. `transfer_ownership` and `update` would also benefit from an owner→entries index.

**Acceptance criteria**
- [ ] `list_by_owner(owner, start, limit) -> Vec<ContractEntry>`.
- [ ] Index updated on `register` and `transfer_ownership`.
- [ ] TTL extended for the index key.
- [ ] Tests for register, transfer, and pagination.

**Files:** `contracts/registry/src/lib.rs`, `contracts/registry/src/storage.rs`, `contracts/registry/src/test.rs`
**Complexity:** Medium

---

### 4. Reject duplicate registrations of the same `contract_id`

**Context.** The same contract can be registered many times, which duplicates indexer work and pollutes the directory.

**Acceptance criteria**
- [ ] `register` rejects a `contract_id` that is already registered (new error `AlreadyRegistered`).
- [ ] A `contract_id -> id` index is stored.
- [ ] Test: second registration of the same address fails; a different address succeeds.

**Files:** `contracts/registry/src/lib.rs`, `contracts/registry/src/storage.rs`, `contracts/registry/src/error.rs`, `contracts/registry/src/test.rs`
**Complexity:** Medium

---

### 5. Test coverage: every error variant in the registry

**Context.** Not all of `RegistryError`'s variants have a dedicated test.

**Acceptance criteria**
- [ ] A test exists for each of `NotInitialized`, `AlreadyInitialized`, `NotFound`, `Unauthorized`, `EmptyName`, `NameTooLong`, `UriTooLong`, `NotOwner`, `SameOwner`, `InvalidFee`, `Overflow`.
- [ ] Boundary tests for `MAX_NAME_LEN` (64) and `MAX_URL_LEN` (256) — exactly at the limit and one over.

**Files:** `contracts/registry/src/test.rs`
**Complexity:** Trivial

---

### 6. Cover the counter fixture's error variants and boundaries

**Context.** `CounterError::Overflow`, `Underflow` and `LabelTooLong` need edge tests at `i128::MAX`/`i128::MIN` and the label length limit.

**Acceptance criteria**
- [ ] `increment` at `i128::MAX` returns `Overflow`; `decrement` at `i128::MIN` returns `Underflow`.
- [ ] `set_label` at exactly 32 bytes succeeds; 33 bytes returns `LabelTooLong`.
- [ ] `increment_by` with a negative amount decrements.

**Files:** `contracts/examples/counter/src/test.rs`
**Complexity:** Trivial

---

### 7. Cover the token-events fixture's auth failures

**Context.** `mint` is admin-only and `transfer`/`burn` require the `from` address to authorize. Only the happy paths are tested.

**Acceptance criteria**
- [ ] `mint` by a non-admin returns `Unauthorized`.
- [ ] `transfer`/`burn` without the `from` signature fails auth.
- [ ] `mint`/`transfer`/`burn` with a non-positive amount return `BadAmount`.

**Files:** `contracts/examples/token-events/src/test.rs`
**Complexity:** Trivial

---

### 8. Assert the emitted event shape in every fixture test

**Context.** Tests exercise function behaviour but never assert the published topics/data, so a regression in event encoding would go unnoticed by the indexer's contract.

**Acceptance criteria**
- [ ] Tests use `env.events().all()` to assert topics + data for `counter` (increment, increment_by, decrement, set, reset, label) and `token-events` (init, transfer, mint, burn, demo).
- [ ] Both a `map`-format and a `single-value`/`vec`-format event are asserted.

**Files:** `contracts/examples/counter/src/test.rs`, `contracts/examples/token-events/src/test.rs`
**Complexity:** Medium

---

### 9. Add a multi-step registry scenario covering the fee + SAC flow end to end

**Context.** There is one scenario test; extend it to a full lifecycle with a non-zero fee, a failed registration (insufficient balance) and a refund-style active toggle.

**Acceptance criteria**
- [ ] Scenario: fund owner, register with a fee, assert admin SAC balance, update, `set_active(false)`, transfer ownership, assert balances/state at each step.
- [ ] Registration with an un-funded owner fails cleanly through the SAC.

**Files:** `contracts/registry/src/test.rs`
**Complexity:** Medium

---

### 10. Add a `Counter`/`TokenEvents` deploy-and-invoke smoke test using the native testutils snapshot

**Context.** Catch integration regressions between the contract interface and generated clients without hitting a network.

**Acceptance criteria**
- [ ] A test registers the contract, walks the client through every entry point, and asserts storage state.
- [ ] Runs as part of `make test`.

**Files:** `contracts/examples/counter/src/test.rs`, `contracts/examples/token-events/src/test.rs`
**Complexity:** Medium

---

### 11. Make the registration fee refundable on deregistration

**Context.** A paid registration is permanent; there is no path back. Add `deregister(owner, id)` that flips `active=false` and (optionally) refunds the fee via the SAC.

**Acceptance criteria**
- [ ] `deregister(owner, id)` requires owner auth, sets `active=false`, emits `Deregistered`.
- [ ] If a fee policy is configured, the fee is returned through the SAC.
- [ ] Tests for auth failure and balance-after-refund.

**Files:** `contracts/registry/src/lib.rs`, `contracts/registry/src/events.rs`, `contracts/registry/src/test.rs`
**Complexity:** High

---

### 12. Support a transferable registry admin (two-step handover)

**Context.** `admin` is fixed at `initialize`. Rotating it (e.g. a multisig) requires a contract upgrade.

**Acceptance criteria**
- [ ] `set_admin(admin, new_admin)` guarded by the current admin's auth.
- [ ] Emits `AdminChanged`.
- [ ] Tests: non-admin rejected, admin rotated, old admin can no longer `set_fee`.

**Files:** `contracts/registry/src/lib.rs`, `contracts/registry/src/events.rs`, `contracts/registry/src/test.rs`
**Complexity:** Medium

---

### 13. Emit an event when an entry's `active` flag flips

**Context.** `set_active` currently reuses the `Updated` event, which the indexer cannot distinguish from a metadata edit.

**Acceptance criteria**
- [ ] A dedicated `ActiveChanged { id, contract_id, active }` event.
- [ ] Indexer can filter on it by event name.
- [ ] Test asserts the new event and that `Updated` is no longer emitted by `set_active`.

**Files:** `contracts/registry/src/lib.rs`, `contracts/registry/src/events.rs`, `contracts/registry/src/test.rs`
**Complexity:** Trivial

---

### 14. Add CI caching and a `make check` aggregate target

**Context.** CI recompiles the registry dependency graph from scratch; a single `make check` reduces contributor friction.

**Acceptance criteria**
- [ ] `make check` runs `fmt-check`, `lint`, `test`, `build`.
- [ ] CI uses `Swatinem/rust-cache` and a `make check`-based job.
- [ ] Workflow documented in `CONTRIBUTING.md`.

**Files:** `Makefile`, `.github/workflows/ci.yml`, `CONTRIBUTING.md`
**Complexity:** Trivial

---

### 15. Publish the registry's event schemas as JSON for the decoder

**Context.** The SorobanScope decoder reads the spec from Wasm, but a checked-in, human-readable event schema makes the API's fixtures and the docs easier to keep in sync.

**Acceptance criteria**
- [ ] A `scripts/export-spec.sh` that fetches the spec (via `stellar contract bindings` / Wasm) and writes `spec/<contract>.json`.
- [ ] Committed spec files for registry, counter, token-events.
- [ ] Documented in the README.

**Files:** `scripts/export-spec.sh`, `spec/`, `README.md`
**Complexity:** Medium

---

### 16. Add property/fuzz tests for `validate_metadata`

**Context.** Name/URL validation is a security-relevant boundary. Property tests would catch unicode/length edge cases.

**Acceptance criteria**
- [ ] A `proptest`/`quickcheck` style test generates random strings and asserts validation never panics and respects the length limits.
- [ ] Runs under `make test`.

**Files:** `contracts/registry/Cargo.toml`, `contracts/registry/src/test.rs`
**Complexity:** Medium

---

### 17. Document gas/instruction cost of `list` and add a hard cap

**Context.** `list` iterates up to `count`; a large `limit` is a DoS vector for callers.

**Acceptance criteria**
- [ ] `limit` is clamped to a `MAX_PAGE` constant.
- [ ] README documents the cap and estimated cost.
- [ ] Test asserts the clamp.

**Files:** `contracts/registry/src/lib.rs`, `contracts/registry/src/test.rs`, `README.md`
**Complexity:** Trivial

---

### 18. Add a `deploy-futurenet.sh` variant and document futurenet

**Context.** Contributors may want an ephemeral network without polluting testnet.

**Acceptance criteria**
- [ ] `scripts/deploy-futurenet.sh` (or a `NETWORK` param) deploys to futurenet.
- [ ] `make deploy-futurenet` target.
- [ ] README quickstart covers it.

**Files:** `scripts/`, `Makefile`, `README.md`
**Complexity:** Trivial

---

### 19. Emit `lib` version metadata in registry events for decoder compatibility

**Context.** As the registry interface evolves, the decoder needs to know which spec version produced an event.

**Acceptance criteria**
- [ ] A `version()` view function returning a semver string.
- [ ] Events include the version (or the deploy script records it in `deployments/*.json`).
- [ ] README documents the compatibility contract.

**Files:** `contracts/registry/src/lib.rs`, `scripts/deploy-testnet.sh`, `README.md`
**Complexity:** Medium

---

### 20. Add a Docker-based reproducible build

**Context.** Wasm reproducibility matters for the published hash. A pinned toolchain container makes builds deterministic.

**Acceptance criteria**
- [ ] A `Dockerfile` pinning the Rust toolchain + Stellar CLI version.
- [ ] `make build-docker` produces the same Wasm hash as a local `make build`.
- [ ] Documented in the README.

**Files:** `Dockerfile`, `Makefile`, `README.md`
**Complexity:** Medium

---

### 21. Fail the deploy script if a contract hash already exists under a different name

**Context.** Re-running `deploy-testnet.sh` can silently create duplicate entries.

**Acceptance criteria**
- [ ] The script checks the registry for an existing entry with the same `contract_id` and skips/updates instead of re-registering.
- [ ] Idempotent re-runs produce the same `deployments/<network>.json`.

**Files:** `scripts/deploy-testnet.sh`
**Complexity:** Medium

---

### 22. Add rustdoc examples that compile

**Context.** The public contract API lacks runnable examples; `cargo test --doc` would guard against doc rot.

**Acceptance criteria**
- [ ] Doc examples on `register`, `update`, `transfer_ownership` and the fixture entry points.
- [ ] `cargo test --doc` passes and is part of `make test`.

**Files:** `contracts/registry/src/lib.rs`, `contracts/examples/*/src/lib.rs`, `Makefile`
**Complexity:** Medium

---

### 23. Add a `Makefile` target that verifies `deployments/testnet.json` matches the on-chain Wasm hashes

**Context.** The committed deployment file could drift from what is actually deployed.

**Acceptance criteria**
- [ ] `make verify-deployments` recomputes each Wasm hash and compares with the committed file.
- [ ] Non-zero exit on mismatch; runs in CI.

**Files:** `Makefile`, `scripts/verify-deployments.sh`, `.github/workflows/ci.yml`
**Complexity:** Medium

---

### 24. Surface a `ContractEntry` `updated_at_ledger` diff in the `Updated` event

**Context.** Consumers can't tell *what* changed. Emitting before/after values helps the web app show a diff.

**Acceptance criteria**
- [ ] `Updated` includes `previous_name` / `previous_source_url` (or a compact digest).
- [ ] Test asserts the previous values are present.

**Files:** `contracts/registry/src/events.rs`, `contracts/registry/src/lib.rs`, `contracts/registry/src/test.rs`
**Complexity:** Medium

---

### 25. Add `cargo-deny` to CI for license and advisory scanning

**Context.** Rust dependencies should be license- and advisory-checked before release.

**Acceptance criteria**
- [ ] `deny.toml` configuring allowed licenses (Apache-2.0, MIT, ...).
- [ ] CI step running `cargo deny check`.
- [ ] Documented in `CONTRIBUTING.md`.

**Files:** `deny.toml`, `.github/workflows/ci.yml`, `CONTRIBUTING.md`
**Complexity:** Trivial
