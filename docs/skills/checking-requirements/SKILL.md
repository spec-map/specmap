---
name: checking-requirements
description: Run the requirement traceability check and resolve what it reports. Use when asked to check, run or fix the requirements step, when `bin/ci` fails at "Requirements", or after adding, renaming or retiring an `FRn` requirement or a test tagged with one.
---

# Checking requirements

Run `cargo run -q --bin check-requirements`, read its report, and fix every `error:` line until the script exits 0. The unit of work is one report. The deliverable is a clean run, plus a list of the `untested` requirements for the pull request description.

How the check works and what it reads is in the "Requirement traceability" section of `docs/references/verification.md`.

## Ground rules

- **It reads the working tree.** The check lists files with git (tracked and untracked, not ignored), so a new test file counts as soon as it exists.
- **`REQUIREMENTS.md` is the source of truth for IDs.** Fix a reference or a test tag to match it. Add or change a heading only when the task is about the requirement itself.
- **IDs are never reused or renumbered.** Retire a requirement in `REQUIREMENTS.md` and keep its `### FRn` heading, so old references stay valid.
- **`untested` is not an error.** The script exits 0 with it. Do not tag a test with a requirement it does not check to make the line disappear.

## Steps

### 1. Run the check

```sh
cargo run -q --bin check-requirements
```

Done when you have the full output and the exit code.

### 2. Fix each error

| Line | Cause | Fix |
|---|---|---|
| `FRn is defined more than once in REQUIREMENTS.md` | Two `### FRn` headings with the same ID | Give the newer heading the next unused ID, and update the references that meant it |
| `FRn is referenced in <file> but REQUIREMENTS.md does not define it` | A typo, a requirement that was never added, or a heading that was deleted | Correct the ID in `<file>`, or restore the heading when it was deleted |
| `FRn is tagged in a test name in <file> but REQUIREMENTS.md does not define it` | The same causes, in a Rust test function name such as `fn fr12_...` | Correct the tag in the function name |

Only `README.md`, `docs/README.md`, the files under `docs/guides/` and `docs/references/`, and function names in `specmap-*/src/**/*.rs` and `specmap-*/tests/**/*.rs` are read. An ID in a code block of those docs counts as a reference. An ID in a test body or a comment does not count as a tag.

Done when every `error:` line has a cause you found in the named file, and a fix for it.

### 3. Run it again

Run step 1 again. Repeat steps 2 and 3 until the exit code is 0.

Done when the exit code is 0 and no `error:` line is left.

### 4. Report what is untested

Copy the `untested:` line and the summary line, such as `14 requirements, 3 with a tagged test`, into the pull request description. When the change added a requirement, say whether a test covers it.

To cover a requirement, start the test function name with its lowercase ID: `fn fr10_plan_dry_run_changes_nothing()`. Add the test only when the task asks for it.

Done when the pull request description holds both lines, or the output had no `untested:` line.

## Check the script itself

A change to `specmap-core/src/requirements.rs` or `specmap-engine/src/requirements_files.rs` needs a case in the `#[cfg(test)]` module of the same file, and a run of `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace`.
