---
name: triaging-issues
description: Label GitHub issues in this repository from a fixed set of labels - one type, at least one area, and for bugs one impact. Use when asked to triage issues, label or tag issues, or sort out the issue backlog.
---

# Triaging issues

Read each issue and add the labels that describe it, chosen only from the set below. The unit of work is one issue. The deliverable is every issue in scope carrying a complete set of labels, plus a short report of what was labelled and what could not be.

## Ground rules

- **Use only the labels in the set.** A label outside it makes the backlog harder to filter, which is what triage is meant to fix. When no label fits, say so in the report.
- **Triage adds labels and does nothing else.** Leave the title, the body, the assignee, the milestone and the open or closed state as they are, and post no comment. Those are decisions for a person.
- **Keep the labels a person added.** Add what is missing. When an existing label looks wrong, name it in the report.
- **Decide from the issue's text.** Read the title, the body and the comments. Open a file in the repository when the text names one and the area is unclear.
- **When unsure between two labels in a group, take the one that fails toward more attention.** For impact that is `impact: missed-spec`, because a skipped spec is the tool's worst failure.

## The label set

**Type: exactly one per issue.**

| Label | Use it when the issue |
|---|---|
| `bug` | reports behaviour that differs from the docs, the requirements or a reasonable expectation |
| `enhancement` | asks for new behaviour, a new option, a rename or a refactor |
| `documentation` | is only about the docs: something missing, wrong or unclear in a Markdown file |
| `question` | asks how something works and requests no change |

A wrong statement in the docs is `documentation`. Behaviour the docs describe correctly and the code gets wrong is `bug`.

**Area: one or more per issue.** These match the commit scopes in `CONTRIBUTING.md`.

| Label | Covers |
|---|---|
| `area: tracer` | what the Ruby tracer records: the `specmap` gem, hooks, boot files, attribution to specs |
| `area: selection` | which specs `plan` and `run` choose and why: `specmap-core/src/selection.rs`, registries, route files |
| `area: map` | the files under `.specmap/map/` and `traces/`: format, version, merging, saving |
| `area: cli` | commands, flags, output formats, exit codes, logs |
| `area: config` | `.specmap/specmap.yml`: keys, defaults, validation |
| `area: example-app` | `examples/rails_app` and the golden or mutation cases built on it |
| `area: tooling` | `bin/ci`, sign-off, the test setup, skills, repository settings |

**Impact: exactly one per `bug`, none on other types.**

| Label | The bug |
|---|---|
| `impact: missed-spec` | can leave out a spec that should run |
| `impact: over-selection` | selects specs a change cannot affect, up to a full run |
| `impact: failure` | makes a command crash, stop with a wrong error, or print wrong output, without changing the selection |

**State: add only when it applies.**

| Label | Use it when |
|---|---|
| `needs info` | the issue cannot be given a type or an area from what it says |
| `duplicate` | another issue reports the same thing; name that issue in the report |

## Steps

### 1. Make sure the labels exist

Run `gh label list --limit 100 --json name -q '.[].name'`. For each label in the set that is missing, create it:

```sh
gh label create "area: tracer" --color 1d76db --description "What the Ruby tracer records"
```

Use `1d76db` for area labels, `d93f0b` for impact labels and `fbca04` for `needs info`. Leave existing labels as they are.

Done when every label in the set is in the output of `gh label list`.

### 2. List the issues in scope

The default scope is every open issue. A request can narrow it to given numbers or widen it to closed issues.

```sh
gh issue list --state open --limit 200 --json number,title,labels,body
```

Done when you have the number, title, body and current labels of every issue in scope.

### 3. Label each issue

For each issue, in number order:

1. Read the title and body. Read the comments with `gh issue view <number> --comments` when the body alone does not settle the type or the area.
2. Choose the type, the areas and, for a bug, the impact.
3. Add only the labels the issue does not have yet:

   ```sh
   gh issue edit <number> --add-label "bug,area: tracer,impact: missed-spec"
   ```

An issue that cannot be classified gets `needs info` and nothing else.

Done when every issue in scope has exactly one type, at least one area and, for each bug, exactly one impact, or has `needs info`.

### 4. Check and report

Run the listing from step 2 again and confirm the result against the rule in step 3. Then report:

- The count of issues labelled, by type.
- One line per issue: number, title and the labels added.
- Issues marked `needs info`, each with what is missing.
- Issues marked `duplicate`, each with the issue it repeats.
- Existing labels that look wrong, and issues no label in the set fits.

Done when the second listing shows no issue in scope without a complete set, and the report covers every issue.
