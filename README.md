<!--
Suggested GitHub repository description (copy into the "Description" field):
Open-source Soroban contract registry + example fixtures that power the SorobanScope event indexer and explorer.

Suggested GitHub topics (copy into the "Topics" field):
stellar, soroban, smart-contracts, rust, stellar-network, blockchain, web3, dapp, event-indexer, defi
-->

# SorobanScope Contracts

> On-chain registry and example fixtures for [SorobanScope](https://github.com/sorobanscope) — an open-source event indexer, decoder and explorer for Soroban.

[![CI](https://github.com/sorobanscope/sorobanscope-contracts/actions/workflows/ci.yml/badge.svg)](https://github.com/sorobanscope/sorobanscope-contracts/actions/workflows/ci.yml)
[![License: Apache-2.0](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](./LICENSE)

---

## The problem

Every Soroban team rebuilds the same indexer. They poll `getEvents`, decode raw XDR `ScVal`s by hand, and keep a cursor per contract. There is no shared, open directory that says *"here are the contracts that want to be indexed, and here is what they emit."* SorobanScope fixes that with three pieces, and this repository is the on-chain one: a **registry** anyone can write to, plus **example contracts** used as decoder fixtures.

## Why Stellar / Soroban specifically

- Soroban's `getEvents` RPC returns *structured* events with topics and data, but the wire format is XDR. Decoding it needs the contract's **spec** — which Soroban embeds in the Wasm and exposes through the host. That makes Soroban well suited to a generic decoder.
- The **contract spec v0** (`#[contractevent]`) is standardised, so a single decoder can serve every contract.
- RPC only retains a bounded ledger window, so a durable indexer (with a cursor) is genuinely useful rather than a nice-to-have.

## Architecture

```mermaid
flowchart LR
    subgraph chain [Stellar testnet]
        REG[Registry contract]
        EX1[counter fixture]
        EX2[token-events fixture]
    end

    subgraph backend [sorobanscope-api]
        IDX[Event indexer]
        DEC[Spec-based decoder]
        DB[(Postgres)]
        WH[Webhook dispatcher]
    end

    subgraph frontend [sorobanscope-web]
        UI[Next.js explorer]
    end

    REG -- "list() -> indexed contracts" --> IDX
    EX1 -- "getEvents(cursor)" --> IDX
    EX2 -- "getEvents(cursor)" --> IDX
    IDX --> DEC --> DB
    DB --> UI
    WH --> DB
    DB --> WH
    WH -- "HMAC-signed POST" --> USER[Consumer endpoint]
    UI -- "register / update / transfer" --> REG

    classDef c fill:#0f172a,stroke:#38bdf8,color:#e2e8f0;
    class REG,EX1,EX2 c;
```

## Contracts

| Crate | Path | Purpose |
| --- | --- | --- |
| `sorobanscope-registry` | [`contracts/registry`](./contracts/registry) | Public directory of contracts to index. Pays an optional SAC fee, emits events on every state change, verifies the claimed Wasm hash where the SDK allows it. |
| `sorobanscope-counter` | [`contracts/examples/counter`](./contracts/examples/counter) | Tiny fixture that emits `Vec`, single-value, empty and `String` payloads. |
| `sorobanscope-token-events` | [`contracts/examples/token-events`](./contracts/examples/token-events) | Fixture that moves value through the **Stellar Asset Contract (SAC)** and emits a struct/enum/`Vec<i128>`/`Address` payload. |

### Registry interface

| Function | Auth | Emits |
| --- | --- | --- |
| `initialize(admin, fee_token, fee_amount)` | `admin` | `Initialized` |
| `register(owner, contract_id, name, source_url, wasm_hash) -> u32` | `owner` | `Registered` |
| `update(owner, id, name, source_url, wasm_hash)` | `owner` | `Updated` |
| `set_active(owner, id, active)` | `owner` | `Updated` |
| `transfer_ownership(current_owner, id, new_owner)` | `current_owner` | `OwnershipTransferred` |
| `set_fee(admin, fee_token, fee_amount)` | `admin` | `FeeChanged` |
| `get(id)` / `count()` / `list(start, limit)` / `admin()` / `fee()` | — | — |

Storage keys: `Admin`, `FeeToken`, `FeeAmount`, `NextId` (instance) and `Entry(u32)` (persistent, TTL-extended to ~180 days).
Errors: `NotInitialized`, `AlreadyInitialized`, `NotFound`, `Unauthorized`, `EmptyName`, `NameTooLong`, `UriTooLong`, `NotOwner`, `SameOwner`, `InvalidFee`, `Overflow`.

### Wasm-hash verification (documented limitation)

`soroban-sdk` 30.0.0 exposes **no host function to read another contract's executable hash**, so the registry cannot cryptographically verify a claimed hash on-chain. It stores the *claimed* hash and emits it so it is publicly auditable. Off-chain tooling (the deploy script and the SorobanScope indexer, via RPC) cross-checks the claimed hash against the on-chain Wasm. See [`contracts/registry/src/lib.rs`](./contracts/registry/src/lib.rs) for the full note.

## Quickstart

```bash
# 1. install the wasm target and toolchain
rustup target add wasm32v1-none

# 2. build every contract to Wasm
make build

# 3. run the unit tests
make test

# 4. lint (clippy, warnings denied) + format check
make lint

# 5. deploy + initialize on testnet (writes deployments/testnet.json)
make deploy-testnet
```

> Requires the [Stellar CLI](https://developers.stellar.org/docs/tools/developer-tools/cli/stellar-cli) `>= 30.0.0`.

## Testnet contract IDs

Committed in [`deployments/testnet.json`](./deployments/testnet.json).

| Contract | ID |
| --- | --- |
| registry | `CBLDZCP2KRL5HZCFTK3SLZBEP7DBY7WRG6VXJFVTKQKNFA3CFG7U63LQ` |
| counter | `CC44KTUVSOBTO24OXDAHLYAWLFIXBRQZVWYEG4FMBWPUZ3M55BJ2XASJ` |
| token-events | `CAXHLLPH6NUGJ2GZCUYRHJT32TJX6MXK32V6T3NCFZ3B3ZWUQSCFQQIZ` |
| test token (SAC) | `CAVK3LOCQBQPUHOEQQLWWDIOPWEEAET53VBXEICEVDP3UUNHCEA5SL43` |

Useful links ([stellar.expert](https://stellar.expert/explorer/testnet)):

- registry — https://stellar.expert/explorer/testnet/contract/CBLDZCP2KRL5HZCFTK3SLZBEP7DBY7WRG6VXJFVTKQKNFA3CFG7U63LQ
- counter — https://stellar.expert/explorer/testnet/contract/CC44KTUVSOBTO24OXDAHLYAWLFIXBRQZVWYEG4FMBWPUZ3M55BJ2XASJ
- token-events — https://stellar.expert/explorer/testnet/contract/CAXHLLPH6NUGJ2GZCUYRHJT32TJX6MXK32V6T3NCFZ3B3ZWUQSCFQQIZ
- test token (SAC) — https://stellar.expert/explorer/testnet/contract/CAVK3LOCQBQPUHOEQQLWWDIOPWEEAET53VBXEICEVDP3UUNHCEA5SL43

## Screenshots

> Replace these placeholders with real captures.

| | |
| --- | --- |
| ![Registry registration](docs/images/tx-success.png) | ![Decoded events](docs/images/decoded-events.png) |

## Roadmap

- [x] Registry with SAC-paid registration and typed events
- [x] Example fixtures covering varied event shapes
- [x] Deploy + initialize script writing `deployments/<network>.json`
- [x] TypeScript bindings generated into the api/web repos (`make bindings`)
- [ ] On-chain Wasm-hash verification once the host exposes an executable-hash function
- [ ] Registry search by name / source URL
- [ ] Multi-admin role with transferable admin
- [ ] Fee escalation and refund policy

## Contributing

See [`CONTRIBUTING.md`](./CONTRIBUTING.md). A backlog of well-scoped issues lives in [`ISSUES.md`](./ISSUES.md).

## License

Apache-2.0 — see [`LICENSE`](./LICENSE).
