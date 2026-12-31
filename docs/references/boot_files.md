# Boot files

`boot-files.json` is the list of project files that ran while the app started, before any spec file loaded. A change to any file on the list runs every spec.

This page explains why the list exists, what ends up on it, and where the rule is broader than it needs to be. The file format is in [Architecture](architecture.md), and the short entry is in [Known gaps](known_gaps.md). The per-spec lists are explained in [Dependencies](dependencies.md).

## Two questions, two files

| File | Question it answers |
|---|---|
| `dependencies.json` | Which specs does this file affect? |
| `boot-files.json` | For which files can we not tell, so we assume all of them? |

**The normal case.** While the suite runs, the tracer watches each spec and records the files that executed during it. `spec/models/user_spec.rb` ran `app/models/user.rb`, so a change to `user.rb` selects `user_spec.rb`. Most changes are handled this way.

**The case it cannot handle.** Some files do all their work before any spec starts. Take an initializer, `config/initializers/money.rb`, that sets the default currency:

- It runs once during startup and never again.
- No spec executes it while the tracer is attributing files to specs.
- So it appears in no spec's dependencies.

Now the default currency changes. Per-spec tracking says no spec depends on the file, so nothing would run. But any spec that formats a price may now fail. That is a missed spec, which is the worst outcome for this tool.

**What the list does about it.** Every file that ran during startup goes on the list. If a changed file is on it, `plan` does not trust the per-spec tracking and reports a full run. It is the safety net for changes whose reach cannot be measured.

## What goes on the list

The test is simple: did the file run before the first spec file loaded?

Files where a full run is the right answer:

- `Gemfile` and `Gemfile.lock`: a gem upgrade can affect anything.
- `config/application.rb`, `config/environments/test.rb` and the initializers: global settings.
- `db/schema.rb`: every model reads it.
- `spec/rails_helper.rb`: it configures every spec.

Files that land on the list because of how they are loaded:

- **Factories.** FactoryBot loads every file in `spec/factories` when `rails_helper` loads.
- **Spec support files.** `rails_helper` usually requires the whole `spec/support` folder.
- **Route files.** Rails 8 draws routes lazily, and the tracer draws them before the first example.
- **Anything a suite hook loads.** `config.before(:suite) { Rails.application.load_tasks }` loads every rake file.
- **Classes loaded by a registry.** An initializer or a base class that walks every subclass loads all of them at boot.
- **Everything under `app/`**, when `config.eager_load` is true. See [Known gaps](known_gaps.md).

A file that a spec loads itself stays off the list, even when a suite hook loads it in another parallel worker (#174).

## A measured example

The map of a large production Rails app, recorded in December 2026 with 6,689 spec files, has 2,531 boot files. Six groups make up about two thirds of them:

| Boot files | Folder | Why it runs at boot |
|---|---|---|
| 555 | `spec/factories` | FactoryBot loads every factory file |
| 454 | `lib/step_runner` | Step classes are all loaded at startup (431 under `steps/`); the loader was not traced |
| 264 | `app/models` | Models referenced during boot |
| 239 | `lib/tasks` | A suite hook calls `Rails.application.load_tasks` |
| 121 | `spec/support` | `rails_helper` requires the folder |
| 107 | `config/initializers` | Rails runs every initializer |

The rest is a long tail of smaller folders, such as ActiveAdmin pages (64 under `app/admin`) and API clients under `lib/`.

The size of the list matters. The more files are on it, the more commits touch one of them and become a full run.

## Where the rule is too broad

"Ran before the first spec" also catches files whose effect could be measured. The clearest case is factories.

A factory file runs twice:

1. At boot, to register its definitions. Nobody knows yet which specs will call `create(:user)`.
2. Inside each spec that uses the factory, when its attribute blocks execute. The tracer sees this part and records the factory file as a dependency of that spec.

In that map, 5,302 of 6,689 spec files have at least one factory file in their own dependencies, and the median spec depends on 4 of the 555 factory files. So the map already knows which specs use which factory. Without an opt-in the full-run rule ignores that, because the file is also a boot file and the boot-file rule comes first in `plan`.

Three settings in `specmap.yml` take a boot file out of the full-run rule. All are described in [Architecture](architecture.md):

- `dependents_only_globs`: a change selects only the specs that depend on the file. This is the setting for factories.
- `route_files`: a route change selects the specs that use routes.
- `constant_registries`: a file that only lists constants is compared constant by constant.

### `dependents_only_globs`

```yaml
dependents_only_globs: ["spec/factories/**"]
```

A changed boot file that matches is handled like this:

| Situation | Result |
|---|---|
| At least one spec depends on it, directly or through indirect dependencies | Those specs are selected |
| No spec depends on it | Full run |
| The file is new | Full run |
| The file was deleted | The specs that depended on it are selected |
| It also matches `full_run_globs` | Full run |

The second row is what keeps the setting safe: a file whose reach the map cannot see keeps the old behaviour.

How each kind of factory change comes out:

| Change | What happens |
|---|---|
| Edit an attribute, a callback or a trait | The specs that build the factory are selected |
| Rename the factory or change its `class:` | The same specs are selected, and the ones that break fail |
| Edit a parent factory in another file | Specs that build a child are selected too |
| Add a trait | No spec uses it yet; the spec that starts using it is a changed file itself |
| A syntax error | FactoryBot loads the file at boot, so every selected spec fails at once |

Building a factory credits its file even when no line of the file runs, which is the case for a factory made only of associations. The tracer section of [Architecture](architecture.md) explains the hook.

What listing a folder vouches for: its files only define things that a spec has to use for them to matter. Do not list a file that also changes shared state while it loads.

Still not covered:

- **`FactoryBot.modify`.** A file that changes a factory defined elsewhere is not credited to the specs that build that factory.
- **A global `trait` or `sequence` without a block.** Nothing runs in its file when it is used.
- **Code outside `factory` blocks.** A helper method or constant at the top of a factory file is credited only to the specs that run it.
- **Lists read as a whole.** A spec that only counts the registered factories uses none of them.

## Reducing full runs today

- Keep `config.eager_load` off while recording the map.
- Name factory folders in `dependents_only_globs`, route files in `route_files` and constant lists in `constant_registries`.
- Give a rake task its own spec that loads the task file, so the file is that spec's dependency.
- Look at the largest groups on the list. A folder that is loaded whole at boot by a registry turns every edit in it into a full run.
