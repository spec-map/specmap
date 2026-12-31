# Feature map

Everything `specmap` supports today, and what is still only planned. Status comes from the code in this repository and from the `specmap` gem in `specmap-ruby`; planned items come from `REQUIREMENTS.md`.

Legend: ✅ implemented · 🟡 partial · ⬜ planned (not built)

## 1. CLI commands

| Command | Status | What it does |
|---|---|---|
| `init [--root] [--force] [--format] [--json] [--dry-run] [--debug]` | ✅ | Writes a commented `.specmap/specmap.yml`, creating the folder, and a `.specmap/.gitignore` that ignores everything in it except `specmap.yml`. Refuses to overwrite the config without `--force`. An existing `.specmap/.gitignore` is never replaced. |
| `map [--root] [--format] [--json] [--dry-run] [--debug]` | ✅ | Runs every spec with the tracer and saves a fresh map (`.specmap/map/`). Exits with RSpec's exit code. |
| `plan [--root] [--format] [--json] [--dry-run]` | ✅ | Prints affected specs, one per line. Runs nothing. The first line on stderr is the verdict, such as `running 3 of 87 specs`, `running 87 of 87 specs (no map recorded)` or `no affected specs (0 of 87)`, the same text `run` prints and both put in `json` as `verdict`. Specs print on stdout in run order: changed, new and previously failing specs first, then specs of a changed dependency, route or mentioned constant, then mandatory specs, then the rest of a full run, each group by path. In `json` it adds that order as `order`, the reason for each spec, skipped specs, changed files and the total. |
| `run [--root] [--shadow] [--untraced] [--format] [--json] [--dry-run] [--debug]` | ✅ | Selects, runs only those specs traced in the plan's order, then updates the map. RSpec only keeps that order when the project's `config.order` is `:defined`; with `:random` it reshuffles. Runs the full suite when there is no map. Prints "no affected specs" and exits 0 when nothing is selected. With `--shadow` it runs every spec, still traced and saved, and reports the specs selection would have skipped and any of them that failed (a miss), as a `shadow: ...` line per miss and a `shadow` object in `json`. It never changes the exit code. With `--untraced` it runs only the affected specs, in plan order, with the plain `test_command` and `env`: no tracer, no map written, RSpec's exit code. An empty selection runs nothing and exits 0. `failed` is empty in the report, since only the tracer reports failing specs, so read the exit code. It cannot be combined with `--shadow`. This is the local flow for a developer, an agent or a pre-push hook. |
| Output formats: `--format pretty\|json` on every command, `--json` as a shortcut | ✅ | FR9. `pretty` is the default. In `json`, stdout holds one JSON document, progress and RSpec's output go to stderr, and errors print `{ "error": ... }` with the usual exit code. The shape of each command's document is in `REQUIREMENTS.md` FR9. |
| `--server URL` / `--server-branch NAME` on `map` and `plan` | ✅ | Record to and plan with a specmap server over API v1, with the key in `SPECMAP_API_KEY`. A server that cannot answer gives a full run and says why. `run` does not take them. See [Using a specmap server](../guides/server.md). |
| `version [--format] [--json] [--dry-run]` | ✅ | FR11. In `pretty`, prints one line, `specmap/<version> <os>-<arch>`, for example `specmap/0.1.0 macos-aarch64`. In `json`, the document also has the map format version and the oldest supported Ruby. Works from any folder, starts no process and writes nothing. `--dry-run` is accepted and has no effect. `specmap --version` is clap's own flag and prints `specmap <version>` only. |
| `--dry-run` on every command | ✅ | FR10. Reports what the command would write, delete or run, and changes nothing. No file is written and RSpec is never started. It still validates and reads everything, Ruby version included, so it fails where the real command would. `map` and `run` report the exact test command and the paths they would write or delete. In `json`, the document has `"dryRun": true`. `plan` and `version` accept it with no effect. |
| `--debug` on `init`, `map` and `run` | ✅ | FR12. Logs how the command reached its result to stderr, as `debug +<ms>ms <topic>: <message>` lines. It covers the root, the config (`env` names only), why a map was or wasn't loaded, the inventory counts, the Ruby, each full-run check and the reason counts, the test command with the variables specmap adds, each trace file, and the save. In a dry run it shows what would run and be saved. stdout, exit codes and files are unchanged. `plan` and `version` reject the flag. |
| Log files in `.specmap/logs/`, one per UTC day | ✅ | FR13. `specmap init` creates the folder, and any logging command recreates it if missing. `init`, `map`, `run` and `plan` append lines like `2026-11-30T01:56:43Z INFO [P4821] specmap (52.3 MB): Executing command: specmap map`, at `ERROR`, `WARN` and `INFO`, plus `DEBUG` (the FR12 lines) with `--debug`. Dry runs, `version` and a bad `--root` don't log. A log that can't be written prints one warning on stderr and never changes stdout or the exit code. |
| Works from any location | ✅ | FR14. Folder names left out inside a project (`log/`, `tmp/`, `vendor/`, `coverage/`, `node_modules/`, `.git/`, `.specmap/`) are matched only against paths relative to the project root, so a project or a specmap checkout under `/tmp/…` or a `vendor/` folder behaves the same as anywhere else. |
| `verify` / `plan --local` / git-ref flags | ⬜ | Planned (FR6, FR8). Today `plan` diffs the working tree against the map's hashes, not a git ref. A ref flag (`--against`) is not planned for selection: a ref newer than the map would hide changes made since the map was recorded, which narrows the selection. A watch mode is not built. |

## 2. Change detection

| Feature | Status | Notes |
|---|---|---|
| Content-hash inventory (sha256) of tracked and untracked, non-ignored files, plus every file the map traced | ✅ | Comes from `git ls-files -co --exclude-standard` and the paths in `root`, `specs` and `indirect_dependencies`; hashed in batches of 64. A gitignored file a spec read is therefore still detected when it changes or disappears. |
| Diff against the map inventory (added, modified, deleted files) | ✅ | Renames show up as a delete plus an add. |
| Ignore globs | ✅ | Files `specmap` never looks at: not hashed, so a change selects nothing, and never run when they are spec files. Default: `**/*.md`, `docs/**`, `log/**`, `tmp/**`, `coverage/**`, `node_modules/**`, `vendor/**`. |
| Diff against a git ref or merge-base, map lag handling | ⬜ | Planned (FR2). |

## 3. Selection rules

Pure function in `specmap-core/src/selection.rs`. It selects more specs when unsure, never fewer.

| Rule | Status | Reason reported |
|---|---|---|
| No map → run everything | ✅ | `full-run` ("no map recorded") |
| Corrupt or unknown-version map → treated as no map | ✅ | `full-run` |
| Ruby in use differs from the map's, or is unknown → run everything | ✅ | `full-run` ("Ruby changed: 4.0.10 -> 4.0.11", "Ruby in use is unknown …"). Read with `ruby -e 'print RUBY_VERSION'` in the project directory. |
| Full-run globs changed → run everything | ✅ | `full-run` ("full-run file changed: …"). Default: `Gemfile`, `Gemfile.lock`, `.ruby-version`, `.rspec`, `db/schema.rb`, `db/structure.sql`. `specmap.yml` itself always counts as one, whatever `full_run_globs` says: it sets the environment, the test command and the globs the map was built under. List it in `ignore_globs` to opt out. |
| A boot file changed → run everything | ✅ | `full-run` ("boot file changed: …") |
| A new file in a folder where every file of its type is a boot file → run everything | ✅ | `full-run` ("boot file added: …"). Covers folders loaded whole at boot (`config/initializers/`, `spec/support/`, `spec/factories/`). Files in folders below count too. New specs and new files at the top of the project are left out. |
| A constant registry changed (opt-in `constant_registries`) → specs that mention the changed constants | ✅ | `constant-mentioned` (registry and constants). A change to anything but constant lines, or no snapshot, falls back to the boot-file rule. See `docs/references/architecture.md`, "Constant registries". |
| A boot file under `dependents_only_globs` changed (opt-in) → the specs that depend on it | ✅ | `dependency-changed`. A file no spec depends on, a new file, or another boot file changing too still runs everything. See `docs/references/architecture.md`, "Boot files selected by their dependents". |
| A route file changed (opt-in `route_files`) → specs that handle requests or build URLs | ✅ | `route-changed` (route files). Another boot file changing too still runs everything. See `docs/references/architecture.md`, "Route files". |
| Spec file itself changed | ✅ | `spec-changed` |
| Spec is new to the map | ✅ | `new-spec` |
| Spec matches a mandatory glob | ✅ | `mandatory` |
| Spec failed last time and hasn't passed since | ✅ | `previously-failed` |
| A dependency of the spec changed | ✅ | `dependency-changed` (lists the files). Follows indirect dependencies transitively. |
| Stale-map threshold, map age | ⬜ | Planned (FR2). |
| Package scoping for monorepos, migration → table mapping | ⬜ | Planned (FR4). |

## 4. Tracing (the `specmap` gem, in `specmap-ruby`)

The tracer is injected with `RUBYOPT=-rspecmap/tracer_entry` (the gem's load paths in `RUBYLIB`, so a path with a space works). That entry file is written in syntax every Ruby parses and loads the tracer only on a supported Ruby, because every program the specs start inherits `RUBYOPT`: a child process on an older Ruby runs untraced instead of dying on the tracer's syntax (#140). The injection also adds `--require` for RSpec. It writes one `trace-<pid>.json` per process.

| Signal | Status | What it captures |
|---|---|---|
| Executed files per spec | ✅ | A C extension (`ext/specmap_native/specmap_native.c` in `specmap-ruby`) hooks the VM's compiled-file and raise events, and enables a call and block-call hook for each project file it sees compiled, on every thread: any method or block call in a project file, plus load time, plus code evaluated with a project path. Drained once per top-level example group. |
| Tracer gem lookup | ✅ | The tracer is the `specmap` gem, in the project's bundle, and its C extension is compiled when the gem is installed. Before a traced run, specmap asks the gem for a probe (`bundle exec ruby -e` when the project has a Gemfile) with a 30 s limit: gem version, trace payload version, whether the extension loaded, and the gem's load paths, which go first in `RUBYLIB` for the run. A missing gem, an extension that did not build, or a payload version other than the one this specmap reads stops `map` with an error that says why, and makes `run` run every spec untraced. Neither saves a map. A trace that says the extension did not load in a worker, or carries another payload version, is refused. |
| Boot ("root") phase | ✅ | Everything run before spec files load. A change to a root file selects everything. |
| Spec-file load phase | ✅ | Constants autoloaded by `RSpec.describe Foo` are attributed to that spec file. |
| Class instantiation (`new`, `allocate`) | ✅ | Records the class, its ancestors and lexical namespaces (`Lending` for `Lending::Hold`). Catches code-less classes. |
| Constant resolution (`const_get`, `constantize`) | ✅ | Covers routes that constantize controllers, and specs that only resolve a constant. |
| File opens (`File.read/readlines/foreach/binread/open/new`, `IO.*` including `IO.copy_stream`, `Kernel#open` and `Kernel.open`), with a `String` or anything with `to_path` such as `Pathname` (`Rails.root.join(...)`) | ✅ | Data files (YAML, SQL, JSON) become a dependency and an **indirect dependency** from the project file that opened them. |
| Existence checks made by project code (`File.exist?/file?/directory?/readable?/size?/zero?`, `FileTest.*`, `Dir.exist?/empty?`, and `Pathname#exist?/file?/directory?`) | ✅ | The path becomes a dependency and an indirect dependency whether or not it is there, so creating a file or folder that code only checked for selects the specs that checked (#104), and so does deleting one. Checks made by a gem are left out: Rails probes `public/` for every request (see `known_gaps.md`). |
| Indirect dependencies (file → files it opened, loaded, or first called from a class-level method in a spec) | ✅ | Followed transitively, so a spec that only executes `plan_lookup.rb` still depends on `config/pricing.yml`, and a spec that reads a cached value depends on the file the value came from. |
| Raised exceptions (`raise Klass`) | ✅ | Credits the error class like an instantiated class, from a raise event hook in the native extension (#167). |
| `Data.define` and `Struct.new` classes | ✅ | Credited when one is built with `new` or `[]` (#168). |
| Stubbed classes (`allow(Klass).to receive`, `expect(...).to receive`) | ✅ | Credits the class of the stubbed object, through `RSpec::Mocks::Space#proxy_for` (#169). |
| Constants a spec file names | ✅ | A textual scan of the spec file when its group ends; each resolved constant's file is a dependency (#169). |
| Sidekiq enqueues (`perform_async`, `perform_in`, `perform_at`, `perform_bulk`, `set`) | ✅ | Credits the job class (#173). |
| FactoryBot factories | ✅ | Building a factory credits the file that defines it and the files of its parents. Not covered: `FactoryBot.modify`, and a global `trait` or `sequence` without a block. |
| Rails fixtures | ✅ | Credits the files of every fixture set the group declares, before each example (#122). |
| Forked children and `exec` | ✅ | What a child ran is added to the spec that forked it, and the child writes its own trace. |
| Rails view rendering | ✅ | Subscribes to `render_template`, `render_layout` and `render_partial`, so cached renders are covered. |
| I18n lookups | 🟡 | Indirect dependency from the calling file to every locale file. Safe but over-selects. |
| Only files under the project root count | ✅ | Gems, `vendor/`, `node_modules/`, `tmp/`, `log/`, `coverage/` and `.git/` are ignored. |
| External processes, non-Ruby runtime inputs | ⬜ | Known gap (`docs/references/known_gaps.md`). |

## 5. Map

| Feature | Status | Notes |
|---|---|---|
| Versioned map directory (`version: 8`): `meta.json` plus `fingerprints`, `boot-files`, `dependencies`, `indirect-dependencies`, `failed`, `registries` | ✅ | `.specmap/map/`. `meta.json` also records the tool and Ruby versions, the git commit, entry counts and the history of the runs that built the map (newest 50). |
| Raw traces of the last traced run | ✅ | `.specmap/traces/`, replaced on every run. |
| Atomic writes (temp file then rename) | ✅ | Readers never see a half-written file. |
| Merging traces from several processes | ✅ | Union of root, specs and indirect dependencies (parallel-worker ready). |
| Incremental update after a partial run | ✅ | Specs that ran add what they used to their old dependencies (a branch taken in any recorded run stays a dependency); specs that didn't keep theirs. Indirect dependencies accumulate. Delete `.specmap/map/` and run `specmap map` to start over. |
| Root files replaced only on a full run | ✅ | |
| Deleted specs pruned; failure list tracked | ✅ | Failed specs are kept until they pass. |
| Shared storage (S3, CI artifacts), multiple maps, schema migrations | ⬜ | Planned (FR5). |

## 6. Configuration (`.specmap/specmap.yml`)

Everything `specmap` owns in a project is in `.specmap/` under the project root: the config file, `.specmap/specmap.yml`, next to the map (`map/`), the last traced run's raw traces (`traces/`) and the logs (`logs/`). The folder is fixed. Commit the config file, and ignore the rest of the folder: `.specmap/*` followed by `!.specmap/specmap.yml` in `.gitignore`. The folder is never hashed, even when git doesn't ignore it. The config file is the exception: it is hashed even when git ignores it, so a change to it is always seen.

| Key | Default | Purpose |
|---|---|---|
| `version` | none, required | The format of the config file, a whole number. It is not the version of `specmap`. `specmap` reads exactly one format, currently `1`. `specmap init` writes it. |
| `test_runner` | `"rspec"` | Only `rspec` is accepted; anything else errors. |
| `test_globs` | `["spec/**/*_spec.rb"]` | How spec files are discovered. Globs that match no spec file are an error for `map`, `run` and `plan` (dry runs included): RSpec would otherwise run its whole default suite on `map`, and `run` would pass while running nothing. |
| `test_command` | `["bundle","exec","rspec"]` | Command used to run specs. Paths are appended. Its first entry must name a program: an empty list or an empty first entry is a config error. |
| `mandatory_test_globs` | `[]` | Specs that always run. |
| `full_run_globs` | see §3 | Changes that select everything. A change to `specmap.yml` does too, unless `ignore_globs` lists it. |
| `ignore_globs` | `**/*.md`, `docs/**`, `log/**`, `tmp/**`, `coverage/**`, `node_modules/**`, `vendor/**` | Files `specmap` never looks at. They are not hashed, so a change to one selects nothing, even when a spec is known to read it: keep the globs away from files that specs read (see `known_gaps.md`). A spec file they match is never discovered, so never run. Setting the key replaces the whole default list, so repeat the defaults you still want. The config file is only ignored when the list names `.specmap/specmap.yml` itself; a wider glob such as `.specmap/**` doesn't count. |
| `env` | `{}` | Extra env vars for the traced process (for example `RAILS_ENV`). A `RUBYOPT` or `RUBYLIB` set here is kept: the tracer's `-rspecmap_tracer_entry` and its folder are added to it. |
| `constant_registries` | `[]` | Boot files that only list constants (a feature flag registry). A change selects the specs that mention the changed constants instead of every spec. Only for files whose boot-time readers cannot change what other specs do. |
| `route_files` | `[]` | Route files (`config/routes.rb`, `config/routes/*.rb`). A change selects the specs that handle requests or build URLs instead of every spec. Only for files that just declare routes. |
| `max_map_age_hours` | unset | A map older than this many hours makes the next `run` a full run that records a fresh map, with the reason `map is Nh old, over the max_map_age_hours limit of Mh`. A map whose age cannot be read does the same while a limit is set. Unset means no limit. `--debug` and the log show how old the map is. |
| `dependents_only_globs` | `[]` | Boot files where a change selects only the specs that depend on them (`spec/factories/**`). A file no spec depends on still runs every spec. Only for files that define things a spec has to use, not for files that change shared state while they load. |

Missing config file → defaults. Values for `env` may be strings, numbers or booleans and are passed as strings.

The config is strict, because a setting that is silently ignored narrows the selection:

- A file with no `version` is an error that lists what changed in the format since files had none, so an old file is never read under new rules. An empty file is one too. A `version` lower than the current one is the same error, listing the changes since that version. A higher one is an error saying to upgrade `specmap`. The version is checked before any other key.
- The version goes up when an existing file would be rejected or would mean something else: a renamed or removed key, a key that changes what it does, a changed default list. A new optional key leaves it alone. Each bump adds its changes to `FORMAT_CHANGES` in `specmap-config/src/config.rs`, which is what the error prints.
- An unknown key is an error (a typo such as `mandatory_test_glob` would otherwise do nothing).
- `state_dir`, which used to move the map, traces and logs to another folder, is an error saying the folder is now always `.specmap/`. Remove the key, then move the old folder's `map/` into `.specmap/` or run `specmap map`.
- `global_globs`, the old name of `full_run_globs`, is an error that names the new key. So is `inventory_excludes`, which was merged into `ignore_globs`: the error says to move its globs there.
- A key with the wrong type is an error (`full_run_globs: Gemfile` instead of a list). An empty value falls back to the default.
- `full_run_globs`, `ignore_globs` and `mandatory_test_globs` match dotfiles and files inside dot directories: `config/**` matches `config/.env`. `test_globs` discovery skips dot directories, as RSpec's own discovery does.

## 7. Library API

There is none for now. The crates (`specmap-config`, `specmap-core`, `specmap-engine`) are internal to the workspace and are not published (`publish = false`). The TypeScript package used to export `selectSpecs`, `mergeTraces`, `updateMap` and others; the same functions are `pub` in `specmap-core`.

## 8. Test runner integration

| Feature | Status |
|---|---|
| RSpec, run through the configured `test_command`. The tracer reports failing spec files through an RSpec reporter listener, so no JSON formatter is needed | ✅ |
| `parallel_rspec`: set it as `test_command`. Each worker writes its own trace and the CLI merges them. The golden suite runs through it with 2 workers (`specmap-cli/tests/golden_workers.rs`) | ✅ |
| Minitest and other Ruby test runners | ⬜ |

Other languages are out of scope for good. See "Scope" in `README.md`.

## 9. Verification and CI of this repo

| Feature | Status | Where |
|---|---|---|
| Unit tests (selection, map, mutations helper) | ✅ | inline `#[cfg(test)]` modules in each crate |
| Command cases: help, usage errors, `version`, `init --dry-run` | ✅ | `specmap-cli/tests/cmd/` (`trycmd`) |
| Golden e2e tests: change → expected specs, on the example Rails app | ✅ | `specmap-cli/tests/golden.rs` |
| Diff-shape e2e tests: deletes, renames, multi-file changes, gitignored dependencies, commits, branch switches, rebases, merges, staged changes, stash, and map updates through `run` | ✅ | `specmap-cli/tests/diff_shapes*.rs` |
| Mutation-recall e2e: mutate each file; every spec that then fails must be selected | ✅ | `specmap-cli/tests/mutation.rs`, `specmap-cli/tests/support_e2/mutations.rs` |
| Example Rails 8.1 app (Postgres, Sidekiq, policies, forms, preloaders, YAML/SQL inputs, STI, mailers, factories) | ✅ | `examples/rails_app/` |
| Local-only CI: `bin/ci`, `--fast`, `--signoff` (posts a `signoff` status through `gh signoff`) | ✅ | `bin/ci`, `docs/guides/ci.md` |
| Coverage report for the Rust crates (`cargo-llvm-cov`, when installed) from the e2e run, printed by `bin/ci` | ✅ | `bin/ci`, `docs/guides/ci.md` |
| `cargo fmt --check`, Clippy with `-D warnings`, Rust toolchain pin | ✅ | `rust-toolchain.toml`, `bin/ci` |
| Fitness-function tests, property tests, full-suite parity test | ⬜ | `docs/references/verification.md` (L4, L6, L7) |

## 10. Planned (from `REQUIREMENTS.md`)

- Map storage and distribution: S3 or artifacts, last-N maps, nearest-ancestor lookup (FR5)
- Map freshness (from #233, the age limit `max_map_age_hours` is built): a guard against two recorders writing the map at once, for example a lock file that records the process id and time so a crashed holder's lock can be told from a live one, while other runs keep selecting with the old map. Today the CI guide asks for one recording runner and serialized main jobs (FR5)
- Map age in the normal output of `plan` and `run`, in the verdict line or the `json` report. Today it shows only in `--debug` and the log (FR9)
- The rest of a client/server mode (from #239). `map` and `plan` can record to and plan with a server over API v1 (see [Using a specmap server](../guides/server.md)), and the server lives in the `specmap-server` repository. What is not built: `run` with a server, and the central queue that CI nodes pull specs from. The original description: a hosted service that owns the map and the selection decision, and a thin runner that sends a snapshot of file hashes and runs the plan it gets back, with a central queue that CI nodes pull specs from. Not started. It would change specmap from a local tool into a service, so it needs a scope decision first, and it must keep falling back to a full run when the service is unreachable or slow (rule 2), keep `selection.rs` pure (rule 4), and give the wire format its own version (rule 6). File hashes and spec names would leave the machine
- Reporting: per-build stats, recall `verify` mode (FR6)
- GitHub Actions integration: force-full label (FR7). The full-suite backstop on the default branch is a documented convention (`specmap map` in the main job), not something specmap detects: see `docs/guides/map_in_ci.md`. Shadow mode is built as `run --shadow`, but a CI recipe for it is not written
- Local pre-push hook (FR8)
- Monorepo package scoping and migration-aware selection (FR4)
- Granularity below spec-file level, if needed (open question 5)
