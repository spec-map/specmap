# specmap

specmap brings Selective Test Execution (STE) to RSpec. STE is the idea that a change should run only the tests it can affect, not the whole suite. specmap records which project files each spec touches, then reruns only the specs whose files intersect with the change. When it can't be sure, it runs more specs, never fewer.

The approach follows [Stripe's work on selective test execution](https://stripe.dev/blog/selective-test-execution-at-stripe-fast-ci-for-a-50m-line-ruby-monorepo). The CLI is written in Rust and the tracer in Ruby. Developer documentation starts at [`docs/README.md`](docs/README.md).

## Install

How to distribute the Rust binary is not decided yet, so for now build it from source. It needs the Rust toolchain pinned in `rust-toolchain.toml`, and the project you trace needs Ruby 4.0.10 or later.

```sh
cargo build --release
./target/release/specmap init
```

Commit `.specmap/specmap.yml`. How to distribute the binary is open: [Distributing and releasing specmap](docs/guides/distribution.md) records it, and its npm instructions describe the earlier TypeScript package and are out of date.

## Use

```sh
specmap map     # run the whole suite traced and save the map in .specmap/map/
# ...edit a file...
specmap plan    # print the affected specs (add --json for the reasons)
specmap run     # run the affected specs and update the map
```

## How it works

1. **Map.** `specmap map` runs the whole suite once with a small tracer inside Ruby. For each spec, it notes every project file the spec uses. It saves that list, the map, along with a fingerprint of every file in the project.
2. **Plan.** After you change code, `specmap plan` compares the files against those fingerprints to find what changed, and prints the specs that used a changed file, plus any new spec. Each one comes with the reason it was picked. `plan` runs nothing. `specmap run` runs the same selection traced and updates the map.
3. **When unsure, run more.** The worst thing specmap could do is skip a spec that would have failed, so any doubt widens the selection. It runs the whole suite when there is no map, when the Ruby version changed, or when a file that affects everything changed: `Gemfile`, `Gemfile.lock`, `.ruby-version`, `.rspec`, `db/schema.rb`, `db/structure.sql`, `.specmap/specmap.yml`, or a file loaded when the app boots. [Boot files](docs/references/boot_files.md) explains the last one and how to narrow it.

**Which files it watches.** specmap follows git's ignore rules. It asks git for the project's files (`git ls-files --cached --others --exclude-standard`): every committed file, plus every new file git doesn't ignore. Any `.gitignore` is honoured, along with `.git/info/exclude` and your global ignore file. To leave out files git doesn't ignore, use `ignore_globs` in `.specmap/specmap.yml`. Changes are found by comparing file hashes with the map, not by a git diff, so a file the specs read that git cannot see (build output, generated files) must be traced to be noticed. See [Keeping the map up to date in CI](docs/guides/map_in_ci.md).

**What it can't see.** Some changes are invisible to the tracer, such as environment variables, database contents, or code run by another program. A gap can make specmap skip a spec that should have run, or only run extra ones. [Known gaps](docs/references/known_gaps.md) lists each gap and how to cover it in `.specmap/specmap.yml`.

## Scope

specmap works on Ruby projects that use RSpec only, and support for other languages is not planned.

- **Ruby 4.0.10 or later.** On an older Ruby, `map` and `run` stop with an unsupported-Ruby error before running anything, because the tracer can't record there.
- **The `specmap` gem, in the project's bundle.** The tracer is the `specmap` gem from [`specmap-ruby`](https://github.com/spec-map/specmap-ruby): add `gem "specmap"` to the test group of the Gemfile. The gem compiles a small C extension when it is installed, so `bundle install` needs a C compiler and the Ruby headers (Xcode's command line tools on macOS, `build-essential` and the Ruby development package on Debian or Ubuntu). Without the gem, or if the extension did not build, or if the gem writes another trace payload version than this specmap reads, `map` stops with an error that says why and the map is left unchanged, and `run` runs every spec untraced, says why, and does not update the map.
- **Minitest is not supported.** Only RSpec specs can be selected and run.
- **Built for Rails.** It is tested on a Rails 8.1 example app ([`examples/rails_app`](examples/rails_app)). The tracer has hooks for view and partial rendering, I18n lookups, Zeitwerk autoloading, and Rails 8's lazy routes, and it treats the files `rails_helper.rb` loads at boot as boot files.
- **Plain Ruby projects are untested.** Without Rails those hooks do nothing, and the rest of the tracer should still work, but no test covers a project that isn't a Rails app.

## Commands and options

- **Config.** `specmap init` writes a commented `.specmap/specmap.yml`. It also writes `.specmap/.gitignore`, which ignores everything in the folder except `specmap.yml`. Commit both. An existing `.specmap/.gitignore` is left as it is, even with `--force`.
- **Output.** Every command takes `--format pretty|json` (`--json` for short). `pretty` is the default. `json` prints one JSON document on stdout, and an error is printed as `{"error": "..."}` on stdout. A usage error exits with 2 and a runtime error with 1.
- **Dry run.** Every command takes `--dry-run`, which reports what it would write, delete or run, and changes nothing. `map` and `run` never start RSpec in a dry run.
- **Debug.** `init`, `map` and `run` take `--debug`, which also logs to stderr how they reached their result: why there was no map, which full-run check fired, the exact RSpec command.
- **Logs.** `init`, `map`, `run` and `plan` keep a daily log in `.specmap/logs/specmap-YYYY-MM-DD.log`, with `ERROR`, `WARN` and `INFO` lines, and `DEBUG` with `--debug`.
- **Server.** `map` and `plan` take `--server URL` (or `SPECMAP_SERVER_URL`) and the key in `SPECMAP_API_KEY` to keep the map on a specmap server. See [Using a specmap server](docs/guides/server.md).
- **Parallel specs.** To use `parallel_rspec`, set `test_command: ["bundle", "exec", "parallel_rspec", "-n", "4"]` in `.specmap/specmap.yml`. See [Architecture](docs/references/architecture.md).

## Development

Contributor setup (Rust, Docker, Ruby, the GitHub CLI) is in [Running CI locally](docs/guides/ci.md).

```sh
cargo test --workspace                          # unit tests and trycmd cases
cargo test --workspace -- --include-ignored     # adds the e2e suite (Docker, Ruby, Postgres)
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings
bin/ci --fast       # all checks except the e2e suite
bin/ci --signoff    # full run, then sign off on HEAD
```

To try a change on the example Rails app, build the CLI and run it from `examples/rails_app`:

```sh
cargo build
cd examples/rails_app && docker compose up -d --wait && bundle install \
  && RAILS_ENV=test bin/rails db:create db:migrate
../../target/debug/specmap map --root .
../../target/debug/specmap plan --root .
../../target/debug/specmap run --root .
```

There is no remote CI: checks run locally, and a passing run is signed off with `gh signoff`. PRs are squash-merged with Conventional Commit titles, see [Contributing](CONTRIBUTING.md).
