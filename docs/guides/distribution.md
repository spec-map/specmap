# Distributing and releasing specmap

> **Out of date.** specmap is now a Rust binary, and how to distribute it is not decided. Everything below describes the earlier TypeScript package, `@spec-map/specmap` on the GitHub Packages npm registry, and `bin/release`, which still publishes with npm. Neither fits the Rust workspace. Until a decision is recorded here, build from source with `cargo build --release`. Do not follow the npm install steps for a new setup.

`specmap` is published as a private package, `@spec-map/specmap`, on the GitHub Packages npm registry. Each project that uses it pins an exact version. This guide covers how a project installs it, how a maintainer releases it, and what each version number means.

The first release, `v0.1.0`, was published on 2026-12-05.

## Why this way

- The repository is private and has no licence, so the public npm registry is out for now. The name `specmap` is also taken there by an unrelated package.
- Only a registry gives `npm install`, an exact version and an integrity hash in the lockfile. Installing from git does not work because `dist/` is gitignored and nothing builds on install. A tarball on a release has no version tracking and no `npm update`.
- A Ruby gem would still need Node, because the CLI is TypeScript. Open an issue only if projects with no Node toolchain turn out to be a real audience.
- `engines.node` is `>= 24`. The code compiles for Node 24 and the CLI, the unit tests and the e2e suite all pass there. Node 26 is what contributors use (`.nvmrc`, `.tool-versions`, `bin/ci`). There is no upper bound, so a new Node does not bring back an `EBADENGINE` warning.
- The scope must be the account that owns the repository, which is `@spec-map` today.

## Installing it in a project

Locally, set `NODE_AUTH_TOKEN` to a token with `read:packages`. A developer who already uses `gh` can run `gh auth refresh -s read:packages` and use the output of `gh auth token`.

In the project, name the registry for the scope and read the token from the environment. Never commit the token.

```sh
echo '@spec-map:registry=https://npm.pkg.github.com' >> .npmrc
echo '//npm.pkg.github.com/:_authToken=${NODE_AUTH_TOKEN}' >> .npmrc
```

Then pick the way that fits the project:

| The project | Install | Where the version is pinned |
|---|---|---|
| Has a `package.json` | `npm install --save-dev --save-exact @spec-map/specmap@0.1.0`, then `npx specmap` | `package.json` and `package-lock.json`, which also holds the integrity hash |
| Has none | `npx @spec-map/specmap@0.1.0` written in one wrapper script, such as `bin/specmap`, that developers and CI both run | The wrapper |

Do not install it globally: a global install is per Node version under a version manager, and the version drifts.

In CI, give the job the same `NODE_AUTH_TOKEN` and run `npm ci`, or the wrapper. A consuming project in another repository must also be granted read access in the package settings.

An upgrade is a pull request in the project that changes the version. Read the release notes for a map or config format change first. A map format change makes the first run after the merge a full run, and that pull request is where someone chooses it.

## Version numbers

| Number | What it is | Where |
|---|---|---|
| Package version | Semver of the tool. The only one a project pins | `package.json`, shown by `specmap --version` |
| Map format (`MAP_VERSION`) | Shape of `.specmap/map/`. An unknown version behaves as no map, so the next run is a full run | `src/lib/map-version.ts`, shown as `mapVersion` by `specmap version --json` |
| Config format (`CONFIG_VERSION`) | Shape of `.specmap/specmap.yml`. A file older or newer than the tool reads is rejected | `src/lib/config.ts`, with the history in `FORMAT_CHANGES` |

A `MAP_VERSION` bump, or a `CONFIG_VERSION` bump that rejects an existing file, is a breaking change for projects. Before 1.0 it is a minor version bump (`0.1.x` to `0.2.0`), and the release notes say so in words: "map format 8 to 9: the first run after upgrading is a full run".

## Releasing

A release is a local step, because the project has no remote CI. Tagging, publishing and sign-off must all refer to the same code, and `bin/release` checks that.

You need two things once per machine. The first is a token with `write:packages` in `NODE_AUTH_TOKEN`, from the environment and never from a file in the repository. The `gh` token works: `gh auth refresh -h github.com -s write:packages`, then `NODE_AUTH_TOKEN=$(gh auth token) bin/release X.Y.Z`. The second is the line `//npm.pkg.github.com/:_authToken=${NODE_AUTH_TOKEN}` in your user `~/.npmrc`, which holds no secret. Without it npm has no way to use the token.

1. **Prepare the version.** Branch from `main`. Run `npm version <x.y.z> --no-git-tag-version` and commit it as `chore(release): vX.Y.Z`. If the release changes a map or config format, check that `FORMAT_CHANGES` and the pull request description say so.
2. **Check the lower Node bound.** `bin/ci` stops on any Node but 26, so select Node 24 (`ASDF_NODEJS_VERSION=24.14.0`) and run `npm test` and `npm run test:e2e` directly.
3. **Sign off and merge.** Run `bin/ci --signoff` on the branch, then squash-merge.
4. **Dry run from `main`.** `git switch main && git pull`, then `bin/release X.Y.Z --dry-run`. It runs the checks below, the build and `npm publish --dry-run`, and publishes nothing. The file list it prints must show `bin/run.js`, `dist/`, `ruby/` and `oclif.manifest.json`, and nothing else from `bin/`. `bin/release` refuses unless every check holds, so none of them rely on being remembered.
   - the working tree is clean, you are on `main`, and `HEAD` is `origin/main`
   - `package.json` has the version, and `vX.Y.Z` exists neither locally nor on `origin`
   - the code was signed off, by either of two rules: `HEAD` has a `signoff` status of `success`, or `HEAD` has exactly the same tree as the head of the pull request that produced it and that head has the status. A squash merge creates a new commit with no status of its own, so the second rule is the usual one. It fails when `main` moved after the last sign-off, and then you run `bin/ci --signoff` on `HEAD` first
   - `NODE_AUTH_TOKEN` is set, which a dry run does not need
5. **Release.** `bin/release X.Y.Z`. It runs the same checks and the build, then `npm publish`. `prepack` writes `oclif.manifest.json` and `postpack` removes it, and `publishConfig` points `npm publish` at GitHub Packages, so it cannot reach the public registry. Only after the publish succeeded does it run `git tag -a vX.Y.Z -m "vX.Y.Z"` and `git push origin vX.Y.Z`, so a failed publish never leaves a tag on code nobody can install.
6. **Write the release.** `bin/release X.Y.Z --notes > notes.md` drafts the notes from `git log`, from the previous tag to `vX.Y.Z`. It lists breaking changes, features, fixes and other changes from the squash-merged Conventional Commit titles, and puts a "Format changes" section first when `MAP_VERSION` or `CONFIG_VERSION` changed between the two tags. A map format change reads "the first run after upgrading is a full run". A config format change only says to check `FORMAT_CHANGES`, because the script cannot tell whether the old file is rejected: say so in words. Edit the draft, add install notes for a first release, then run `gh release create vX.Y.Z --notes-file notes.md`. Run it before the release too, with the same version, to read the draft: without the tag it reads up to `HEAD`.

There is no `CHANGELOG.md`. The Conventional Commit titles and the GitHub release are the changelog.

## Not done yet

- **A licence.** A private registry does not need one. A public package does, so someone has to choose it first. The public registry also needs a scope, because `specmap` is taken.
- **The Node 24 check in `bin/ci`.** Today it is step 2 of the release.
- **The config version in `specmap version --json`,** so a project can see what an upgrade changes.
- **Source maps** (`dist/**/*.map`, 33 files) stay in the tarball to help read a stack trace. Drop them with `!dist/**/*.map` in `files` if the package ever goes public.

## Not verified

`v0.1.0` was published and installed on Node 24.14.0 with the `gh` token that has `write:packages`, so that path works for both. These were not checked:

- Whether a token with only `read:packages` (for example from `gh auth refresh -s read:packages`) can install. The one that was tried also had `repo` and `write:packages`.
- Whether the built-in CI job token is enough for a project in another repository, or a stored secret is needed.
- Behaviour on Node 25. Only 24.14.0 and 26.13.1 were run.
