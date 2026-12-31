# AGENTS.md

Instructions for AI coding agents working in this repo. Humans: the same rules apply.

## What this is

A CLI, `specmap`, that runs only the RSpec specs a change can affect. It is Rust (clap, serde, anyhow, thiserror, globset) in a qlty-style Cargo workspace, plus the `specmap` Ruby gem (the tracer, in the `specmap-ruby` repository) that the project under test lists in its Gemfile. It works on Ruby projects that use RSpec, built for Rails (see "Scope" in `README.md`). Read `README.md`, `REQUIREMENTS.md`, `docs/references/architecture.md`, `docs/references/features.md` and `docs/references/verification.md` before changing behavior.

The tool's worst failure is silently skipping a spec that should have run. Every decision below follows from that.

## Workspace

| Crate | Holds |
|---|---|
| `specmap-cli` | The `specmap` binary: clap definitions in `src/cli.rs`, one file per command in `src/commands/`. Also the `check-requirements` binary and every integration test in `tests/` |
| `specmap-config` | `Config`, parsing and validation of `.specmap/specmap.yml`, `CONFIG_VERSION` |
| `specmap-core` | Pure logic: selection, map update and trace merge, registries, routes, globs, requirements check |
| `specmap-engine` | IO: git, inventory, map store, RSpec runner, project orchestration, logging, diagnostics, reports |
| `specmap-test-utilities` | The sandbox (a copy of `examples/rails_app` in a temp git repo with its own database), git and CLI helpers |

## Skills

Skills live in `docs/skills/<name>/SKILL.md`, and every agent reads them from there: `.claude/skills`, `.agents/skills` and `.cursor/skills` are symlinks to that folder, so edit only `docs/skills/`. Each skill's front matter says when to use it. `ls docs/skills` lists them.

## Rules

1. **No code comments.** This covers Rust, Ruby, shell, YAML and every other file, tests included, and also `TODO` or `FIXME` markers and commented-out code. Make the code self-explanatory with clear names and small functions. Put explanations in `docs/` or in the PR description, not in a comment on a change you made. Removing an existing comment is fine when you touch that code.
2. **Fail toward running more.** Any uncertainty (missing or corrupt map, unknown file, tracing gap) must widen the selection, never narrow it.
3. **Keep selection explainable.** Every selected spec carries a reason. Do not add a selection path without a `SelectionReason` for it.
4. **Keep `specmap-core/src/selection.rs` pure.** No file system, git or network access in it. IO belongs in `specmap-engine` and the commands.
5. **Commands stay thin.** `specmap-cli/src/commands/*.rs` parse flags and call `specmap-engine` and `specmap-core`. Logic goes in those crates, where it can be unit tested.
6. **Version the map and the config.** A change to the map shape bumps `MAP_VERSION` in `specmap-core/src/types.rs`. An unknown map version must behave as "no map". The config file has its own `CONFIG_VERSION` in `specmap-config/src/config.rs`: bump it when an existing file would be rejected or would mean something else, and add the change to `FORMAT_CHANGES`. `bin/release <version> --notes` reports both bumps in the release notes.
7. **Escapes become test cases.** A missed failure goes into the golden or mutation-recall tests before the fix lands. See [Verification](docs/references/verification.md).
8. **Stay in scope.** Do not add dependencies, flags or features that were not asked for. Planned features are listed in `docs/references/features.md`; do not start them unprompted.

## Commands

```sh
cargo check --workspace
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test --workspace -- --include-ignored
cargo run -q --bin check-requirements
bin/ci --fast
bin/ci --signoff
bin/release <version> --notes
```

Run `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace` after every change. Run `bin/ci` (full, with e2e) before opening or updating a PR. On a docs-only branch, `bin/ci` skips e2e by itself (see `docs/guides/ci.md`): take that run as it is and don't force a full one. The e2e tests need Docker, Ruby and Postgres, and take a few minutes. `bin/ci` also reports Rust coverage when `cargo-llvm-cov` is installed.

**Never run `bin/release <version>` without being asked:** publishing cannot be undone. `--dry-run` and `--notes` publish nothing and are safe.

## Testing

Three layers, as in qlty:

- **Unit tests** sit below the code they test, in `#[cfg(test)] mod tests`. They cover the pure logic in `specmap-core`, `specmap-config` and the IO modules of `specmap-engine`.
- **Command cases** are `trycmd` files in `specmap-cli/tests/cmd/`, run by `specmap-cli/tests/cmd.rs`. They check help, usage errors, `version` and `init`, and need no Ruby.
- **E2E tests** are integration tests in `specmap-cli/tests/*.rs` that drive the built binary on a sandbox copy of `examples/rails_app`. Each is `#[ignore = "needs Docker, Ruby and Postgres"]`, so plain `cargo test` skips them and `-- --include-ignored` runs them.

A test carries a requirement by putting `fr<N>_` in its function name (`fn fr12_...`). `check-requirements` reads those names.

## Changing the tracer or selection logic

- Add or update a golden case in `specmap-cli/tests/support_e2/golden_cases.rs` and, when the change affects what can be missed, a mutation in `specmap-cli/tests/support_e2/mutations.rs`.
- Paste the golden and mutation-recall output into the PR description, under the "Golden and mutation-recall output" heading of the PR template.
- When you add a shape to the example app, add a row to the "Dependency shapes covered" table in `examples/rails_app/README.md`.
- If the example app lacks something a real Rails app has that the tracer must handle, extend the example app and add a golden case. Do not depend on any external repository.

## Code style

- Use `anyhow::Result` for fallible functions, and `thiserror` for error types a caller matches on. Add context with `context()` or `with_context()`.
- Use enums for bounded sets of values, such as `SelectionReason`, instead of strings.
- Prefer small pure functions with clear names.
- Tests check one thing each, contain no `if` or loops, use no custom assertion messages, and may use `unwrap()`.
- The tracer lives in the `specmap-ruby` repository and runs inside the user's test process, for every spec: it must stay dependency-free and cheap, and it must never raise. A change to it is made there, with its own end-to-end tests, and this repository pins the commit in `examples/rails_app/Gemfile`.
- Never raise from a tracer hook. A tracer failure must not fail the user's specs.
- Match the existing formatting. `cargo fmt` and Clippy are the source of truth.

## Git and PRs

- There is no remote CI. See `docs/guides/ci.md`. `bin/ci --signoff` posts the `signoff` status on the exact commit that passed, which `gh signoff install main` can make required.
- Never sign off on a commit you did not run `bin/ci` on in full. A docs-only run, where `bin/ci` skips e2e by itself, counts.
- Branch from `main`. Keep PRs to one concern. Use the PR template.
- Before merging, check that `main` has not moved since the last sign-off. If it has, update your branch, run `bin/ci --signoff` again, then merge. Do not merge a PR unless asked to.
- Do not commit `.specmap/` (the example app's `specmap.yml` is the one exception), `target/` or secrets.
- Commit messages follow the existing style: `type(scope): summary` (`fix(tracer): …`, `docs: …`, `test(e2e): …`).
