# Contributing to `mcapi`

Thank you for your interest in contributing to `mcapi`! This guide covers local development, architectural expectations, testing, and pull request conventions.

## Prerequisites

- Rust **1.88.0** or later (Rust 2024 edition) with `rustfmt` and `clippy` components installed.
- Optional: [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) for checking dependency advisories and licenses locally.

Alternatively, use the Nix flake for a fully provisioned toolchain (`nix develop`, or `direnv allow` with the provided `.envrc`). The `msrv` dev shell pins Rust 1.88.0: `nix develop .#msrv`.

## Getting Started

```sh
git clone https://github.com/morphismx/mcapi.git
cd mcapi
cargo test --all-features
```

All tests run completely offline against an in-process HTTP/1.1 mock server (`tests/integration/common.rs::MockServer`).

> **Note:** `reqwest` honors `HTTP_PROXY` / `HTTPS_PROXY` / `ALL_PROXY` environment variables by default. If you run tests behind a local proxy, ensure `NO_PROXY` (or `no_proxy`) excludes `127.0.0.1` and `localhost` (e.g., `NO_PROXY=127.0.0.1,localhost cargo test --all-features`).

## Design Guidelines

Before opening a PR, please keep these crate conventions in mind:

1. **Feature-gated compilation**: New optional dependencies or modules must be gated behind appropriate Cargo features with `#[cfg(feature = "...")]` and `#[cfg_attr(docsrs, doc(cfg(feature = "...")))]` on public items. Keep `cargo check --no-default-features` passing.
2. **Shared `HttpClient` & `McApi`**: Platform clients wrap `HttpClient` (`Arc`-backed) and expose `::new()`, `::from_http(HttpClient)`, and `::http(&self)`. Prefer `McApi::builder()` / `McApiBuilder` (or `HttpClient::builder()`) for configuring pools, mirrors, and resilience policies.
3. **Credential isolation**: Public read endpoints may route through `Mirror`; authenticated and mutating endpoints must live on `Authed<'a>` (`client.authed(token)`) and use `HttpClient::send_direct` / `send_direct_oneshot` / `send_direct_idempotent` so tokens are never sent to mirrors.
4. **Secret redaction**: Any struct containing tokens, API keys, passwords, or private keys must redact those fields as `"[REDACTED]"` in `Debug` output (see `impl_redacted_debug!` in `src/util.rs`).
5. **Unified, compact error type**: Extend `mcapi::Error` instead of adding separate error enums per module, box large error payloads to keep `Error` compact (`clippy::result_large_err`), and keep internal parser errors (`Xml`, `Base64`) opaque.
6. **Idiomatic naming, re-exports & API ergonomics**: Re-export public dependency crates under `mcapi::reexports`, follow symmetric `Foo::builder().build()`, avoid module-name stuttering, mark `*Query`/`*Request` structs `#[non_exhaustive]` with complete fluent setters, accept `&[impl AsRef<str>]` / `impl AsRef<str>` over `&[&str]`, avoid boolean traps and multi-`Option` positional soup, and mark pure helpers/builders `#[must_use]`. See [AGENTS.md](AGENTS.md#api-naming--design-standards).
7. **Offline tests**: Every new endpoint, parser, or resilience path should include deterministic unit or `MockServer` integration tests. Never rely on live external APIs in `cargo test`.

For a concise architecture reference, see [AGENTS.md](AGENTS.md).

## Verification Checklist

Run the following checks before submitting your pull request:

```sh
# Formatting & lints
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo clippy --all-targets --all-features -- -D warnings

# Default & full test suites
cargo test
cargo test --all-features

# Feature matrix & TLS backend checks
cargo test --no-default-features
CARGO_INCREMENTAL=0 RUSTFLAGS="-D warnings" cargo check --no-default-features
for f in \
  "profile" \
  "http,tracing,tls-aws-lc" \
  "stream,tls-aws-lc" \
  "mojang,tls-aws-lc" \
  "modrinth,tls-aws-lc" \
  "modrinth-write,tls-aws-lc" \
  "curseforge,tls-aws-lc" \
  "curseforge-cdn-fallback,tls-aws-lc" \
  "yggdrasil,tls-aws-lc" \
  "yggdrasil-authlib,tls-aws-lc" \
  "yggdrasil-verify,tls-aws-lc" \
  "blessing,tls-aws-lc" \
  "loaders,tls-aws-lc" \
  "bmclapi,tls-aws-lc" \
  "java,tls-aws-lc" \
  "full,tls-native" \
  "full,tls-rustls-no-provider"; do
  CARGO_INCREMENTAL=0 RUSTFLAGS="-D warnings" cargo check --all-targets --no-default-features --features "$f"
done

# Documentation (warnings denied)
RUSTDOCFLAGS="-D warnings" cargo doc --all-features --no-deps

# MSRV check on Rust 1.88.0 (via `nix develop .#msrv`, or rustup):
cargo +1.88.0 check --all-features
```

On Windows PowerShell, set `RUSTDOCFLAGS` with:

```powershell
$env:RUSTDOCFLAGS = "-D warnings"; cargo doc --all-features --no-deps; Remove-Item Env:RUSTDOCFLAGS
```

## Commit Messages & Releases

This repository uses [Conventional Commits](https://www.conventionalcommits.org/) with `release-please` for automated versioning and changelog generation:

- `feat: ...` — new user-facing capability (minor bump post-1.0, patch/minor pre-1.0)
- `fix: ...` — bug fix
- `feat!: ...` / `BREAKING CHANGE:` — breaking public API change
- `docs:`, `refactor:`, `test:`, `chore:`, `ci:` — non-release maintenance changes

Please use a Conventional Commit title for your pull request as well, since PRs are squash-merged into `main`.

## Licensing

By contributing to `mcapi`, you agree that your contributions will be dual-licensed under the [Apache License, Version 2.0](LICENSE-APACHE) and the [MIT License](LICENSE-MIT), at the user's option.
