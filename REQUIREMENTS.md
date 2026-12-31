# specmap — Goals & Requirements (DRAFT v0)

Status: draft for review. Open questions are marked **[?]** and collected at the end.

## 1. Goal

Build a CLI that, given a change (a git diff), outputs the **minimal set of tests that could fail because of it**, so CI and local pushes run a small fraction of the suite instead of all of it, without letting regressions reach the main branch.

Target project: a large Rails monorepo. The first target is its Rails app (RSpec, `parallel_tests`, Ruby 4.0, Postgres/pgvector, Sidekiq, many non-Ruby inputs). Other Ruby packages may come later. Packages in other languages (koa_app, mcp-apps, etc.) are out of scope: specmap is a Ruby-only tool (see "Scope" in `README.md`).

### Why

- Today every push to every branch runs the full package suite (`ci-rails-app.yml`, triggered on `push: **`). Cost and latency grow with the codebase.
- Research (Stripe, Shopify, Datadog, Mill, Evil Martians) shows dynamic dependency tracing plus a post-merge safety net cuts executed tests by 90–95% (Stripe) or about 40% (Shopify) with over 99.9% failure recall.

### Success metrics

| Metric | Target (initial) |
|---|---|
| Failure recall (failing tests on main that selection would have skipped) | ≥ 99.9% over a rolling window |
| Median tests selected per PR build | ≤ 10% of the suite |
| PR CI wall-time reduction (rails_app test job) | ≥ 50% median |
| Selection time (diff → test list) | < 10s |
| Map-building overhead on the main-branch run | ≤ 30% added to that run |
| Escaped regressions requiring a revert | tracked; alert if recall drops below target |

Targets are placeholders to be agreed on **[?]**.

## 2. Non-goals (v1)

- Replacing the full suite. A full run on main/deploy always stays as the safety net.
- ML-based prediction. Rejected by Shopify and Mill as non-deterministic. We want reproducible, explainable selection.
- Test parallelization or sharding (existing `parallel_tests` remains). We only supply the list of tests to run.
- Flaky-test detection and quarantine (possible later).
- Selecting tests in any language other than Ruby. This is permanent, not only for v1: specmap is a Ruby-only tool.

## 3. Core approach (from the research)

**Dynamic tracing builds a map, and a diff queries it.**

1. **Map build (on main):** run the suite (full run, post-merge or nightly) with tracing on. Record, per test, the files it depends on. Store as an inverted index `file → set<test>` plus a file-hash inventory.
2. **Selection (on PR/push):** diff against the base commit, find changed files, look them up in the index, union the tests, add the safeguard rules, and emit the list.
3. **Safety net:** always run the full suite after merge. Missed failures are caught there and fed back as signal.

### Trace signal (to decide)

| Option | Pros | Cons |
|---|---|---|
| File-open syscall interception (Stripe) | Cheap, captures YAML/fixtures/templates/SQL | Native component; macOS/Linux differences; misses code that is loaded but not opened (preloaded or bootsnap-cached) |
| Line coverage (Datadog, Crystalball) | Precise for Ruby, Ruby-only deps | 25–80% overhead; misses non-Ruby files and code-less classes |
| Method-call tracing (Shopify) | Precise graph | Overhead; needs patches for non-Ruby files |
| Hybrid: coverage + a `File.open`/`I18n`/ERB hook for non-Ruby files | Pragmatic in pure Ruby | Gaps in what is hooked |

Recommended starting point: **evaluate Crystalball (coverage + described-class + I18n strategies) and a file-access signal in a spike, then pick**. See Open Questions.

## 4. Functional requirements

### FR1 — `map` (build the dependency map)

`specmap map` builds the map in `.specmap/map/` (the command was first called `record`).
- Run the given test command with tracing enabled, per test example or per spec file (configurable granularity, default **spec file**).
- Output a versioned, portable map artifact keyed by commit SHA, tool version, Ruby version, and Gemfile.lock hash.
- Support merging partial maps, since `parallel_tests` shards produce one partial map each.
- Record root-scope or global dependencies (files touched by every test, such as `rails_helper`, `Gemfile.lock`, `config/application.rb`). A change to any of them selects everything.

### FR2 — `plan` (choose tests)
- Input: base ref (default the merge-base with `origin/main`), head (default working tree), optional map path or URL.
- Output: newline-delimited spec paths, plus an optional JSON report with a reason per selected test (which changed file triggered it). Explainability is required.
- Include in every selection:
  - Specs added or modified in the diff.
  - Specs that failed in the map build (previously failing stay selected).
  - Specs marked **mandatory** (see FR4).
  - Specs unmapped or new to the map (no data means run).
- Handle deleted and renamed files.
- Handle **map lag**: the map reflects main as of its commit. Changes between the map commit and the base must be diffed against the map commit too (Shopify's approach).
- **Fail safe:** if the map is missing, stale beyond a threshold, or corrupt, select the full suite. It never silently selects nothing.

### FR3 — `run` (convenience wrapper)
- `specmap run -- bundle exec parallel_rspec …` runs the selected list through the given command, so CI and local use match.

### FR4 — Safeguards and rules (config file in the target repo)
- **Always-run / mandatory specs:** globs for tests that rely on file discovery or have external dependencies.
- **Full-run triggers:** globs where any change selects everything (for example `Gemfile.lock`, `db/structure.sql`, `config/**`, CI config, `.ruby-version`).
- **Untracked file types:** a policy for changed files the map has no entry for (for example docs): ignore, run full, or run the owning package's tests.
- **Package scoping:** monorepo-aware. A change under `packages/X` only considers packages that depend on X (use the `package.json`/Gemfile path dependency graph for cross-package edges) **[?]**.
- **Migrations:** a migration change selects the full suite, or the model specs that touch the affected tables **[?]**.

### FR5 — Map storage and distribution
- Publish the main-branch map as a CI artifact or to S3 (the repo already uses AWS) and fetch it on PR builds.
- Keep the last N maps. Select using the nearest ancestor map of the PR base.
- Maps must be small and fast to load (inverted index of integer IDs, for example Roaring bitmaps if needed).

### FR6 — Reporting and metrics
- Emit per-build stats: tests selected vs total, trigger files, map age, selection time.
- A `verify` mode: on main, compare "what selection would have chosen" against actual failures, giving recall to feed the metrics above.

### FR7 — CI integration (GitHub Actions)
- Reusable composite action or workflow step for `ci-rails-app.yml`.
- A PR label or comment (for example `run-all-tests`) forces the full suite (Shopify: under 2% of PRs use this).
- Safe rollout flags: **shadow mode** (compute and log selection but still run everything), then enforce.

### FR8 — Local developer use
- `specmap plan --local`: compare the working tree and unpushed commits against the merge-base. Used in a `pre-push` hook (the repo has no hook manager for now). The Evil Martians workflow is the reference.
- Fetch the latest map on demand and don't run a full suite implicitly at checkout.

### FR9 — Output formats
Every command prints its result in one of two formats:

- **`pretty`** (the default): text for a person at a terminal.
- **`json`**: one JSON document for a script.

How it works:
- Choose with `--format pretty|json` on every command. `--json` is a shortcut for `--format json`, and passing both is an error (exit 2).
- In `json`, stdout holds exactly that one document (two-space indented, newline at the end), so it can be piped to `jq`. Progress lines and RSpec's own output (`map`, `run`) go to stderr instead.
- Exit codes are the same in both formats.
- An error in `json` prints `{ "error": "<message>" }` on stdout, with the same exit code as in `pretty`.
- `--help` stays text.

The document for each command, with keys in camelCase:

| Command | `json` document |
|---|---|
| `init` | `{ "path", "overwritten" }`: the absolute path written, and whether a config was already there (`--force`) |
| `map` | `{ "specFiles", "map": { "specs", "bootFiles", "failing" }, "failed", "exitCode" }`: the number of spec files recorded, the map's counts, the failing spec files, and RSpec's exit code |
| `plan` | `{ "total", "full", "fullReason"?, "selected", "skipped", "changedFiles" }`, unchanged from the `--json` that `plan` already had |
| `run` | `{ "total", "full", "fullReason"?, "selected", "ran", "failed", "exitCode" }`: the selection with reasons, the spec files run (empty when nothing was affected), the failing ones, and RSpec's exit code (0 when nothing ran) |

### FR10 — Dry run
Every command takes `--dry-run`. A dry run does all the reading and checking the real command does, then reports what it would change and changes nothing.

**What a dry run must not do:**
- write, replace or delete any file: `specmap.yml`, anything under `.specmap/` (`map/`, `traces/`, staging folders, the `baseline/` and `baseline.json` left by older versions);
- start the test command. RSpec has side effects of its own (the test database, `log/`, `tmp/`, whatever the specs do), and it is the slow part. So `map --dry-run` and `run --dry-run` never run a spec.

**What a dry run still does, exactly as the real command:**
- validate `--root`, load `specmap.yml`, read the map, hash the working tree, ask git for the files, and check the Ruby version;
- compute the selection (`run`).

It fails where the real command would fail, with the same message and exit code (for example `init --dry-run` without `--force` when `specmap.yml` exists), so a dry run predicts whether the real one will work. When nothing fails it exits 0, because what RSpec would return is unknown.

**Per command:**

| Command | A dry run reports |
|---|---|
| `init` | the path it would write, and whether it would replace an existing `specmap.yml` |
| `map` | how many spec files it would run, the exact test command, and the paths it would write or delete |
| `run` | the selection with reasons (the specs it would run, or that nothing is affected), the exact test command, and the paths it would write or delete. Nothing is written when nothing is affected, as in a real run. |
| `plan` | the same as without the flag. `plan` changes nothing, so `--dry-run` is accepted for scripts that pass it to every command, and has no effect. |

**Output (FR9):**
- In `pretty`, each planned change is a line starting with "would", for example `would write /app/.specmap/specmap.yml (replacing the existing file)`, `would run 9 of 55 specs: bundle exec rspec --require … spec/models/shelf_spec.rb …` and `would replace .specmap/map/`.
- In `json`, the document has `"dryRun": true`, and the fields only a real run can know are left out: the map's counts, `failed` and `exitCode`. The other fields:

| Command | `json` document in a dry run |
|---|---|
| `init` | `{ "dryRun", "path", "overwritten" }` |
| `map` | `{ "dryRun", "specFiles", "command", "writes", "removes" }` |
| `run` | `{ "dryRun", "total", "full", "fullReason"?, "selected", "command", "writes", "removes" }`. `command` is `null` and `writes` is empty when nothing is affected. |
| `plan` | its usual document, plus `"dryRun": true` |

`command` is the test command as an argument list. `writes` and `removes` are paths relative to the project root.

**Acceptance (tests):** for every command, in both formats and every `--root` mode, a dry run leaves the project exactly as it was: every file under the root, `.specmap/` included, keeps its content and modification time. A dry run of `map` and `run` must also never start RSpec. A spec that writes a marker file when it runs proves that. A dry run's report must match what the real command then does: same specs, same command, same paths.

### FR11 — `version` command
`specmap version` prints what someone needs when reporting a bug or checking a setup: the specmap version, the map format it reads and writes, the oldest Ruby it supports, and the platform it runs on.

**How it behaves:**
- It works from any folder. It needs no project, no `specmap.yml`, no git and no Ruby, and it takes no `--root`.
- It only reads values built into the tool. It starts no process and touches no file, so it is fast.
- It follows FR9: `--format pretty|json` and `--json`.
- It accepts `--dry-run` (FR10), which has no effect, since it changes nothing.
- It exits 0.

**Output:**
- In `pretty`, one line: `specmap/0.1.0 macos-aarch64` (name, version, then the OS and CPU architecture as Rust names them).
- In `json`: `{ "version", "mapVersion", "minimumRuby", "platform", "arch" }`, for example `{ "version": "0.1.0", "mapVersion": 8, "minimumRuby": "4.0.10", "platform": "macos", "arch": "aarch64" }`.

**Where each value comes from**, so it can't drift:

| Field | Source |
|---|---|
| `version` | the workspace version in `Cargo.toml` |
| `mapVersion` | `MAP_VERSION` in `specmap-core/src/types.rs` |
| `minimumRuby` | `MINIMUM_RUBY` in `specmap-core/src/ruby_version.rs` |
| `platform`, `arch` | `std::env::consts::OS` and `ARCH` |

It is a command of its own, not clap's `--version` flag.

**Acceptance (tests):**
- In both formats, from a folder that is not a project and from one that is, `version` exits 0 and prints the documented output.
- `version` matches the workspace version, `mapVersion` matches the version a recorded map's `meta.json` has, and `minimumRuby` matches `MINIMUM_RUBY`.
- `--dry-run` changes nothing in the output.
- `specmap --help` lists `version` among the commands.

### FR12 — Debug output
The commands that create or change files, `init`, `map` and `run`, take `--debug`. With it, they also log how they reached their result: what they read, what they decided and why, what they ran, and how long each step took. Without it, the output is exactly what it is today. `plan` and `version` change nothing and don't take the flag: they reject it as an unknown flag (exit 2).

**What `--debug` must not change:**
- stdout, in both formats (FR9). Debug lines go to **stderr only**, so `--json` output stays one clean document.
- the exit code, the files written, and the specs selected or run.
- the tracer. It runs inside the user's specs and stays as cheap as it is; `--debug` is about the CLI.

**Line format:** `debug +<ms>ms <topic>: <message>`. For example: `debug +412ms map: no map: meta.json version 6, expected 7`. `<ms>` is the time since the command started. The topics are stable, so they can be searched for. The messages are for people and may change.

**What it logs, by topic** (each command logs the topics it goes through):

| Topic | What it logs |
|---|---|
| `root` | the `--root` given, and the absolute folder it resolved to |
| `config` | the `specmap.yml` path, or that the defaults are used; the effective value of every key after defaults. For `env`, the variable names only, never their values, which can be secrets. |
| `map` | the map path; the version and counts it loaded, or **why it counts as no map**: missing, an unknown version, bad JSON, a missing file, counts that don't match `meta.json`, a `history` that isn't a list. Today all of these show only as "no map recorded". |
| `inventory` | the number of files git listed, how many `ignore_globs` and `.specmap/` removed, how many files the traces added, and the changed files |
| `ruby` | the Ruby version found, and the one the map was traced with |
| `selection` | each full-run check in order (no map, Ruby changed, full-run file, boot file), which one fired and on which file; otherwise how many specs each kind of reason selected |
| `rspec` | the exact test command, the environment variables specmap adds (`RUBYLIB`, `RUBYOPT`, `SPECMAP_ROOT`, `SPECMAP_TRACE_DIR`) with their values, the exit code, and how long it ran |
| `traces` | each trace file read (name and size), and the merged counts: specs, boot files, indirect dependencies, failures, Ruby version |
| `save` | the paths written and deleted, the history entry added, and how long the save took |
| `init` | the path, whether a config was already there, and `--force` |

**With the other flags:**
- `--debug` works in both formats and every `--root` mode.
- It works with `--dry-run` (FR10): the dry run logs the same reading and deciding, and the `rspec` and `save` topics describe what would happen.
- When the command fails, the debug lines logged up to the failure stay on stderr before the error, so the failure can be traced.

**Acceptance (tests):**
- For `init`, `map` and `run`, in every format, every `--root` mode, and with and without `--dry-run`:
  - **stdout and the exit code are identical** with and without `--debug`;
  - **the files written are the same**, apart from timestamps.
  - Without `--debug`, stderr has no `debug` line. With it, every line it adds matches the line format, and the topics the command goes through are present.
- Each "no map" reason is reproduced once and named by the `map` topic.
- No value from `specmap.yml`'s `env` ever appears in the output.
- `plan --debug` and `version --debug` exit 2 as unknown flags.

### FR13 — Log files
`specmap` keeps a log of what it did in the project, one file per day, so a run can be looked into after the fact: what was run, when, how long it took, whether it worked, and what it decided.

**Where:**
- The log folder is `.specmap/logs/`.
- **`specmap init` creates it**, next to writing `specmap.yml`. A command that logs and finds the folder missing (a project set up before this requirement, or a deleted folder) creates it, so logging never depends on `init` having run.
- `.specmap/` is never hashed, so log files never count as changed files and never select a spec. The one exception is the config file, `.specmap/specmap.yml`, which is always hashed.

**One file per day:**
- The file is `specmap-YYYY-MM-DD.log`, named by the UTC date at the moment of the write. A command that runs past midnight UTC continues in the next day's file.
- Lines are appended, so concurrent commands each write whole lines.
- `specmap` never deletes or rotates old log files (see "Open" below).

**Line format**:

```
2026-11-30T01:56:43Z INFO [P4821] specmap (52.3 MB): Executing command: specmap map --json
2026-11-30T01:56:44Z INFO [P4821] specmap::map (55.0 MB): Loaded map version 7: 55 specs, 34 boot files, 0 failing
2026-11-30T01:56:44Z WARN [P4821] specmap::selection (55.9 MB): Full run: Ruby changed: 4.0.10 -> 4.0.11
2026-11-30T01:57:12Z INFO [P4821] specmap::rspec (58.1 MB): RSpec exited with 0 in 27.94s
2026-11-30T01:57:13Z INFO [P4821] specmap (58.4 MB): Command executed successfully in 29.87s: specmap map --json
```

- **Time** in UTC with second precision, ending in `Z`.
- **Level**, one of `ERROR`, `WARN`, `INFO` and `DEBUG`.
- **`[P<pid>]`**, the process id, so the lines of two commands running at the same time can be told apart. `specmap` runs on one thread, so the process id is the useful identifier.
- **The module:** `specmap` for the command itself, and `specmap::<area>` for the rest. The areas are the FR12 topics: `specmap::config`, `specmap::map`, `specmap::inventory`, `specmap::ruby`, `specmap::selection`, `specmap::rspec`, `specmap::traces` and `specmap::save`.
- **The process's resident memory** in MB, with one decimal.
- **The message.**

**Levels:**

| Level | Written | Used for |
|---|---|---|
| `ERROR` | always | the command failed: `Command failed in <s>s with exit code <n>: <command line>`, followed by the error message |
| `WARN` | always | something that widened the selection or could surprise: a full run and its reason, a map that counts as missing and why (the FR12 reasons), leftovers from older versions deleted, and a command that ends with a non-zero exit code without failing (specs that fail): `Command finished with exit code <n> in <s>s: <command line>` |
| `INFO` | always | `Executing command: <command line>` when the command starts, `Command executed successfully in <s>s: <command line>` when it ends, and one line per main step: config loaded, map loaded with its counts, the selection summary (`<n> of <m> specs selected`), RSpec's exit code and duration, the map saved |
| `DEBUG` | only with `--debug` (FR12) | every FR12 debug line, with the topic as the module. `--debug` thus both prints to stderr and writes to the log. |

**Which commands log:**
- `init`, `map`, `run` and `plan`, once `--root` and `specmap.yml` are valid. Lines logged before that (the `root` debug line) are held and written right after `Executing command`, so nothing is lost and the order is kept.
- `version` doesn't log: it needs no project. Neither does a command that fails before `--root` is valid, since there is no project folder to write to.
- A **dry run** (FR10) writes nothing to the log. FR10 promises that a dry run writes no file, and the log is a file. `--dry-run --debug` still prints its debug lines on stderr. The log is a record of runs, not a result, so a dry run's `writes` (FR10) don't list it, and FR10's "same paths" check covers the map and the traces.

**Logging must never break a command:**
- If the log folder or file can't be written (permissions, a full disk), the command prints one warning on stderr (`specmap: could not write to <path>: <reason>`), goes on without logging, and keeps its exit code.
- Logging never changes stdout, so `--json` output stays one clean document.
- No value from `specmap.yml`'s `env` is ever written (the FR12 rule).

**Acceptance (tests):**
- `init` creates `.specmap/logs/` (and `init --dry-run` doesn't).
- After each logging command, today's UTC file has new lines, each matching the line format with a valid level, the process id of that run, a module and a memory figure.
- A successful command logs `Executing command` and `Command executed successfully in …`. A failing one (for example `init` without `--force`) logs `ERROR … Command failed in … with exit code 2`.
- A full run logs a `WARN` with its reason, and each "no map" reason is named.
- `DEBUG` lines appear only with `--debug`, and match the debug lines printed on stderr.
- Two commands on the same day append to the same file, and each line names its own process.
- A missing `logs/` folder is recreated. An unwritable one leaves the command's stdout and exit code unchanged and prints the one warning.
- A dry run leaves the log folder untouched, as FR10's tree snapshot already requires.
- `version` and a command with a bad `--root` create no log.
- After a logged run, `plan` reports no changed files.
- No `env` value appears in any log file.

**Open:** retention. `specmap` keeps every daily file. If they should be pruned (for example, keep the last 30 days), that is a separate decision.

### FR14 — Works from any location
specmap behaves the same wherever a project, or specmap itself, is checked out. A project under `/tmp/ci/vendor/app` gets the same map and the same selections as the same project under `/Users/me/app`.

**The rule:** folder names that are left out inside a project, such as `log/`, `tmp/`, `vendor/`, `coverage/`, `node_modules/`, `.git/` and `.specmap/`, are matched only against paths **relative to the project root**, never against an absolute path. The folders above the project root don't matter.

**Where it applies:**
- **The inventory:** `ignore_globs`, `full_run_globs`, `mandatory_test_globs` and `test_globs` are globs relative to the root.
- **The tracer:** its ignored prefixes (`vendor/`, `node_modules/`, `tmp/`, `log/`, `coverage/`, `.git/`) are checked on the path after the project root is removed.
- **specmap's own test suite:** the e2e sandbox copies `examples/rails_app` leaving out its `log/`, `tmp/`, `vendor/bundle/` and `.specmap/` (all but the config file). Those names are matched relative to `examples/rails_app`, so the suite runs from a checkout under `/tmp`, `/var/log` or a `vendor/` folder.

The CLI and the tracer already follow the rule. The e2e sandbox didn't: it matched those names anywhere in the absolute path, which broke in two ways.
- A repository checked out under a `/tmp/` folder (`/private/tmp/…` on macOS included) copied nothing, so every e2e test failed.
- In any checkout, a folder named `log/` or `tmp/` deeper inside the example app (`spec/log/…`, `lib/tmp/…`) was left out of the copy without a word.

**Acceptance (tests):**
- An e2e test records the example app twice: in a project whose absolute path contains `tmp/`, `log/`, `vendor/bundle/`, `coverage/`, `node_modules/` and `.specmap/` above the root, and in an ordinary one. The two maps must hold the same specs, boot files, indirect dependencies and inventory. A change to the same file must select the same specs in both.
- Unit tests check the sandbox's copy rule. It leaves out `log/`, `tmp/`, `.specmap/` and `vendor/bundle/` at the top of the example app, and keeps everything else, including folders deeper down that share those names. A small example app copied from an ordinary checkout and from one under `tmp/log/vendor/bundle/coverage/node_modules/.specmap/` must give the same files.

## 5. Non-functional requirements

- **Correctness over savings:** any uncertainty (unknown file, stale map, tooling error) degrades to running more tests, never fewer.
- **Deterministic and reproducible:** same map and same diff produce the same selection. The map base (commit) is recorded in the output.
- **Fast:** selection under 10s and map load under 2s on CI runners.
- **Low overhead tracing:** works with the existing SimpleCov usage if any **[?]**, and with `parallel_tests` and Ruby 4.0.
- **Observable:** structured logs plus the reason for every selection.
- **Portable:** runs on macOS (dev) and Linux (GitHub runners). Native components, if any, must build on both.
- **Easy to remove:** the CI fallback is "run everything" via a flag, with no coupling into the app's test code beyond a small helper.

## 6. Proposed architecture (to validate)

- **CLI language (decided):** Rust, in a qlty-style Cargo workspace (clap, serde, anyhow, thiserror, globset). The tracer lives in the test process as a Ruby file injected via `RUBYOPT`. See `docs/references/architecture.md`.
- **Components:**
  1. Tracer (runs inside the RSpec process, writes a partial map).
  2. Map builder or merger and store client.
  3. Selector (git diff to map lookup to rules to output).
  4. CI action and local hooks.
- **Map format:** JSON or msgpack with a file table and an inverted index. Versioned schema.

## 7. Rollout plan

1. **Spike (1–2 wks):** on `examples/rails_app` (a Rails 8.1 app that mimics a large production Rails app), measure tracing overhead and recall, comparing Crystalball against a file-access hook. Verify the expected-selection table in that app's README against real traces.
2. **MVP:** `map` and `plan` for `rails_app`, with rules, fail-safe, and explanations.
3. **Shadow mode** (rollout flag, FR7): `specmap run --shadow` runs every spec and reports what selection would have skipped and which of those specs failed, before enforcing. Not used during development.
4. **Enforce on PRs** with the full suite on main as the safety net and the force-full label.
5. **Extend:** local pre-push, other packages, auto-disable or quarantine of escapes.

## 8. Risks

| Risk | Mitigation |
|---|---|
| Untraced inputs (YAML, ERB, SQL, env, external services) cause missed tests | File-access hook, full-run trigger globs, mandatory tests, recall monitoring |
| Metaprogramming and autoloading hide dependencies (Zeitwerk, Rails concerns) | Trace actual loads and executions, not static analysis |
| Stale or lagging maps | Map-age threshold, lag diffing, fail to full |
| Tracing overhead slows main runs | Run mapping on a schedule or post-merge only, measure in the spike |
| Test-order dependence and shared DB state make a subset behave differently from the full run | Shadow mode comparison, run in random order consistently |
| Developer trust | Reasons for every selection, a force-full label, public recall dashboard |

## 9. Open questions

1. **Tracing signal (first version built):** a custom Ruby tracer with a C extension for the VM's compiled-file, call and raise events, plus class allocation, file open, render and I18n hooks. It began as a TracePoint on each project file. Its measured cost is in `docs/references/architecture.md`.
2. ~~CLI language~~ decided: Rust (first TypeScript, rewritten in Rust).
3. **Scope of v1:** `rails_app` only, or the whole monorepo with cross-package dependencies?
4. **Map storage:** GitHub Actions artifacts vs S3 vs cache? Who owns the bucket and permissions?
5. **Granularity:** spec file (simple, coarser) vs example level (finer, bigger map)?
6. **Migrations and schema changes:** always full suite, or table-level mapping?
7. **Success targets:** are the numbers in section 1 right? What is the current rails_app CI time and cost baseline?
8. **Ownership:** this lives in `spec-map/specmap`, in the `spec-map` organization, moved from a personal account.
9. **Existing coverage tooling:** does `rails_app` use SimpleCov, and does it conflict with line-based tracing?

## 10. References

- Stripe: https://stripe.dev/blog/selective-test-execution-at-stripe-fast-ci-for-a-50m-line-ruby-monorepo
- Shopify: https://shopify.engineering/spark-joy-by-running-fewer-tests
- Datadog: https://www.datadoghq.com/blog/engineering/ruby-test-impact-analysis/
- Mill: https://mill-build.org/blog/3-selective-testing.html
- Crystalball: https://github.com/pluff/crystalball
- Evil Martians: https://evilmartians.com/chronicles/lefthook-crystalball-and-git-magic
