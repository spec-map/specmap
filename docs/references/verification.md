# Verification layers for specmap

How we verify (a) code written by agents in this repo, and (b) the correctness of the tool itself, whose worst failure is silently skipping a test that should have run.

All verification runs inside this repository. The stand-in for the real target is `examples/rails_app`, a Rails app built to mimic a large production Rails app (see its README). Nothing in this document depends on the production app's repository.

Sources: Forbes (Momentic CTO), SonarSource (Erman's practices), syv-ai agentic-coding-playbook module 06. The NHIMG glossary page returned HTTP 403 and was not read.

## What the sources agree on

- Agents raise output volume, so line-by-line human review doesn't scale. Trust should sit in the verification system, not in the agent.
- No single layer is enough. Pair deterministic checks with agent review and human judgment.
- Run cheap checks on every edit, and expensive ones at pre-commit, pre-merge, or on a schedule.
- Give the agent concrete, checkable criteria ("this command must pass"), not "make sure it works".
- Every escaped defect becomes a regression test.
- Evidence beats diffs: show outcomes (golden outputs, recall numbers), not just code.

## Layers that suit this project

The product is a decision function (diff → tests to run). The key risk is under-selection, so the layers weight **oracle and recall evidence on the example app** more than generic code checks.

```mermaid
flowchart TB
    subgraph G["During generation (agent loop)"]
        L0["L0 Agent self-check<br/>exact commands in AGENTS.md:<br/>unit + golden tests, types, lint"]
        L1["L1 Per-edit hooks<br/>formatter, linter, type check"]
    end

    subgraph P["Pre-commit"]
        L2["L2 Unit tests<br/>diff parser, map merge, rules, ordering"]
        L3["L3 Golden / oracle tests<br/>examples/rails_app:<br/>change → expected specs table"]
        L4["L4 Fitness functions<br/>module boundaries + invariants"]
    end

    subgraph M["Pre-merge (this repo's CI)"]
        L5["L5 Mutation recall test<br/>mutate each file in the example app;<br/>every spec that fails must be selected"]
        L6["L6 Property + fail-safe tests<br/>missing, stale or corrupt map ⇒ full suite;<br/>selection ⊇ changed + failing + mandatory specs"]
        L7["L7 Full-suite parity<br/>run selected, then all specs;<br/>diff the failures (must match)"]
        L8["L8 Fresh-session agent review<br/>then human review of intent and evidence"]
    end

    L0 --> L1 --> L2 --> L3 --> L4 --> L5 --> L6 --> L7 --> L8
    L8 -. "escaped defect becomes a<br/>new golden or mutation case" .-> L3
```

## Layer details

| # | Layer | What it checks | When | Tooling (proposed) |
|---|---|---|---|---|
| L0 | Agent self-check | Obvious errors, before a human sees the work | During edits | Exact commands listed in `AGENTS.md`; the agent runs the whole suite, not only new tests |
| L1 | Per-edit hooks | Style, types | After every edit | Claude Code hooks: formatter, linter, type check |
| L2 | Unit tests | Pure logic: diff parsing, renames and deletes, map merge, rule matching, ordering | Pre-commit | `#[cfg(test)]` modules in each crate (`cargo test --workspace`) |
| L3 | Golden / oracle tests | Selection for each scenario in `examples/rails_app/README.md` (YAML, ERB, SQL, metaprogramming, STI, glob, global files), and for each shape of diff (delete, rename, multi-file, gitignored dependency, commit, branch switch, rebase, merge, stash, map update through `run`) | Pre-commit | Fixture-driven tests that drive the built CLI (`map`, `plan --json`) on a copy of the example app; they import nothing from the workspace crates |
| L4 | Fitness functions | Structure: the selector never imports the tracer, the CLI layer makes no git calls, the map schema is versioned, no network in `plan` unless `--server` is given | Pre-commit | Dependency-direction lint rules or tests |
| L5 | Mutation recall test | The core claim: if a change makes any spec fail, selection included it. Apply a small mutation to each source, config, SQL and view file, run the full suite, and assert failing specs ⊆ selected specs | PR CI | Script over `examples/rails_app` (115 examples, a few seconds per run). The map and selection come from the built CLI; the failing specs come from plain `rspec --format json`, independent of the tool |
| L6 | Property and fail-safe tests | Invariants: unknown file, missing, stale or corrupt map ⇒ full suite; selection always includes changed, previously failing and mandatory specs; same input ⇒ same output | PR CI | Property-based tests |
| L7 | Full-suite parity | End to end: for a set of scripted changes, run the selected specs and then the whole suite, and compare failures. This is the "full suite after merge" safety net, reproduced locally | PR CI | `parallel_rspec` on the example app |
| L8 | Agent and human review | Design, scope creep, new dependencies. A fresh-session agent reviews first so humans spend time on judgment | PR | `/code-review`, then a human |

**CLI contract tests** (`specmap-cli/tests/cli_*.rs`, plus the `trycmd` cases in `specmap-cli/tests/cmd/` that need no Ruby) run the built `specmap` on every combination of every command's flags. They check exit codes, output, and what is written to disk, not which specs are selected, which the golden tests own. Every command runs three ways: without `--root` from the project, with a relative `--root`, and with an absolute `--root=` from another folder. Each way is also crossed with the output format (FR9). There are four spellings: no flag, `--format pretty`, `--format=json` and `--json`. `init`, `plan` and the global checks run all four. `map` and `run` run pretty and JSON, alternating the two spellings of each across the `--root` ways, and each of those two commands has a pretty file and a JSON file that run in parallel. In JSON, the tests check that stdout is exactly the documented document and that progress and RSpec's output went to stderr. Each way is crossed with:

| Command | Combinations |
|---|---|
| `init` | `--force` on or off × config already there or not; running it twice |
| `plan` | no map, nothing changed, a model changed; the pretty lines match the JSON's specs; the map is never written |
| `map` | a map already there or not × a failing spec or not; exit code, summary line, the failing spec kept as previously failed |
| `run` | no map, nothing changed, nothing to run, a model changed, a changed spec that fails; exit code, the `running N of M` line, the map updated only when specs ran |
| `version` | every format × `--dry-run` on or off, from a folder that is not a project and from one with a map; the exact line or JSON document, the version matching the crate version, the map's `meta.json` version and `MINIMUM_RUBY`; nothing written. |
| `--dry-run` (FR10) | Every command, every `--root` way and every format (`init` and `plan` with all four spellings; `map` and `run` with pretty and JSON). Before and after each dry run, a snapshot of every file under the project root (content and modification time, `.git/` and `.specmap/` included) must be identical. An RSpec marker (`specmap-test-utilities/support/rspec-marker.rb`, loaded through `RUBYOPT`) records RSpec's arguments whenever RSpec starts, and must stay empty. Then the real command runs and must do what the dry run reported. For `init`: the same path, the same `overwritten`, the same error. For `plan`: the same output. For `map` and `run`: RSpec started with the reported arguments, the same specs, and exactly the reported leftovers deleted. The states covered are a map already there; no map; a model changed; nothing affected; and leftovers from older versions (`baseline/`, `baseline.json`, a staging folder). |
| `--debug` (FR12) | `init`, `map` and `run` in every `--root` way, in both formats (all four spellings for `init`), with and without `--dry-run`. Each runs once without and once with `--debug` from the same state. stdout and the exit code must be identical, with RSpec's timing normalized. The map files must be identical apart from timestamps. The non-debug stderr lines must be the same set: in JSON, RSpec's output and Ruby's warnings share stderr and interleave differently from run to run. Every added line must match `debug +<ms>ms <topic>: …`, and each command must log exactly its topics (`would` lines in a dry run). A secret value in `specmap.yml`'s `env` must never appear. Each of the six "no map" reasons is reproduced and named by the `map` topic. On a failure, the debug lines come before the error. `plan --debug` and `version --debug` exit 2. |
| Log files (FR13) | `init` creates `.specmap/logs/` and `init --dry-run` doesn't. Each of `init`, `map`, `run` and `plan` appends one run to today's UTC file. Every line must match the line format; one run's lines must share a process id, start with `Executing command` and end with success, `WARN … finished with exit code 1` (a failing spec) or `ERROR … failed … exit code 2` with its message (`init` without `--force`). Each main step is logged at `INFO`. A full run and a missing map's reason are logged at `WARN`. With `--debug`, the `DEBUG` lines must match the debug lines on stderr. Two concurrent commands append to one file with distinct process ids. A missing folder is recreated. A file where the folder should be leaves stdout and the exit code unchanged and prints one warning. A dry run, `version` and a bad `--root` write nothing. Log files never count as changed files. A secret `env` value never appears. |
| Location (FR14) | The example app is recorded in an ordinary project and in one under `tmp/log/vendor/bundle/coverage/node_modules/.specmap/`. The maps (specs, boot files, indirect dependencies, inventory) and the selection for the same change must be identical. Unit tests check that the sandbox copies the example app the same from an ordinary checkout and from one under those folders, and keeps nested folders that share their names (`spec/log/`). |
| rspec-rails default layout | The example app with `--require rails_helper` taken out of `.rspec` and `require "rails_helper"` at the top of every spec file. The app's boot files must be boot files, no spec file may be one, an initializer change must select everything, and a model change must still select only its dependents. |
| global | `--help`, each command's `--help` listing exactly its flags, unknown commands, unknown flags in every format, `--json` with `--format` rejected, an unknown `--format` rejected |

A bad `--root` (a missing folder, a file, or, for `plan`, `map` and `run`, a folder outside any git repository) must fail every command that takes `--root` with a one-line error naming the flag, exit code 1, and nothing written. In JSON, that error is the `{ "error": ... }` document on stdout, with nothing on stderr. A new command or flag needs a row here and its combinations in those files.

## Rules the layers enforce

1. **Fail toward running more.** Any uncertainty must widen the selection (L6).
2. **Recall over savings.** A change that reduces the selected set must show the same or better recall in L5 and L7.
3. **Explainable output.** Each selected test carries a reason, which makes golden diffs (L3) readable for agents and humans.
4. **Escapes become cases.** A missed failure found by L5, L7 or review is added to L3 or L5 before the fix merges.
5. **Phased delivery.** Build in small commits (map, then plan, then rules, then CI), each passing L2–L7 before the next starts, so a regression is confined to the latest increment.

## Requirement traceability

`cargo run -q --bin check-requirements` (a `bin/ci` step, after the build) ties `REQUIREMENTS.md` to the rest of the repository by ID. A requirement is a `### FRn` heading in `REQUIREMENTS.md`. The script reads three things:

- **Defined IDs:** every `### FRn` heading in `REQUIREMENTS.md`.
- **References:** every `FRn` in `README.md` and `docs/**/*.md`.
- **Test tags:** every `fr<N>` token in the name of a Rust function under `specmap-*/src/` or `specmap-*/tests/`. Tokens are split on `_`, so `fn fr3_fr7_selects_x()` tags FR3 and FR7.

It fails (exit 1) on:

- a requirement defined twice;
- a reference in the docs to an ID that `REQUIREMENTS.md` does not define;
- a test name tagged with an ID that `REQUIREMENTS.md` does not define.

It does not fail on a requirement with no tagged test. It lists those as `untested`, so the gap stays visible instead of being left out, and the summary line counts the requirements that have a tagged test. Tag a test by starting its function name with the lowercase ID: `fn fr10_plan_dry_run_changes_nothing()`. IDs are never reused or renumbered; retire a requirement in `REQUIREMENTS.md` and keep its heading.

The logic is in `specmap-core/src/requirements.rs` (pure) and `specmap-engine/src/requirements_files.rs` (reads the files), with unit tests next to each.

## What we deliberately skip (for now)

- **Browser or E2E video artifacts.** The tool has no UI. The equivalent is the golden-output and recall report.
- **Heavy static-analysis platforms (SonarQube and similar).** The codebase will be small, so lint plus fitness functions cover it.
- **Coverage-percentage gates.** L5 and L7 test the property we care about directly. Revisit if agents start deleting tests. `bin/ci` prints a coverage report for the Rust crates (when `cargo-llvm-cov` is installed) and `ruby/` from the e2e run, to show code no test reaches. It is a report, not a gate (see `docs/guides/ci.md`).
- **Any layer that needs the production app's repository** (backtests on its history, shadow mode in its CI, its post-merge runs). The example app has to be faithful enough that those aren't needed during development. Whenever the example app lacks something the production app has, the fix is to extend the example app and add a golden case.

## Open questions

- Do we need a baseline code-health check (the "refactor first" idea) once the codebase grows?
