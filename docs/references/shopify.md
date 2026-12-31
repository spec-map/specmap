# Ideas from Shopify

Notes on [Spark Joy by Running Fewer Tests](https://shopify.engineering/spark-joy-by-running-fewer-tests) (Shopify, 2020) and what is worth taking from it. Shopify traces every method call per test (with Rotoscope or TracePoint), keeps the set of files in each test's call graph, and selects the tests mapped to a changed file. That is the same record, select and run loop as `ARCHITECTURE.md`. Only two of their practices are not fully covered here yet.

## 1. Map on main, and handle map lag

Shopify builds the map asynchronously on every deployed main commit, because tracing is too slow per PR. The map therefore lags HEAD. A PR also runs:

- tests added or modified on the branch,
- tests changed since the commit the map was built from,
- tests mapped to the files the branch changed.

### Does the map already cover this?

Yes, by construction, with one gap.

| Shopify rule | Here |
|---|---|
| Tests added or modified on the branch | ✅ `new-spec` and `spec-changed`. Spec files are in the inventory like any other file. |
| Files changed on main since the map | ✅ `plan` diffs the working tree's content hashes against the map's `fingerprints.json`, the hashes taken when the map was recorded. Everything that differs from the mapped commit is a changed file, whether it came from the branch or from main. No merge-base arithmetic is needed. |
| Tests mapped to changed files | ✅ `dependency-changed`, including indirect dependencies. |
| Tests that failed in the mapped build | ✅ `previously-failed`. |
| Map is very old | ⬜ No age limit. A stale map over-selects, which is safe, but nothing tells you the map is stale and nothing forces a full run past a threshold (FR2). |
| Selection vs a git ref | ⬜ Not needed for correctness, but needed to report "changed since map" in terms of commits (FR2, FR8). |

Things to check before relying on it in CI:

1. The map must come from main and be read-only on PRs. `run` rewrites the map, which is right on main and wrong for a PR job.
2. The map's recorded inventory must match the commit it was traced on. Recording from a dirty tree records the dirty hashes. That is accurate, but the map no longer corresponds to any commit.
3. A file in `ignore_globs` can never trigger a selection, on a branch or on main.
4. Files renamed on main since the map show as a delete plus an add. The delete selects the dependents of the old path, which is the safe direction.

### Proposed work

- Record the commit the map was built from and the map age in the map (a version bump, rule 6), and print both in `plan --json`.
- Add a stale-map threshold in config. Past it, `plan` returns `full-run` with a reason. This is the "fail toward running more" rule applied to age.
- Add a golden case where a file changes after the map is recorded and the selection still includes its dependents. Today this is implied by the hash diff but not asserted.

## 2. Full suite on deploy as a safety net, and recall as a metric

Shopify still runs the full suite on every deploy and auto-disables tests that fail so they don't block others. Over 8,360 commits, selection missed 5 consistently failing tests (99.94% recall). About 60% of tests are selected overall, about 25% of compute is saved net of the tracing cost, and under 2% of PRs ask for the full suite.

### What exists here

- Mutation-recall e2e (`specmap-cli/tests/mutation.rs`): mutate each file in the example app, and every spec that then fails must be selected. This is a recall measurement, but only on the example app.
- Escapes become test cases (rule 7).

### What is missing

- A production recall number. `verify` (FR6) is planned: on main, compare what selection would have chosen with the specs that actually failed.
- A recorded outcome per main run, so recall is a trend and not a one-off.
- A documented rollout: shadow mode first, then enforce (FR7).

### Proposed work

1. `verify`, on a main commit that ran the full suite: run `plan` against the previous map, compare with the failing specs, and emit `{selected, total, failed, missed}`.
2. Recall is `1 - missed / failed` over a window of commits. A miss is a failing spec that selection skipped. Each miss becomes a golden or mutation case, then a fix.
3. The full suite keeps running on main or deploy. Selection only gates PRs.
4. Quarantine of consistently failing specs is out of scope here (see `docs/references/features.md` §10).
5. A PR label that forces the full suite (FR7), and a count of how often it is used. Shopify's under 2% is the benchmark for whether people trust the selection.

### Metrics to track

| Metric | Source | Target |
|---|---|---|
| Recall | `verify` on main | at least 99.9% (Shopify: 99.94%) |
| Selection rate | `plan --json` per PR | trend only |
| Full-suite label use | PR labels | under 2% |
| Map age at selection | map `createdAt` | under a configured limit |

## Not taken

- **Rotoscope instead of the TracePoint tracer.** It records method calls, not constant resolution, file opens or boot attribution, and it adds a native dependency.
- **Granularity below the file.** Shopify also selects per file.
- **Static analysis or ML for selection.** They rejected both.
