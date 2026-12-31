# Documentation

The documentation is divided into goal-oriented how-to guides and information-oriented reference materials. Requirements are in [`REQUIREMENTS.md`](../REQUIREMENTS.md) at the repository root, and the rules for AI coding agents are in [`AGENTS.md`](../AGENTS.md).

## References

- [How the CLI traces Ruby from Rust](references/how_it_works.md): the hand-off between the Rust CLI and the Ruby tracer, for a first read
- [Ruby's trace events](references/tracepoint.md): the VM events the tracer's native extension is built on, the technique it uses, what it cannot see, and scripts to experiment with
- [Architecture](references/architecture.md): how `map`, `plan` and the Ruby tracer work, and the design choices behind them
- [Features](references/features.md): everything `specmap` supports today and what is only planned
- [Dependencies](references/dependencies.md): what `dependencies.json` holds, what puts a file on a spec's list, and how `plan` reads it
- [Boot files](references/boot_files.md): why `boot-files.json` exists, what ends up on it, and where the full-run rule is broader than it needs to be
- [Known gaps](references/known_gaps.md): what specmap can't see, and how to cover each gap in `specmap.yml`
- [Verification](references/verification.md): the layers that check the tool, and how requirement IDs are traced to tests
- [Ideas from Shopify](references/shopify.md): notes on Shopify's approach and what is worth taking from it

## Guides

- [Keeping the map up to date in CI](guides/map_in_ci.md): which job writes the map, what pull request jobs do, and how map lag behaves
- [Using a specmap server](guides/server.md): recording to and planning with a server, its settings, and what happens when it cannot answer
- [Running CI locally](guides/ci.md): contributor setup, `bin/ci`, signing off a commit and troubleshooting
- [Distributing and releasing specmap](guides/distribution.md): the earlier private npm package (out of date: distribution of the Rust binary is undecided)

## Skills

Agent skills live in `docs/skills/<name>/SKILL.md`. `.claude/skills`, `.agents/skills` and `.cursor/skills` are symlinks to that folder, so edit only `docs/skills/`.
