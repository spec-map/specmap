# How we run CI

**This project has no remote CI.** There are no GitHub Actions workflows and no other hosted runners. Every check runs on the contributor's machine with `bin/ci`. When the checks pass, the contributor signs off on the commit with [`gh signoff`](https://github.com/basecamp/gh-signoff), which posts a `signoff` commit status. Branch protection requires that status before a PR can merge.

Why: the suite is small, the e2e tests need Docker, Ruby and Postgres, and a hosted runner would mean paying to repeat what the author just ran. The trade-off is that CI is trust-based. The sign-off says "I ran `bin/ci` on this exact commit and it passed", and a reviewer can't see the output. Treat it that way.

## What `bin/ci` runs

| Step | Command |
|---|---|
| Format | `cargo fmt --all --check` |
| Build | `cargo build --workspace --all-targets` |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings` |
| Unit tests | `cargo test --workspace` (unit tests and the `trycmd` cases; the e2e tests are ignored here) |
| Requirements | `cargo run -q --bin check-requirements` (see `docs/references/verification.md`) |
| Postgres | `docker compose up -d --wait` in `examples/rails_app` |
| Example app setup | `bundle install`, `rails db:create db:migrate` (test env) |
| E2E tests | `cargo llvm-cov --workspace --lcov -- --include-ignored` when `cargo-llvm-cov` is installed, otherwise `cargo test --workspace -- --include-ignored` (golden selections and mutation recall), with tracer coverage recording on |
| Coverage | `cargo llvm-cov report` for the Rust crates (see "Coverage report" below) |

The steps run in this order: the example app services (Postgres, gems, database) start in the background first. Format starts in the background while the build runs, then lint and the unit tests start in the background, and the requirements check runs. `bin/ci` waits for all of those and stops at the first failure, printing that step's log, before it starts the e2e suite. Each step prints how long it took, and the last line prints the total. `cargo test --workspace -- --include-ignored` is the same e2e run, for running it outside `bin/ci`.

The e2e step is the one that matters most. The tool's worst failure is silently skipping a spec that should have run, and these tests are what catch it (see `docs/references/verification.md`). It takes a few minutes.

The e2e files run in parallel. Each sandbox copies the example app to a temporary folder, rewrites the test database name in its own `config/database.yml` to `example_e2e_<pid>_<n>`, and clones that database (plus one per extra `parallel_rspec` worker) from the migrated `example_test` with `CREATE DATABASE ... TEMPLATE`. The sandbox drops its databases when it is destroyed, and each e2e run first drops leftovers whose process is gone (`specmap-test-utilities/support/databases.rb`). Cloning needs `example_test` to have no open connections, so close any console or server using it before running e2e. Mutation recall spreads its mutations over a pool of sandboxes; set `MUTATION_SANDBOXES` to change the size.

## Coverage report

A full `bin/ci` ends with a coverage report for the tool's own code, measured while the e2e tests run. It answers one question: which code do the e2e tests never reach? It says nothing about whether the right specs were selected. The golden and mutation-recall tests check that.

The step prints one report and writes its files to `coverage/`, which git ignores. The tracer lives in the `specmap-ruby` repository, which measures nothing yet:

| What | What is measured | Where to look |
|---|---|---|
| CLI (Rust crates) | Every line the whole test suite runs, including the `specmap` processes the e2e tests start | The summary in the output, and `coverage/lcov.info` with the per-line data |

How it is recorded:

- **CLI.** `cargo llvm-cov` builds the workspace with coverage instrumentation, so the `specmap` binary that the e2e tests start writes its own profile data. Without `cargo-llvm-cov` installed, `bin/ci` runs the tests with no Rust coverage.

What the numbers leave out:

- **The `check-requirements` binary.** It is built, but no test starts it, so it shows no coverage.
The step never fails the run: there is no threshold. `bin/ci --fast` and a docs-only run skip the e2e tests, so they print no coverage.

## Contributor setup (once per machine)

1. **Rust.** `rust-toolchain.toml` pins the toolchain (rustup installs it on first use), and `.tool-versions` lists the same version for asdf. Optionally install `cargo-llvm-cov` (`cargo install cargo-llvm-cov`) for the Rust coverage report.
2. **Docker**, running. The example app's specs need Postgres, which `bin/ci` starts on `localhost:5433`.
3. **Ruby 4.0.10 or later, and Bundler.** The tracer refuses to record under an older Ruby (the unsupported-Ruby error), so every e2e test fails on one. The sandbox runs outside the repository, so a per-directory version file is not enough: select the Ruby in the shell that runs `bin/ci` (for example `ASDF_RUBY_VERSION=4.0.10 bin/ci` with asdf), or make it your default. Before any e2e setup, `bin/ci` runs `bin/check-ruby`, which asks Ruby for its version from a temporary folder outside the repository and stops with this hint when it is older than `MINIMUM_RUBY` (`specmap-core/src/ruby_version.rs`).
4. **GitHub CLI**, authenticated: `brew install gh && gh auth login`.
5. **The signoff extension:**

   ```sh
   gh extension install basecamp/gh-signoff
   ```

## Day to day

```sh
bin/ci --fast      # everything except e2e: quick feedback while you work
bin/ci             # the full run
git push           # gh signoff needs the commit to exist on the remote
bin/ci --signoff   # full run, then `gh signoff` on HEAD
```

Rules:

- **Sign off on the final commit.** The status attaches to a commit SHA. If you push anything after signing off (a fixup, a rebase, a merge of `main`), the new head has no status. Re-run `bin/ci --signoff`.
- **The working tree must be clean** when signing off. `bin/ci --signoff` refuses otherwise, so the status matches what's committed.
- **`--fast` can't be signed off.** It skips e2e, so `--fast` and `--signoff` can't be combined.
- **Docs-only branches skip e2e on their own.** `bin/ci` lists what the branch changes against `origin/main` (commits, working-tree edits and untracked files) and passes the list to `bin/docs-only`. If every file is Markdown outside `examples/`, it skips Postgres, the example app's setup and the e2e suite. That run can still be signed off, because e2e has no code to check in such a change. Markdown under `examples/` counts as code, because the e2e suite copies and runs everything under `examples/` as its fixture app. If `origin/main` can't be found, or nothing changed, `bin/ci` does the full run.
- **Don't sign off a red run.** If `bin/ci` fails, fix it. If a failure is already on `main` and isn't yours, say so in the PR instead of signing off over it. `gh signoff fail` posts a red status if you want the PR to show that.
- **Reviewers:** a green `signoff` means the author ran the checks. It doesn't mean you can skip reading the diff. If a change touches the tracer or the selection logic, ask for the golden and mutation output in the PR description.

The `.github/pull_request_template.md` checklist repeats this.

## Maintainer setup (once per repo)

Needs repository admin. Run it from a clone with `gh` authenticated:

```sh
gh signoff install main
```

This creates a repository ruleset named `signoff` that requires the `signoff` status on `main` and blocks force pushes and branch deletion. Repository admins can bypass it. Check it with:

```sh
gh signoff check     # is signoff required on this branch?
gh signoff status    # does HEAD have it?
```

To remove it: `gh signoff uninstall`.

Optionally disable GitHub Actions under **Settings → Actions → General** so nobody adds hosted CI by accident. This repo deliberately has no `.github/workflows/`; adding one changes this policy and needs a discussion first.

## Troubleshooting

- **`gh signoff` says the commit isn't on the remote.** Push first, or pass `-f` if you know why.
- **`docker compose` can't bind port 5433.** Another Postgres is using it. Stop it, or change the port mapping and set `DB_PORT` (see the example app README).
- **The PR still shows the status as pending after you signed off.** Run `gh signoff status`. You may have signed off on an older commit than the PR head.
