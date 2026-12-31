# Keeping the map up to date in CI

How a CI setup keeps the map current and uses it on pull requests. For what the map holds, see [Architecture](../references/architecture.md).

## How changes are detected

Selection compares the sha256 of every file in the working tree with the hashes stored in the map (`.specmap/map/fingerprints.json`). It does not diff by git commit: the `commit` in `meta.json` is only metadata.

The file list comes from `git ls-files -co --exclude-standard`, plus gitignored files the traces mention, so files generated before the specs run are hashed too.

This assumes the specs read no build output, generated files or environment inputs that git does not see. If that stops being true, check that those files are traced and hashed.

## Map lag

A PR is diffed against whatever map the job has. When the map is older than the PR's base, the diff includes everything merged since, so the selection grows and never shrinks. That is safe, but it gets slower the longer the map goes without an update.

Set `max_map_age_hours` in `.specmap/specmap.yml` to make a stale map repair itself: past the limit, the next `specmap run` runs every spec traced and records a fresh map, and says why. Nothing stops two jobs on one machine from recording at once, so run the recording job on one runner. Choosing a map by ref or merge-base is planned (FR2) and not built. See [Features](../references/features.md).

## Who writes the map

Only the main branch updates the map. A PR's tree is not main's, so a map saved from a PR would describe code that may never merge. Concurrent writers are not supported.

**Main job, after each merge (the backstop):**

1. Restore the cached `.specmap/map/`.
2. Run `specmap map`. It runs every spec traced and saves a fresh map.
3. Store `.specmap/map/` back in the cache.

Serialize these jobs, so two merges never write the map at once.

This is the backstop. A PR passed on the specs selection picked, so the full run on main is what catches a spec selection missed: it shows up as a red main run, and a missed spec goes into the golden or mutation-recall tests (see [Verification](../references/verification.md)).

**Selecting on main instead (opt-in).** Run `specmap run` in the main job. It hashes the whole tree, runs only the affected specs traced, and adds what they used to the map. It is cheaper, but a spec that selection missed on the PR is missed here too, because both use the same map and rules. Only a periodic full `specmap map` (for example nightly) would catch it, and it also resets any drift, since a spec's dependencies only grow between full maps. A main job that runs `map` after each merge needs no periodic job.

specmap does not detect the default branch. The caller picks the command: `map` where the backstop should run, `plan` or `run` elsewhere. A CI checkout is often detached (a pull request merge ref), so detecting the branch would be guesswork, and a wrong guess would either drop the backstop or turn every PR into a full run.

A missing or corrupt cache is "no map", which forces a full run. That is the safe default.

## Pull request jobs

PR selection only reads the map, so a PR job needs neither the trace nor a save:

1. Restore the cached map.
2. Run `specmap plan`. It prints the selected specs, one per line, and runs nothing.
3. Pass that list to plain `bundle exec rspec`.

When there is no map, or a boot file or `full_run_globs` file changed, `plan` lists every spec, so the PR job runs the whole suite. An empty list means nothing was affected, so skip RSpec: it would run the whole suite when given no paths.

`run` traces and saves, so use it on main only. `run --untraced` runs just the affected specs with the plain test command and leaves the map alone, so a developer, an agent or a pre-push hook can use it on a branch: `specmap run --untraced`. It exits with RSpec's exit code and runs nothing when no spec is affected. `--dry-run` runs nothing.

`plan` must see the same Ruby the specs run on, because a different Ruby than the map's is a full run.

The project's Gemfile must list the `specmap` gem, and `bundle install` compiles its C extension, so the job that installs gems needs a C compiler and the Ruby headers. GitHub's Ubuntu runners and the official Ruby images have them. A slim image does not: add `build-essential`. If the extension did not build, `map` fails with the reason and `run` runs every spec untraced and says why. Each `map` or `run` first asks the gem for a probe through `bundle exec`, which adds a Ruby boot to the job.
