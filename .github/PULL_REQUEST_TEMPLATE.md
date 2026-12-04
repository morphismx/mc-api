## Summary

<!-- Briefly describe what this PR changes and why. Link any related issues (e.g., Closes #123). -->

## Type of Change

- [ ] Bug fix (`fix:`)
- [ ] New feature (`feat:`)
- [ ] Breaking change (`feat!:` / `BREAKING CHANGE`)
- [ ] Documentation / repository maintenance (`docs:`, `chore:`, `ci:`, `refactor:`)

## Checklist

- [ ] PR title follows [Conventional Commits](https://www.conventionalcommits.org/)
- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo clippy --all-targets --all-features -- -D warnings` passes
- [ ] `cargo test --all-features` passes (using offline `MockServer` tests — no live network calls)
- [ ] Feature gates (`#[cfg(feature = "...")]` + `#[cfg_attr(docsrs, doc(cfg(...)))]`) and `--no-default-features` verified
- [ ] `RUSTDOCFLAGS="-D warnings" cargo doc --all-features --no-deps` passes
- [ ] Authenticated / credential-bearing paths bypass mirrors (`send_direct*`) and redact secrets (`[REDACTED]`) *(if applicable)*
- [ ] Public API naming follows [AGENTS.md](AGENTS.md#api-naming--design-standards) *(no stuttering, symmetric builders, consistent `*Query`/`*Request`/`*Response` suffixes)*
