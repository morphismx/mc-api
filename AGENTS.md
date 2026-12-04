# AGENTS.md

Engineering guide for AI coding agents and maintainers working on `mcapi`.

## Project Overview

- **Crate**: `mcapi` — unified, clean-room async Rust client for the Minecraft HTTP API ecosystem.
- **Edition / MSRV**: Rust **2024** edition, MSRV **1.88.0** (enforced in CI).
- **License**: Dual-licensed `MIT OR Apache-2.0`.
- **Testing Model**: 100% offline, deterministic integration tests powered by `tests/common/mod.rs::MockServer`. Never make live network calls in `cargo test`.

## Repository Layout

```text
src/
├── lib.rs            # Crate root, feature-gated module exports, McApi facade & McApiBuilder
├── error.rs          # Unified #[non_exhaustive] Error enum and Result<T>
├── http.rs           # Arc-backed HttpClient, ResiliencePolicy, mirror fallback, rate-limit/retry, redirect & error body guards
├── mirror.rs         # Mirror presets (Official, Bmclapi, Mcim, China, Combined, Custom) & RewriteRule
├── profile.rs        # Shared ProfileProperty and base64 textures payload decoding (feature = "profile")
├── util.rs           # Internal path encoding, URL helpers, define_authed!, impl_redacted_debug!
├── uuid.rs           # McUuid (undashed/hyphenated serde + offline_player MD5 v3)
├── mojang/           # MS OAuth2, XBL/XSTS, Minecraft Services, Piston Meta, Launcher Content
├── modrinth/         # Modrinth v2 REST API (+ opt-in modrinth-write mutations/uploads)
├── curseforge/       # CurseForge Core API v1/v2 + streaming Murmur2 fingerprint
├── yggdrasil/        # Yggdrasil auth/session/profile, ALI discovery, authlib-injector, optional RSA verify
├── blessing/         # Blessing Skin v6 REST API + CustomSkinLoader endpoints
├── loaders/          # Fabric, Quilt, Forge, NeoForge, LiteLoader metadata clients
├── bmclapi/          # BMCLAPI proprietary Forge/NeoForge/LiteLoader/OptiFine endpoints
└── java/             # Mojang Java Runtimes, Adoptium Temurin v3, Azul Zulu Metadata v1
tests/
├── common/mod.rs     # In-process HTTP/1.1 MockServer bound to 127.0.0.1:0
├── facade_tests.rs   # McApi facade, redaction, and cross-module smoke tests
└── *_tests.rs        # Feature-gated integration tests (declared via [[test]] in Cargo.toml)
```

## Development Environment (Nix)

- `flake.nix` (via `rust-overlay`) provides `devShells.default` — latest stable toolchain with `rustfmt`, `clippy`, `rust-analyzer`, `rust-src`, `cargo-deny`, plus `cmake`/`pkg-config`/`openssl` for `aws-lc-sys` and the `tls-native` features — and `devShells.msrv` pinned to Rust **1.88.0**.
- Enter with `nix develop` (MSRV checks: `nix develop .#msrv`), or `direnv allow` — `.envrc` uses `use flake`.

## Core Architecture & Invariants

Follow these invariants strictly when adding or modifying code:

1. **Shared `HttpClient` & `McApi` Facade**
   - Every platform client wraps an `Arc`-backed `HttpClient` and must be cheaply cloneable.
   - Standard client constructors: `::new()`, `::from_http(HttpClient)`, `::with_base_url(...)` (for testability/custom hosts where applicable), and `::http(&self) -> &HttpClient`.
   - Expose new platform clients on `McApi` in `src/lib.rs` with matching feature gates (and construct via `McApi::builder()` / `McApiBuilder`).

2. **Strict Credential Isolation (Never Leak Secrets to Mirrors)**
   - Public read endpoints use mirror-aware `HttpClient` helpers (`get_json`, `get_json_query`, `post_json`, `get_text`, `get_text_parsed`, `send_with`, `send_json_with`, `send_optional_json`).
   - Authenticated or mutating endpoints **must** live on a module-local `Authed<'a>` view generated via `crate::util::define_authed!` and **must** use direct `HttpClient` helpers so requests always hit the official origin directly and never pass through `Mirror` rewriting: use `send_direct` or `send_direct_oneshot` for non-idempotent mutations (never retried on transport/5xx errors), and `send_direct_idempotent` for idempotent authenticated reads.
   - For CurseForge, `x-api-key` may only be sent to official upstream hosts and never forwarded to third-party mirrors.

3. **Secret Redaction**
   - Never derive `Debug` on types containing access tokens, refresh tokens, API keys, passwords, or private keys.
   - Use `crate::util::impl_redacted_debug!` (or a manual `fmt::Debug` impl) that prints `"[REDACTED]"` for every secret field.
   - Mark sensitive HTTP headers with `HeaderValue::set_sensitive(true)` (reuse `crate::http::bearer_header`).

4. **Feature Gating & `docsrs` Hygiene**
   - Guard every optional module, re-export, `Error` variant, `McApi` method, and conditional import with both `#[cfg(feature = "...")]` and `#[cfg_attr(docsrs, doc(cfg(feature = "...")))]` on public items.
   - Keep `--no-default-features` compiling cleanly (core `Error`, `McUuid`, and non-HTTP utilities must work without `http`).
   - Keep `full` focused on standard read/auth clients; opt-in features (`modrinth-write`, `curseforge-cdn-fallback`, `yggdrasil-verify`, `stream`, `tracing`) remain excluded from `full`.

5. **Unified Error Handling, Re-exports & Forward Compatibility**
   - Return `crate::Result<T>` with `crate::Error`; do not introduce separate top-level error types per module.
   - Keep `Error` compact (`std::mem::size_of::<Error>() <= 48`, enforced by `clippy::result_large_err`) by boxing large variant payloads (`ApiStatus(Box<ApiStatusError>)`, `XstsRejected(Box<XstsError>)`, `Yggdrasil(Box<YggdrasilError>)`).
   - Keep internal parser error types (`Xml`, `Base64`) opaque via `Box<dyn std::error::Error + Send + Sync>` without public `From` impls; re-export dependency crates exposed in public signatures (`reqwest`, `url`, `chrono`, `uuid`, `rsa`, `serde_json`) under `crate::reexports` (and `Uuid` under `crate::uuid`).
   - Mark evolving upstream API enums, `*Query` / `*Request` builders, and public config/error types `#[non_exhaustive]` where adding fields/variants should remain semver-compatible; keep small closed protocol/domain enums (e.g. `SortOrder`, `TextureState`, `HashAlgorithm`) exhaustive.
   - Prefer forward-compatible `Unknown(String)` / `#[serde(other)]` variants for upstream API enums whose value sets evolve independently.
   - Derive `PartialEq` (and `Eq` when no floats exist) on public domain models, and cover all public client/config/error types with compile-time `Send + Sync` assertions.

6. **URL, Redirect & Input Safety**
   - Always percent-encode untrusted path segments with `crate::util::encode_path_segment`.
   - Validate user-supplied IDs/slugs/hashes before interpolating into URLs (see `src/modrinth/mod.rs`).
   - Strip trailing slashes from base URLs with `crate::util::trim_trailing_slash`.
   - Preserve `safe_redirect_policy()` (refuses HTTPS → HTTP downgrades, caps redirect hops) and bounded error body reads (`MAX_ERROR_BODY_BYTES`).

## API Naming & Design Standards

1. **Caller-Oriented Names (No Internal Jargon)**
   - Name public types after what callers use them for, not internal layering (`HttpClient`, not `HttpCore` / `Manager` / `Helper`).
   - Name integration test files after the module or feature under test (`tests/http_tests.rs`, not `core_tests.rs`).
   - Avoid accessor collisions with wrapper types (`HttpClient::reqwest_client()` / `HttpClientBuilder::reqwest_client(...)` instead of `.client()`).

2. **Symmetric Builders**
   - Configurable facades and shared transports expose `Foo::builder() -> FooBuilder` with a terminal `.build() -> Result<Foo>` (`McApi::builder().build()`, `HttpClient::builder().build()`).
   - Never add cross-type terminal methods such as `build_api()`.
   - Fluent builder setters (on `McApiBuilder`, `HttpClientBuilder`, `ResiliencePolicy`, `*Query`, and `*Request` builders) omit the `with_` prefix.

3. **No Module-Name Stuttering**
   - Single-platform modules rely on the module path as namespace and omit redundant module prefixes on types, methods, and functions (e.g., `bmclapi::{ForgeEntry, OptiFineEntry}`, `OptiFineEntry::download_url`, `blessing::models::{User, Player}`, `curseforge::{fingerprint, fingerprint_reader, fingerprint_file}`).
   - Keep provider prefixes only in multi-provider aggregate modules whose flat re-exports require disambiguation (`loaders::models::{Fabric*, Quilt*, Forge*, NeoForge*, LiteLoader*}`, `java::models::{Mojang*, Adoptium*, Azul*}`).

4. **Consistent Model Suffixes & Complete Builders**
   - Optional filter/pagination structs: `*Query` (`#[non_exhaustive]`, `#[derive(Default)]`, `pub` fields, complete fluent setter coverage; avoid `List` or `Params` suffixes — e.g., `VersionsQuery`, `SkinlibQuery`, `ModFilesQuery`, `ClosetQuery`).
   - Mutation/action payloads (including query-encoded writes with required fields): `<Verb><Noun>Request` (`#[non_exhaustive]`, e.g., `CreateProjectRequest`, `AddGalleryImageRequest`, `ModifyGalleryImageRequest`) with `::new(<required…>)` and fluent setters for optional fields.
   - Structured API/auth return types: `*Response` (avoid backend envelope names like `Data` — e.g., `LoginResponse`, `AuthenticateResponse`).
   - Align shared domain model names across modules where shapes match (e.g., `NameUuidEntry` in both `mojang::models` and `yggdrasil::models`, avoiding `Lookup` suffixes).

5. **Consistent Verbs, Flexible Inputs & No Boolean Traps**
   - Read-only queries use noun/plural-noun names without `get_`, `list_`, or `lookup_` prefixes (`project`, `projects`, `categories`, `mod_info`, `skinlib`, `profiles_by_names`); keep explicit verbs for actions, searches, checks, and mutations (`search`, `search_mods`, `check_*`, `create_*`, `modify_*`, `delete_*`, `upload_*`, `match_*`, `login`, `authenticate`).
   - Reserve `with_*` exclusively for `self -> Self` in-place client modifiers (`with_base_url`). Associated constructors without `self` use constructor names (`new`, `from_http`, `new_with_*`, `keyless`, `discover`, `discover_with_http`).
   - Accept `&[impl AsRef<str>]` for string slice inputs (instead of `&[&str]`) and `impl AsRef<str>` for borrow-only string arguments (avoiding needless `impl Into<String>` allocations).
   - Avoid boolean traps and multi-`Option` positional soup: split boolean mode flags into paired methods (`profile` / `signed_profile`, `login_full_from_ms_token` / `login_full_from_ms_token_unchecked`), group 2+ optional flags/filters into `*Query` structs, and use typed enums instead of stringly-typed slices (`&[TextureSlot]`).
   - Add `#[must_use]` to pure helpers, constructors, and fluent `self -> Self` setters.
   - Pure URL helpers omit `build_` prefixes (`loaders::maven_artifact_url`, `forge_installer_url`, `MojangClient::ms_authorize_url`, `OptiFineEntry::download_url`), and module-level URL helpers are re-exported at the platform module root.
   - Prefer semantic names over leaked Rust trait names (`fingerprint_reader`, not `fingerprint_read_seek`).

## Code Style & Lints

- Format with `cargo fmt --all`.
- Keep all Clippy lints configured under `[lints.clippy]` in `Cargo.toml` clean under `-D warnings` (`redundant_clone`, `needless_pass_by_value`, `trivially_copy_pass_by_ref`, `inefficient_to_string`, `manual_let_else`, `uninlined_format_args`, `explicit_iter_loop`, `cloned_instead_of_copied`, `flat_map_option`, `implicit_clone`, `result_large_err`, `dbg_macro`, `todo`, `unimplemented`).
- Rustdoc must build warning-free with `RUSTDOCFLAGS="-D warnings" cargo doc --all-features --no-deps`.
- Respect MSRV `1.88.0`: avoid unstable features or stdlib APIs stabilized after Rust 1.88.

## Testing Conventions

- Add offline integration tests using `tests/common/mod.rs::MockServer` (`MockServer::start().await`).
- Register every feature-gated integration test file under `[[test]]` with `required-features = [...]` in `Cargo.toml`.
- When adding authenticated endpoints or credential-bearing models:
  - Assert that `format!("{value:?}")` contains `"[REDACTED]"` and does **not** contain the secret value.
  - Assert that `Authed<'_>` calls bypass configured mirrors and reach the direct host with the expected authorization header.
- When adding mirror rules or fallback behavior, test both primary rewrite and `fallback_to_official(true)` recovery (including malformed payload parse fallback).

## Verification Commands

Fast inner loop during development:

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

Full pre-PR verification (mirrors `.github/workflows/ci.yml`):

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo test --all-features
cargo check --no-default-features
cargo check --no-default-features --features "full,tls-native"
cargo check --no-default-features --features "full,tls-rustls-no-provider"
cargo check --no-default-features --features "http,tracing,tls-aws-lc"
cargo test --no-default-features --features "mojang,modrinth,tls-aws-lc"
cargo test --no-default-features --features "modrinth-write,tls-aws-lc"
cargo test --no-default-features --features "curseforge,tls-aws-lc"
cargo test --no-default-features --features "blessing,tls-aws-lc"
cargo test --no-default-features --features "loaders,tls-aws-lc"
cargo test --no-default-features --features "bmclapi,tls-aws-lc"
cargo test --no-default-features --features "java,tls-aws-lc"
cargo test --no-default-features --features "yggdrasil,tls-aws-lc"
cargo test --no-default-features --features "yggdrasil-verify,tls-aws-lc"
RUSTDOCFLAGS="-D warnings" cargo doc --all-features --no-deps
```

## Commits & Releases

- Use **Conventional Commits** (`feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`, `feat!:`) — `release-please` reads commit history on `main` to bump versions, update `CHANGELOG.md`, create GitHub Releases, and publish to crates.io.
- Do not hand-edit `.release-please-manifest.json` or `release-please` release sections in `CHANGELOG.md`.
