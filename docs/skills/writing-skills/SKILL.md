---
name: writing-skills
description: Write or revise an agent skill for this repository under docs/skills. Use when asked to add a skill, turn a repeated workflow into a skill, or fix a skill that agents skip, misapply or only half follow.
---

# Writing skills

A skill is a set of instructions an agent loads when a task matches its description. Write one for a workflow that has been done more than once, takes several steps, and goes wrong when the agent guesses. A fact, a rule or a one-command lookup belongs in `AGENTS.md` or the developer docs instead.

## Where a skill lives

- One folder per skill: `docs/skills/<name>/SKILL.md`. The folder name is the skill name, in lowercase kebab-case.
- `.claude/skills`, `.agents/skills` and `.cursor/skills` are symlinks to `docs/skills`. Edit only `docs/skills`.
- Long reference that only some runs need goes in a sibling file in the same folder, linked from `SKILL.md` with the condition for reading it.
- Add the name to the "Available" list in `AGENTS.md`. That list is how an agent without skill support finds it.

## Steps

### 1. Confirm it should be a skill

Name the task in one sentence and list the steps a person took the last time it was done. Stop and propose a line in `AGENTS.md` or a docs page when any of these holds:

- The steps fit in one command or one short paragraph.
- The content is a rule that applies to all work, not a workflow someone asks for.
- An existing skill covers it. Extend that skill.

Done when you can state the trigger ("someone asks for X") and the deliverable ("the result is Y").

### 2. Write the description first

The description is the only part an agent sees before it decides to load the skill, and it is in context on every turn. Give it two parts, in this order:

1. What the skill does, starting with the verb.
2. "Use when" followed by the distinct situations that should load it. One phrase per situation. Synonyms for the same situation count once.

Use the words a person would type when asking. Leave out anything the body already says.

Done when a reader who sees only the description can tell whether a given request matches.

### 3. Write the body

Use this order, and drop a section that has nothing to say:

1. **Opening paragraph.** What the skill produces and the unit of work.
2. **Ground rules.** The constraints that hold for every step. Each one states what to do and, in a clause, why.
3. **Steps.** Numbered, in the order they are done. Each step ends with a "Done when" line that an agent can check.
4. **Reference.** Formats, templates and tables the steps point to.

Writing rules:

- **State the target behaviour.** "Create projects under `tmp/videos/<name>`" works better than a list of places to avoid. Keep a prohibition only for a hard limit, and pair it with what to do.
- **Make "Done when" checkable and complete.** "Every changed file is listed in the log" forces the work. "The log is updated" does not.
- **Write what the agent cannot find by looking.** The convention nobody wrote down, the reason behind a choice, the step that fails silently. Point to `Cargo.toml`, `--help` output and the docs for the rest, so the skill does not go stale.
- **Say each thing once.** A rule repeated in two sections has to be changed in two places.
- **Cut sentences that change nothing.** If an agent would do it anyway, the sentence only costs attention.
- **Use one term per concept**, the same one the code and the docs use.
- **Use real values.** Real paths, commands and flag names from this repository, checked against the code.

`AGENTS.md` applies to a skill like any other file here. Code blocks in a skill contain no comments, and a claim about the tool matches what the code does.

Done when every step has a "Done when" line and every command in the skill has been run or checked against the code.

### 4. Keep it short

Read the finished file from top to bottom as the agent would. For each paragraph, ask whether every run needs it:

- Every run needs it: keep it in `SKILL.md`.
- Only some runs need it: move it to a sibling file and leave one line that says when to read it.
- No run needs it: delete it.

The two existing skills are about 100 lines each. Treat a skill that is much longer as a sign that reference material is sitting among the steps.

Done when no paragraph could be removed or moved without an agent missing it.

### 5. Try it

Start a fresh agent session, give it a request worded the way a person would word it, and watch:

- Did the skill load? If not, the description lacks the words of the request.
- Did the agent follow the steps in order and stop at each "Done when"? A skipped step usually has a vague one.
- Did it ask for something the skill should have said? Add it.

Fix the wording and try again. Change the text of the weak spot before adding new text elsewhere.

Done when one fresh session completes the task from the skill alone.

### 6. Ship it

- Add the skill name to the "Available" list in `AGENTS.md`.
- Run `bin/ci`. A branch that only changes docs skips the end-to-end tests by itself.
- Open a pull request with the skill and the `AGENTS.md` line. One skill per pull request.

## Template

```markdown
---
name: <folder-name>
description: <Verb phrase saying what it does>. Use when <situation one>, <situation two> or <situation three>.
---

# <Title>

<What this produces and the unit of work, in two or three sentences.>

## Ground rules

- **<Rule>.** <What to do, and why in one clause.>

## Steps

### 1. <First action>

<Instructions.>

Done when <a condition the agent can check>.
```
