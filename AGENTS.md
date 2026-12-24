# Project Instructions

## Project Profile (workflow-dev)

```yaml
subprojects:
  - path: ./
    stack: rust
vcs: { base: develop, pr_target: develop, prefixes: [feature, fix, hotfix], hotfix_base: develop }
specs_dir: .specs/<feature>/
commands:
  rust:
    test: rustup run 1.99.1 cargo test --frozen --release
    build: rustup run 1.99.1 cargo build --frozen --release
  ci_gotchas: |
    - Cargo.lock is committed; keep it in sync when dependencies change.
    - `.github/workflows/publish-aur.yml` validates `packaging/aur/.SRCINFO` against `makepkg --printsrcinfo`, then runs `scripts/build.sh` in an Arch Linux container.
    - The publish workflow also probes AUR SSH access and publishes the packaging recipe when `AUR_SSH_PRIVATE_KEY` is configured.
```

## Repository conventions

- Rust 2024 edition; keep changes idiomatic and minimize dependencies.
- Add or update focused unit tests for behavior changes.
- Run `cargo test --frozen --release` and `cargo build --frozen --release` after code changes, matching the AUR packaging workflow's locked release commands.
