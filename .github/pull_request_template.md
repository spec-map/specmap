<!-- This repo has no remote CI (docs/guides/ci.md) and squash-merges PRs (CONTRIBUTING.md).
     The PR title becomes the commit message: use Conventional Commits, e.g. `fix(selection): ...` -->

## What and why

## Golden and mutation-recall output

Only for changes to the tracer or selection logic. Paste the output of the golden and mutation-recall tests here.

## Checklist

- [ ] PR title follows Conventional Commits (`type(scope): description`)
- [ ] `bin/ci` passed on the final commit (full run, not `--fast`)
- [ ] Pushed, then `bin/ci --signoff` (or `gh signoff`) on the PR head
- [ ] Anything that touches the tracer or selection logic includes the golden and mutation-recall output above
