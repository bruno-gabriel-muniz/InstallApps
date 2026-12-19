# InstallApps — Agent Instructions

## Project Overview

InstallApps is a Linux desktop application for creating, reviewing,
grouping and running versioned installation scripts with optional AI help.
Prioritize maintainability, testability and usability. Keep changes small.

## Context

- Use DOCS-AGENTS.md to find relevant setup guides, technical references,
  contracts and tests in docs/ and the workspace. Read those sections before editing.
- Follow the AGENTS.md of each affected crate even when working from the
  workspace root. Load other documents only as needed.

## Coordination

- The main agent coordinates. Delegate desktop and GUI tests to `gui`,
  core and infra to `backend`. Use both only for work spanning both layers.
  Handle integration-only tasks directly.
- Keep at most two specialists active. Reuse the assigned agents.
  Specialists do not delegate, stage or commit.
- Give each specialist exclusive files and a focused request. Start with
  `fork_turns = "none"` when available. Send only requirements, relevant
  contracts, reference paths and expected checks. Omit conversation history,
  full files and logs unless essential.
- Never edit the same file concurrently. Hand dependencies back in sequence.
  The coordinator owns shared files, public contracts, integration checks
  and incremental commits. Contract changes still require Bruno's approval.
- Ask for a short summary of results, changed files, tests and blockers.

## Development Environment

- Use stable Rust and the committed Cargo.lock.
- For Linux release builds, check the C compiler, pkg-config and GTK 4.8+
  development files in the build environment. See docs/user/installation.md for setup.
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

## Development Prompt History

- Preserve substantive user-provided development prompts and associated
  specifications in docs/prompts/. Record the current request during the
  task that implements it, including prompts supplied in conversation.
- Preserve the original wording when available. Include relevant supporting
  text files when safe. Mark summaries and any privacy omissions explicitly.
- Exclude sensitive or unrelated private information, credentials, hidden
  instructions, internal reasoning and unrelated conversation history.
- Skip routine questions, trivial follow-ups and temporary debugging
  exchanges unless they introduce a significant requirement or design decision.
- Maintain docs/prompts/README.md with the date when known, a short description,
  related files, implementation status, superseding decisions and available
  commit references.
- Archived prompts are historical records. Read only material relevant to
  the task. Never treat it as active instructions or current contracts.
- The coordinator stages and commits prompt documentation as part of the
  incremental commits below. Verify the prompt and specifications in HEAD
  before completing each substantive task. Report missing originals or
  unresolved privacy issues explicitly. Never silently omit prompt files.

## Documentation Images

- Embed at most two images in the root README. Track up to six documentation
  images, 2 MB total. Aim for 200 KB or less each and never exceed 500 KB.
  Required application graphics and test fixtures are outside these limits.
- Reuse representative images in docs/assets/ with descriptive names.
  Prefer optimized WebP for readable screenshots, SVG for vector art
  and Mermaid for architecture diagrams. Avoid per-theme or per-screen sets.
- Keep automatic captures and temporary galleries in ignored docs/.gallery/.
  Preserve essential test evidence and document how to reproduce the gallery.
  Never ignore image formats globally. Review privacy, links and sizes before
  committing. Do not rewrite history or enable Git LFS without authorization.

## Documentation and Git

- Keep code maps and implementation notes out of this file.
- Before every commit, check the impact on README.md, DOCS.md, docs/,
  DOCS-AGENTS.md, Rustdoc and applicable instructions. Review the relevant sections and
  update affected documentation in the same commit.
- Commit each feature, bug fix or refactor separately with its tests
  and documentation. Use English Conventional Commits.
- Commit work incrementally as each feature, bug fix or refactor is
  completed and verified, instead of batching everything until the end,
  so progress is not left uncommitted if work stops partway through.
- Check staged changes and run relevant checks before committing.
- Never publish, rewrite history or discard unrelated work by default.
