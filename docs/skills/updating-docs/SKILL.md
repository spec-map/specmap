---
name: updating-docs
description: Bring every Markdown file in this repository in line with the code, treating the code as the source of truth. Use when asked to update, sync, audit or refresh the docs, to check the docs against the code, or after a change that renamed or removed something the docs describe.
---

# Updating docs

Check each claim in the Markdown files against the code and correct the ones that no longer match. The unit of work is one claim: a statement about what the tool does, accepts, writes or requires. The deliverable is one pull request that changes only Markdown, with a list of what was corrected and what was left for a person to decide.

## Ground rules

- **The code decides what the tool does.** When a doc and the code disagree about behaviour, names, defaults or file formats, change the doc.
- **Change only Markdown.** A claim where the code looks wrong is a finding for the pull request description, because fixing code in a docs pass hides a behaviour change.
- **Read the code for every claim you keep or change.** A claim confirmed from memory or from another doc is not confirmed.
- **Three kinds of text are not derived from the code. Leave them and report disagreements:**
  - Requirements in `REQUIREMENTS.md`. They state what must hold. Where the code does something else, list it as an open question.
  - Planned features in `docs/references/features.md`. They describe what is not built yet.
  - Measured numbers, such as the production-app figures in `boot_files.md` and `dependencies.md`. They come from a recording, and stay until someone records again.
- **Dated records stay as written.** `reports/` and `research_notes/` describe what was known on a date.
- **Keep the house style.** Short sentences, one term per concept, tables for comparisons, and the wording the code uses for names.

## Where the truth lives

| Claim about | Check it in |
|---|---|
| Commands, flags and help text | `specmap-cli/src/cli.rs`, `specmap-cli/src/commands/*.rs`, and `target/debug/specmap <command> --help` after `cargo build` |
| Config keys and defaults | `Config::default()` and `DEFAULT_CONFIG_YAML` in `specmap-config/src/config.rs`, `config_lines` in `specmap-engine/src/diagnostics.rs` |
| Config version and its history | `CONFIG_VERSION` and `FORMAT_CHANGES` in `specmap-config/src/config.rs` |
| Map version, files and shape | `MAP_VERSION` and the map types in `specmap-core/src/types.rs`, `specmap-engine/src/map_store.rs` |
| Selection rules and their order | `specmap-core/src/selection.rs` |
| Selection reasons | `SelectionReason` in `specmap-core/src/types.rs` |
| What the tracer records | `lib/specmap/tracer.rb` and `lib/specmap/tracer_rspec.rb` in the `specmap-ruby` repository |
| Oldest supported Ruby | `MINIMUM_RUBY` in `specmap-core/src/ruby_version.rs` |
| CI steps and scripts | `bin/ci`, `bin/docs-only`, `Cargo.toml`, `rust-toolchain.toml` |
| Example app selections | `examples/rails_app` and the golden cases in `specmap-cli/tests/support_e2/golden_cases.rs` |
| Requirement tags and coverage | `specmap-core/src/requirements.rs`, `specmap-engine/src/requirements_files.rs` and the test function names it reads |
| Available skills | The folders in `docs/skills/` |

## Steps

### 1. List the files

Run `git ls-files '*.md'`. Set aside `reports/` and `research_notes/`.

Done when every remaining file is on your list.

### 2. Check each file, claim by claim

For each file, read it in full and check every claim against the place named in the table. Record each mismatch with the file, the line, what the doc says and what the code does. Look for:

- Names that no longer exist: commands, flags, config keys, files, functions, reasons.
- Defaults, versions and counts that changed.
- Steps or rules described in a different order than the code runs them.
- Examples of output or file contents that the tool no longer produces in that shape.
- Paths and links that point to a file or heading that moved.

Done when every file on the list has been read to the end and each claim is either confirmed in the code or recorded as a mismatch.

### 3. Look for what the docs do not mention

Go the other way: for each row of the table, list what the code has and search the docs for it. A config key, command, flag, selection reason, map file or tracer hook that no doc mentions is a gap.

Done when every item the code defines for each row is either found in a doc or recorded as a gap.

### 4. Correct the docs

- Fix each mismatch in place. Change the claim, and leave the surrounding text alone.
- Fill each gap in the doc that already covers that topic: a config key in `features.md`, a rule or map file in `architecture.md`, a limitation in `known_gaps.md`.
- One fact lives in one doc. Where two docs state it, keep the fuller one and make the other link to it.
- Update the index in `docs/README.md` when files were added or removed.

Done when every recorded mismatch and gap is either corrected or listed for the pull request as left open, with the reason.

### 5. Verify

- Keep Markdown tables aligned by hand. There is no Markdown formatter in the repo.
- Follow every relative link you touched and confirm the target exists.
- Run `bin/ci`. A branch that changes only Markdown skips the end-to-end tests by itself. A change under `examples/`, including `examples/rails_app/README.md`, does not count as docs only, so that run is a full one and needs Docker and Ruby 4.0.10.

Done when `bin/ci` passes and `git diff --stat` shows only `.md` files.

### 6. Open the pull request

Use the pull request template. In the description, give:

- The corrections, grouped by file, each as "said X, the code does Y".
- The gaps that were filled.
- What was left open: requirements the code does not meet, claims where the code looks wrong, and measured numbers that may be out of date.

Done when a reviewer can see from the description alone what changed and what still needs a decision.
