# Contributing

## Merging: squash only

PRs are merged into `main` with **squash and merge**. Each PR becomes exactly one commit on `main`, so `main` reads as one line per change and the history stays linear.

What this means for you:

- **The PR title becomes the commit subject**, so it must follow [Conventional Commits](#conventional-commits).
- **The PR description becomes the commit body.** Write it for someone reading `git log` in a year.
- **Commits inside the PR branch are thrown away at merge time.** Don't spend effort polishing them.
- **Keep PRs to one logical change.** A squashed PR can't be partly reverted.
- **Bring your branch up to date with `main` before merging,** by rebasing or merging, then re-run `bin/ci --signoff` (see [the CI guide](docs/guides/ci.md)). The sign-off covers only the commit it was posted on, and a squash of a branch that is behind `main` lands code that was never signed off. `bin/release` refuses a release commit in that case.

## Conventional Commits

PR titles (and therefore commits on `main`) follow [Conventional Commits](https://www.conventionalcommits.org):

```
<type>(<optional scope>): <description>
```

| Type       | Use it for                                                     |
| ---------- | -------------------------------------------------------------- |
| `feat`     | A new feature or capability                                    |
| `fix`      | A bug fix, including a spec the tool wrongly skipped           |
| `docs`     | Documentation only                                             |
| `test`     | Adding or fixing tests, with no product code change            |
| `refactor` | A code change that neither fixes a bug nor adds a feature      |
| `perf`     | A performance improvement                                      |
| `build`    | Build system or dependency changes (`Cargo.toml`, toolchain)   |
| `ci`       | `bin/ci`, sign-off tooling, PR template                        |
| `chore`    | Anything else that isn't product code. A release is `chore(release): vX.Y.Z`. |

Rules:

- Lowercase type, imperative description, no trailing period: `fix(selection): include specs that load a YAML file`.
- Scopes are optional and free-form. Prefer the area of the code: `tracer`, `selection`, `map`, `cli`, `config`, `e2e`, `release`.
- Mark a breaking change with `!` after the type or scope (`feat(cli)!: rename --root to --project`) and explain it in the PR description under a `BREAKING CHANGE:` footer. The `!` is what puts it under "Breaking changes" in the release notes (`bin/release <version> --notes`).
- Under-selection is the worst bug this tool can have. A change that fixes one should use `fix`, and its description should say which spec was skipped.

Branch names are not enforced. `<type>/<short-name>` (for example `docs/conventional-commits`) is the habit.

## Before you open a PR

Run `bin/ci --signoff` on the final commit. This project has no remote CI, so the sign-off is the check. Setup and rules are in [Running CI locally](docs/guides/ci.md).

## Maintainer settings

Repository admins should keep the repo consistent with the above:

- Under **Settings → General → Pull Requests**, allow **squash merging** only, set the squash commit message default to **Pull request title and description**, and enable **Automatically delete head branches**. The `gh api` command below does the same.
- Require the `signoff` status on `main` with `gh signoff install main`. It needs a plan that supports rulesets. See [Running CI locally](docs/guides/ci.md).

The merge settings from the CLI:

```sh
gh api -X PATCH repos/{owner}/{repo} \
  -F allow_squash_merge=true -F allow_merge_commit=false -F allow_rebase_merge=false \
  -f squash_merge_commit_title=PR_TITLE -f squash_merge_commit_message=PR_BODY \
  -F delete_branch_on_merge=true
```
