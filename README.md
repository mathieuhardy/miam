# miam

[![Crates.io](https://img.shields.io/crates/v/miam.svg)](https://crates.io/crates/miam)
[![Docs.rs](https://img.shields.io/docsrs/miam)](https://docs.rs/miam)
[![MSRV](https://img.shields.io/badge/MSRV-1.94-blue.svg)](#minimum-supported-rust-version)
[![License: MITNC-1.0](https://img.shields.io/badge/License-MITNC--1.0-green.svg)](https://github.com/mathieuhardy/miam/blob/main/LICENSE)

[![CI](https://github.com/mathieuhardy/miam/actions/workflows/ci.yml/badge.svg)](https://github.com/user/repo/actions)
![Release](https://img.shields.io/github/v/release/mathieuhardy/miam)

> Pure, dependency-light Identity & Access Management logic for Rust: types,
> traits and evaluation rules. **No I/O, no storage, no framework.** You bring
> the implementation.

## Why this crate?

Most IAM crates bundle authentication, storage, HTTP middleware and a specific
database. `miam` does the opposite: it only models the domain and the decision
logic, so you can plug it into any stack (Axum, Actix, gRPC, CLI, WASM...) and
any backend (SQL, LDAP, in-memory, remote service).

## Design principles

- **Pure logic**: no network, no filesystem, no clock, no randomness.
  Everything is injected.
- **Ports only**: the crate defines traits. Implementations live in your code
  or in companion crates.
- **Deterministic**: same input, same decision. Easy to test and to audit.
- **`#![forbid(unsafe_code)]`**.

## Features

TODO

## Installation

```toml
[dependencies]
miam = "0.1"
```

## Quick start

```rust
// TODO:
```

## Documentation

- API reference: [docs.rs/miam](https://docs.rs/miam)
- Guide and concepts: [`docs/`](docs/)
- Examples: [`examples/`](examples/)

## Minimum Supported Rust Version

Rust **1.94** or later. Raising the MSRV is treated as a minor-version change.

## Stability and versioning

This crate follows [Semantic Versioning](https://semver.org). While `0.x`, breaking changes may occur in minor releases and are listed in the [CHANGELOG](CHANGELOG.md).

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) and the [Code of Conduct](CODE_OF_CONDUCT.md) first. Good starting points are issues labelled `good first issue`.

Security issues: please follow [SECURITY.md](SECURITY.md), do not open a public issue.
