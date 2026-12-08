# Security Policy

## Supported versions

SorobanScope Contracts is pre-1.0. Security fixes are applied to the `main` branch.

| Version | Supported |
| --- | --- |
| `main` | :white_check_mark: |
| `0.1.x` | :white_check_mark: |

## Reporting a vulnerability

**Please do not open a public issue for security problems.**

Report privately via GitHub's [Security Advisories](https://github.com/sorobanscope/sorobanscope-contracts/security/advisories/new) or email the maintainers. Include:

- a description of the issue and its impact,
- steps to reproduce (a failing test is ideal),
- the affected contract / function,
- any suggested fix.

We aim to acknowledge reports within 72 hours and to publish a fix or mitigation as quickly as possible. We will credit reporters unless you ask to stay anonymous.

## Scope

In scope:

- The `sorobanscope-registry` contract (auth, fee handling, storage, TTLs).
- The example fixture contracts.

Out of scope:

- The [SorobanScope API and web](https://github.com/sorobanscope) — report those in their own repositories.
- Issues that require a compromised deployer key.
- Gas/DoS findings that are inherent to Soroban's resource model.

## Known limitations

- `soroban-sdk` 30.0.0 does not expose a host function to read another contract's executable hash, so the registry **cannot** verify a claimed Wasm hash on-chain. Hashes are stored as claims and cross-checked off-chain. See the README.
