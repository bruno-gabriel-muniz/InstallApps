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

- A short request such as “Continue a tarefa” or “Continue pelo checkpoint”
  means resume the current task in this checkout from `.codex/checkpoint.md`.
  This is the single local, ignored checkpoint. Only the coordinator writes it.
  For a different task, do not resume or overwrite unrelated work.
- For multi-step work, write the checkpoint before the first substantive edit
  or slow command. Refresh it at milestones, before long tests, when blocked
  or near a limit and before a planned pause. Write a private sibling temporary
  file and rename it atomically. Never stage the checkpoint or temporary file.
- Keep it under 350 words and sufficient to resume without chat history.
  Include task and scope, prompt path, planned and completed objectives,
  current and next objective, branch and HEAD, completed commits, relevant
  staged, unstaged and untracked work, and pre-existing changes to preserve.
  Record resolved and pending problems, reusable
  diagnostics, checks and still-valid artifacts with the revision tested,
  approvals and one exact next action. Omit secrets, personal paths, full
  logs, reasoning and file copies.
- On resume, check applicable instructions, branch, HEAD, short status,
  recent commits and focused diffs against the note. Check whether a pending
  command is still running before retrying. Use the current request and
  verified repository state over stale notes. Read only the relevant prompt
  and files. Do not reload session logs or repeat valid checks on unchanged
  inputs. Revalidate affected work and complete required integration checks.
- If the note is missing or stale, reconstruct the active task from the
  working tree, recent commits and matching request when unambiguous.
  Otherwise ask one focused question. Never reset, switch branches, infer
  approval or start a different stage merely to resume.
- Briefly report the recovered state and continue immediately from the
  first unfinished action. A resume request does not expand scope, approve
  contracts, authorize publication or count as a new development prompt.
  Preserve the note across interruptions. Remove only this task's note
  after its required deliverables and checks are complete.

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

## Local Development Metrics

- Start [local metrics](docs/development/metrics.md) before substantive work.
  Record initial complexity, the classification criterion and verifiable objectives.
  Keep the task ID in the checkpoint and reuse it with a new session ID on resume.
  Record scope changes separately.
- Record relevant diagnostics, check outcomes and their tested revisions as work
  progresses. Preserve interrupted reports independently of the checkpoint.
  Finish the session after consolidating evidence and declaring attributable commits.
- Use inexpensive, task-scoped evidence and mark missing metrics as unavailable.
  Small requests and explanatory answers only need the relevant facts.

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

## Development Diagnostics

- Run the smallest relevant `./scripts/doctor.sh` mode before compilation,
  GUI testing, coverage or packaging. Skip it for documentation-only work
  unless a relevant command needs verification.
- Reuse results while the environment is unchanged. Distinguish host and
  container dependencies, report actionable blockers, and continue
  independent work. See the [diagnostic guide](docs/development/diagnostics.md).
- Never install system dependencies without authorization.

## Execution Objectives and Progress

- Before substantial work, share a small set of observable objectives with
  completion criteria. Before each significant stage, explain its purpose
  and expected result.
- Report meaningful discoveries, decisions, failures and changes of
  direction as they occur, including during long runs. Explain the evidence,
  constraints and consequences. Refer to completed objectives where useful,
  for example “Objective 2/4.”
- Avoid routine command narration, invented progress percentages and
  unsupported time estimates. Communicate in Brazilian Portuguese unless
  requested otherwise. Continue autonomously within scope.

## Error Reporting and Recovery

- Group related errors, including recovered ones. Distinguish pre-existing
  defects, implementation mistakes, environmental problems, tool
  limitations and test failures.
- Report the observed symptom, confirmed or suspected cause, correction
  and verification. Include persistent warnings and unresolved risks.
  Keep logs and sensitive information out of the report. Record reusable
  lessons in the relevant development documentation.

## Final Execution Report

- For substantial work, summarize objective status, changes and technical
  decisions, errors and corrections, validation, coverage before and after,
  outstanding risks, commits and repository status, available incremental
  usage, and the recommended next objective. Include initial complexity,
  elapsed time and resumptions, rework and prevention opportunities, and
  the local JSON report path. Write the summary in Brazilian Portuguese.
- Report failed checks even after a successful commit. Cite evidence for
  successful validation. Omit irrelevant sections for small tasks.

## Development Storage

- Check free space with `./scripts/doctor.sh --storage` when planning a large
  build, coverage run or package. Reuse compatible builds and avoid redundant
  Cargo targets.
- Release temporary build artifacts after successful validation. Preserve
  active checkpoints, recoverable runs and evidence of failures.
- Preview scoped cleanup with `./scripts/clean.sh --dry-run` and the relevant
  category. Avoid indiscriminate cleanup. Report meaningful storage changes
  and their measurement source in the final report.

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
