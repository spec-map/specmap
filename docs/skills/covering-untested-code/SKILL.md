---
name: covering-untested-code
description: Generate a fresh coverage report and add the end-to-end tests that bring one area of the tool's own code to 100% of lines with no unreached branch. Use when asked to raise coverage, cover untested or unreached code, or add e2e tests for what the coverage report shows as missing.
---

# Covering untested code

Run the coverage report, pick one area the end-to-end tests do not fully reach, and add e2e tests until they do. The unit of work is one area: one Rust source file, or one group of related lines in a Rust source file. The deliverable is one pull request with the new tests and the area's numbers before and after.

How the report is recorded and what it leaves out is in the "Coverage report" section of `docs/guides/ci.md`.

## Ground rules

- **One area per pull request.** A reviewer can then check each new test against the lines it is meant to reach.
- **The target is 100% of lines and no unreached region in the area.** A region is what `cargo llvm-cov` reports as a branch of a line, such as one arm of a `match`. Stop adding tests when the area is there, or when every line left is on the "Not counted" list below.
- **Every test asserts behaviour.** Check the selection, the output, the exit code or what is written to disk. A test that runs a line and asserts nothing raises the number and catches no defect.
- **Change only tests and the example app.** A test that fails because the Rust code is wrong is a finding: report it as an issue with the failing test, and leave the fix for its own pull request.
- **A line no CLI run can reach is a finding too.** Name it in the pull request as possible dead code or as code that needs a unit test. Removing it is a separate pull request.

## Not counted

These show as unreached however many tests exist. Leave them out of the target and out of the pull request's "left uncovered" list:

| What | Why |
|---|---|
| `specmap-cli/src/bin/check-requirements.rs`, `specmap-core/src/requirements.rs`, `specmap-engine/src/requirements_files.rs` | Used by the `check-requirements` binary, never by `specmap`. Unit tests cover them |
| `specmap-cli/tests/`, `specmap-test-utilities/` | Test code, not the tool's own code |

## Steps

### 1. Record a fresh report

Start from an up-to-date `main` on a new branch. Install `cargo-llvm-cov` if `cargo llvm-cov --version` fails (`cargo install cargo-llvm-cov`). Run the full suite, which needs Docker and Ruby 4.0.10 or later:

```sh
bin/ci
```

`bin/ci --fast` and a branch that changes only docs skip the e2e tests and print no coverage. Keep the Rust summary from the output as the "before" numbers.

Done when `bin/ci` passed on the starting commit and `coverage/lcov.info` is newer than that run's start.

### 2. Pick the area

List what is unreached:

```sh
cargo llvm-cov report --show-missing-lines
```

The command lists each file's missing lines from the last `bin/ci` run.

Take the area the request names. Otherwise take the first file in the output that is not on the "Not counted" list and has no open pull request covering it.

Done when you can name the area and list its unreached lines and branches:

```sh
cargo llvm-cov report --show-missing-lines | grep specmap-engine/src/rspec.rs
```

### 3. Find what reaches each line

For each unreached line and branch, read the code and write down the `specmap` command, flags, config and project state that would run it. Then sort it:

| The line or branch | Do |
|---|---|
| Runs for some command, flag, config value or project state | Write an e2e test (step 4) |
| Needs a kind of file or code the example app does not have | Add it to `examples/rails_app`, then write the test |
| Is on the "Not counted" list | Skip it |
| Cannot run in any `specmap` process | Record it as a finding |

Done when every unreached line and branch of the area has one of the four outcomes written next to it.

### 4. Write the tests

Put each test in the file under `specmap-cli/tests/` that already covers that behaviour:

| Behaviour | File |
|---|---|
| Which specs a change selects | A case in `support_e2/golden_cases.rs` |
| A command's flags, output, exit code or files written | `cli_*.rs`, or a `trycmd` case in `cmd/` when no Ruby is needed |
| How a change reaches the tool: git states, renames, deletions | `diff_shapes*.rs` |
| What a tracer hook records | `tracer_hooks.rs`, `trace_phases.rs` |
| One config key | `config_options.rs`, or the file named after the key |

Start a new file only when none fits. Use the `Sandbox` in `specmap-test-utilities`, mark the test `#[ignore = "needs Docker, Ruby and Postgres"]`, and tag it with the requirement it checks (`fn fr12_...`) when `REQUIREMENTS.md` has one.

A change to `examples/rails_app` can change what existing golden and mutation cases select. Update those cases in the same pull request, and read each changed expectation to confirm the new selection is right.

Run the new tests alone while writing them:

```sh
cargo test -p specmap-cli --test <file> -- --include-ignored
```

Done when each line and branch sorted as "write an e2e test" has a test that passes and that fails when its assertion is inverted.

### 5. Record the report again

Run `bin/ci`, then the listing from step 2 for the area.

Done when the listing prints nothing for the area except lines on the "Not counted" list and lines recorded as findings. If a line you wrote a test for is still listed, the test does not reach it: go back to step 3 for that line.

### 6. Open the pull request

Use the pull request template and a `test(<scope>): ...` title, with the scope of the area covered. Push, then run `bin/ci --signoff`. In the description, give:

- The area, and its line and branch percentages before and after.
- One line per test added, with the lines or branches it reaches.
- Files added to `examples/rails_app`, and each golden or mutation expectation that changed because of them.
- Findings: lines no CLI run can reach, and tests that exposed wrong behaviour, each with its issue number.

Done when the pull request is signed off and a reviewer can match every line that was unreached in step 2 to a test, the "Not counted" list or a finding.
