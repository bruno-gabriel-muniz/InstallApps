# InstallApps — Agent Instructions

## Project Overview

InstallApps is a Linux desktop application for creating, reviewing,
grouping and running versioned installation scripts with optional AI help.
Prioritize maintainability, testability and usability. Keep changes small.

## Context

- Use DOCS-AGENTS.md to find the relevant sections of README.md (setup),
  DOCS.md, contracts and tests. Read those sections before editing.
- Follow the AGENTS.md of each affected crate even when working from the
  workspace root. Load other documents only as needed.

## Development Environment

- Use stable Rust and the committed Cargo.lock.
- For Linux release builds, check the C compiler, pkg-config and GTK 4.8+
  development files in the build environment. See docs/instalacao.md for setup.
- Verify release packaging with `./scripts/build-release.sh` followed by
  `./scripts/test-install.sh` in the same environment.
- Launch with `cargo run --locked -p installapps`.
- Use `cargo fmt --all` and `cargo clippy --workspace --all-targets --locked -- -D warnings`.
- Run `cargo test --workspace --locked` and `./scripts/test-e2e.sh`.
- Use `./scripts/coverage.sh` for the coverage report.

## Testing and Code Quality

- Test observable behavior at the lowest useful level. Cover integration
  boundaries and complete user journeys, including keyboard-only use.
- Reproduce each bug with a failing regression test before fixing it.
- Never weaken assertions, hide failures or exclude code to improve metrics.
- Keep tests isolated from personal data, live agents and real installations.
- Report checks that failed or could not run and explain why.

## Architectural Contracts

- Preserve approved public interfaces, types, signatures and Rustdoc.
- Implement the first working release against the supplied contracts.
- If blocked, report the exact contract, a minimal example, impact and a
  proposed diff to Bruno. He will take it to the original design chat.
  Wait for an explicitly approved replacement before applying any change
  to that contract. Continue independent work in the meantime.
- Do not bypass the contract through alternate public APIs or UI logic.
- Prefer simple private helpers and existing abstractions.
- Never execute model output or imported content automatically.

## Documentation and Git

- Keep code maps and implementation notes out of this file.
- Before every commit, check the impact on README.md, DOCS.md, DOCS-AGENTS.md,
  Rustdoc and applicable instructions. Review the relevant sections and
  update affected documentation in the same commit.
- Commit each feature, bug fix or refactor separately with its tests
  and documentation. Use English Conventional Commits.
- Commit work incrementally as each feature, bug fix or refactor is
  completed and verified, instead of batching everything until the end,
  so progress is not left uncommitted if work stops partway through.
- Check staged changes and run relevant checks before committing.
- Never publish, rewrite history or discard unrelated work by default.
