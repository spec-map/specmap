# How the CLI traces Ruby from Rust

`specmap` is a Rust program, and it finds out which files each RSpec spec uses. It does not trace anything itself. It starts your test command as a child process, arranges for a small Ruby file to load inside that process, and reads the JSON files the Ruby side writes when it exits. The tracing is done in Ruby, by Ruby.

This page explains that hand-off. The details of each hook and each rule are in [Architecture](architecture.md).

## The two halves

| Half | Language | Runs where | Job |
|---|---|---|---|
| CLI (`specmap`) | Rust | Its own process | Hash files, decide which specs to run, start RSpec, merge the results into the map |
| Tracer (the `specmap` gem, `lib/specmap/`) | Ruby | Inside your test process | Watch what each spec uses, write it to a file at exit |

The two never talk while the specs run. The only links between them are environment variables going in and files coming out.

## How the tracer gets into the Ruby process

`specmap map` and `specmap run` start your `test_command` with four extra environment variables (`specmap-engine/src/rspec.rs`):

| Variable | Value | Effect |
|---|---|---|
| `RUBYOPT` | `-rspecmap/tracer_entry`, added to any value already set | Ruby reads `RUBYOPT` at startup as extra command-line options, so every Ruby process requires that file first, before Bundler and before Rails |
| `RUBYLIB` | the load paths of the `specmap` gem, put in front of any value already set. The gem reports them when specmap probes it through the project's bundle | Ruby finds the file by name, in every Ruby process, including `bundle` itself |
| `SPECMAP_ROOT` | the project root | The tracer records only files under it |
| `SPECMAP_TRACE_DIR` | a temporary folder | Where the tracer writes its result |

The CLI also adds `--require specmap/tracer_rspec` to the RSpec arguments. That file is the part that knows about spec files and example groups.

Nothing in the project changes. No gem is added, and nothing is written into `spec_helper.rb`.

`specmap/tracer_entry.rb` is written in syntax every Ruby parses and loads the tracer only on a supported Ruby. Every program the specs start inherits `RUBYOPT`, so a child process on an older Ruby runs untraced instead of failing on the tracer's syntax.

## What the tracer does once loaded

It uses hooks that Ruby and the frameworks provide:

- **VM event hooks, in a C extension.** The VM reports when a file is compiled, when a method or block is called and when an exception is raised. A small C extension (`ext/specmap_native/specmap_native.c` in `specmap-ruby`) receives those events without running any Ruby, keeps only files under the project root, and writes them into hashes the Ruby tracer reads. The CLI compiles it the first time it runs, with the C compiler and headers of the Ruby that runs the specs, and caches it in the temporary folder by Ruby version and source. Without a compiler, `map` stops with an error and `run` runs every spec untraced.
- **Prepended modules.** It wraps methods such as `File.read`, `File.exist?`, `Class#new` and `require`, so it sees data files being opened, classes being built and files being loaded.
- **Framework hooks.** Rails render notifications, `I18n.translate`, FactoryBot, RSpec mocks and Sidekiq enqueues.

It also listens to RSpec's reporter, which says when each top-level example group starts and ends. That is how a file is attributed:

- Whatever was seen between "group started" and "group finished" belongs to that group's spec file.
- Whatever was seen before the first spec file loaded is a boot file.

When the process exits, the tracer writes `trace-<pid>.json`. With `parallel_rspec`, each worker writes its own.

## What the CLI does with the result

1. Waits for the test command to finish and keeps its exit code.
2. Reads every trace file and merges them.
3. Hashes the project's files. These are the fingerprints.
4. Writes the map under `.specmap/map/`, and copies the raw trace files to `.specmap/traces/`.

## Why `plan` runs no specs

`specmap plan` only compares:

1. It hashes the working tree.
2. It diffs the hashes against the map's fingerprints to get the changed files.
3. It looks up which specs list those files.

The one Ruby call it makes is `ruby -e 'print RUBY_VERSION'`, to check that the Ruby has not changed since the map was recorded.

## The whole flow

```
specmap map
  └─ specmap: start the test command with RUBYOPT=-rspecmap/tracer_entry
       └─ Ruby: the tracer loads first, watches the run, writes trace-<pid>.json
  └─ specmap: merge the traces and hash the files  ──▶  .specmap/map/

specmap plan
  └─ specmap: hash the files, diff against the map  ──▶  list of specs (no spec runs)

specmap run
  └─ specmap: plan, then start RSpec on only those specs, traced as above
  └─ specmap: merge the new traces into the existing map
```

## Why it is split this way

- **Only code inside the Ruby process can see what Ruby executes.** A program outside could at best watch file opens. Ruby loads a file once and keeps it in memory, so the second spec to use a class would never open its file.
- **The selection logic needs no Ruby.** Hashing, diffing and looking up lists is plain data work. It lives in the CLI, and the selection itself is a pure function with unit tests (`specmap-core/src/selection.rs`).
- **The tracer has to be invisible to the app.** It loads before Bundler, so it uses no gems. Its hooks never raise, because a tracer failure must not fail a spec.
