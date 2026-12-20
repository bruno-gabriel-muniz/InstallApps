# InstallApps — Agent Instructions

## Project Overview

InstallApps is a Linux desktop application for creating, reviewing,
grouping and running versioned installation scripts with optional AI help.
Prioritize maintainability, testability and usability. Keep changes small.

## Context

- Use DOCS-AGENTS.md to find relevant setup guides, technical references,
  contracts and tests in docs/ and the workspace. Read those sections before editing.
- Follow the AGENTS.md of each affected crate even when working from the
  workspace root. Read only relevant documents and sections. Open archived
  prompts only when the task needs them.
- Refer to files and symbols instead of reproducing their contents. Limit
  command output while retaining errors and the context needed to diagnose them.
- Avoid rereading unchanged files and repeating checks on the same code.
  Split large implementations into stages with recorded progress, checks
  and remaining work so they can resume.

## Checkpoints

- Check whether `.codex/checkpoint.md` exists at session start. Read it
  only for the current task or when the user requests resumption. Verify
  its claims against Git. A checkpoint grants no authority to resume a
  different task.
- Use this ignored, temporary file for extended tasks. Update it after
  a significant stage with substantial work remaining, before voluntarily
  interrupting work, when the user reports a low allowance, when an
  interruption is indicated, or when a blocker prevents progress.
  Skip updates after individual commands or minor edits.
- Aim for at most 500 words. Record the objective, archived prompt path,
  branch and reference HEAD, completed stages, commits, relevant uncommitted
  work, checks and results, pending work, blockers and the next concrete
  action. Exclude credentials, personal data, internal reasoning, full logs
  and complete file copies.
- Preserve work in progress and other tasks' checkpoints. Commit only
  completed, verified changes under the usual rules. Report the checkpoint
  path when pausing. Remove the current task's checkpoint when it is complete.

## Coordination

- Handle simple and integration-only tasks directly. Use a specialist only
  when needed. Prefer one specialist per task. Use two only for independent
  work with a concrete benefit and keep at most two specialists active.
- Assign desktop and GUI tests to `gui` and core and infra to `backend` when
  delegating. Reuse assigned agents. Only the coordinator can delegate.
  Specialists do not stage or commit.
- Give each specialist exclusive files and a focused request. Start with
  `fork_turns = "none"` when available. Send only requirements, relevant
  contracts, reference paths and expected checks. Omit conversation history,
  full files and logs unless essential.
- Never edit the same file concurrently. Hand dependencies back in sequence.
  The coordinator owns shared files, public contracts, integration checks
  and incremental commits. Contract changes still require Bruno's approval.
- Ask for a short summary of results, changed files, tests and blockers.
  Reuse specialist analysis and evidence. Repeat a delegated investigation
  only to resolve a gap or a finding invalidated by a change.
- Use targeted tests during development. Run integration and required
  workspace checks once relevant changes are consolidated. Keep the
  quality criteria in force regardless of the remaining token allowance.

## Usage Reporting

- When available, report each agent's model, reasoning effort, input tokens,
  cached input tokens, output tokens, reasoning tokens, model call count and
  incremental usage for the current task. Mark missing metrics as unavailable.
- Use per-call usage or subtract the baseline from the latest cumulative
  snapshot for each agent. Never add cumulative snapshots together. Keep
  cached input within input and reasoning within output when the source
  includes them. Count each model call once.
- Convert token counts to an allowance percentage only with a verifiable
  official formula.
- Use telemetry that is directly available or simple to obtain. Avoid
  extensive historical log analysis solely for usage reporting unless
  requested. Report unavailable metrics concisely.

## Development Environment

- Use stable Rust and the committed Cargo.lock.
- For Linux release builds, check the C compiler, pkg-config and GTK 4.8+
  development files in the build environment. See docs/user/installation.md for setup.
- Verify release packaging with `./scripts/build-release.sh` followed by
  `./scripts/test-install.sh` in the same environment.
- Launch with `cargo run --locked -p installapps`.
- Use `cargo fmt --all` and `cargo clippy --workspace --all-targets --locked -- -D warnings`.
- Run `cargo test --workspace --locked` and `./scripts/test-e2e.sh`.
- Use `./scripts/coverage.sh --strict` to verify the current line coverage
  minimums in `scripts/coverage-limits.tsv`. See the rollout status in
  `docs/development/testing.md`.

## Testing and Code Quality

- Test observable behavior at the lowest useful level. Cover integration
  boundaries and complete user journeys, including keyboard-only use.
- Reproduce each bug with a failing regression test before fixing it.
- Never weaken assertions, hide failures or exclude code to improve metrics.
- Keep tests isolated from personal data, live agents and real installations.
- Report checks that failed or could not run and explain why.

## Architectural Contracts

- Preserve approved public interfaces, types, signatures and Rustdoc.
- Extend the working application against the latest approved contracts
  while preserving existing behavior.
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
