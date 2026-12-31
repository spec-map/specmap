# Dependencies

`dependencies.json` lists, for each spec file, the project files that spec used when it ran. `plan` reads it backwards: given a changed file, which specs list it?

This page explains the shape of the file, what puts a file on a spec's list, how `plan` uses it, and what it leaves to the other map files. The file format is in [Architecture](architecture.md), and the files that never appear here are covered in [Boot files](boot_files.md).

## Shape

One JSON object. Each key is a spec file, and each value is the sorted list of files that spec depends on.

```json
{
  "spec/app/services/lending/results_csv_export_service_spec.rb": [
    "app/controllers/api/concerns/lending/measurable.rb",
    "app/models/lending.rb",
    "app/models/lending/exhibit.rb",
    "app/services/lending/results_csv_export_service.rb",
    "config/locales/en.yml",
    "spec/app/services/lending/results_csv_export_service_spec.rb",
    "spec/factories/lending/exhibits.rb",
    "spec/rails_helper.rb"
  ]
}
```

The keys are sorted too, so the first entry is only the lowest path. The order says nothing about which spec ran first or which has the most dependencies. Sorting keeps the file stable between recordings, which makes two maps easy to compare.

A spec's own file is always on its list.

## What puts a file on a spec's list

The tracer attributes a file to the spec that was running when the file was used:

| Kind of file | When it is recorded |
|---|---|
| Ruby code | A line of the file ran during the spec |
| A template | It was rendered |
| A locale file | A translation was looked up |
| A factory file | The factory was built, even when no line of the file ran |
| A data file (`.yml`, `.json`, `.csv`, `.sql`) | The spec opened it |
| A class or module | It was stubbed, or enqueued as a job |
| A constant's file | The spec file names the constant, or a class the spec used inherits from it or is nested in it |
| A path that is checked | Project code tested whether it exists, even when it does not |

Work done while a spec file loads counts for that spec. `RSpec.describe Foo` autoloads `Foo`, so the file that defines `Foo` is on the list even when no example calls it.

Not recorded:

- Files from gems and the Ruby standard library.
- Files that only ran while the app booted. Those are in `boot-files.json`.
- Files the run itself created, such as a generated export.

## A measured example

The map of a large production Rails app, recorded in December 2026 with 6,707 spec files:

| Measure | Value |
|---|---|
| Distinct files across all lists | 16,315 |
| Smallest list | 2 files |
| Median list | 72 files |
| Largest list | 705 files |

The lists are mostly Ruby (15,521 `.rb` files), followed by `.erb` (250), `.yml` (145) and `.json` (118).

One entry, the service spec shown above, has 94 files:

| Files | Folder | What they are |
|---|---|---|
| 63 | `app/` | The service, the models it touches and their concerns |
| 13 | `lib/` | Library code that ran |
| 13 | `spec/` | The spec itself, `rails_helper.rb`, `spec_helper.rb`, five factory files and five support files |
| 4 | `config/` | Three locale files and one initializer |
| 1 | project root | `.ruby-version` |

## How `plan` uses it

`plan` turns the file around. For each changed file it collects the specs whose list contains it, and reports them with the reason `dependency-changed`.

How many specs a change selects depends on how widely the file is used. In that map:

| Changed file | Specs that depend on it |
|---|---|
| `app/services/lending/results_csv_export_service.rb` | 9 |
| `spec/factories/outreach/replies.rb` | 34 |
| `app/models/lending/competitor.rb` | 321 |
| `app/models/user.rb` | 2,878 |
| `config/locales/en.yml` | 6,702 |

Most files are narrow. Of the 16,315 files, 8,235 are on the list of one spec only and 11,864 on at most five. At the other end, 94 files are on more than 1,000 lists.

A file can be on these lists and also be a boot file. That is the case for 2,149 of the 16,315 files, `app/models/user.rb` among them. The boot-file rule comes first in `plan`, so a change to such a file is a full run and its list of specs is not used, unless one of the settings in [Boot files](boot_files.md) takes it out of that rule.

## What `indirect-dependencies.json` adds

The list holds what the spec used directly. Some dependencies are one step removed:

- `lib/feature_flags.rb` reads `config/feature_flags.yml` once and keeps the result in a constant.
- The spec that triggered the read has both files on its list.
- A later spec only runs `lib/feature_flags.rb`. The YAML file is not opened again, so it is not on that spec's list.

`indirect-dependencies.json` records the link from `lib/feature_flags.rb` to `config/feature_flags.yml`. `plan` follows those links from every file on a list, so the later spec is selected when the YAML file changes.

The effect is large. In that map the median spec has 72 files on its list and about 318 once indirect dependencies are followed. `config/locales/en.yml` is on 4,743 lists directly and reaches 6,702 specs through indirect dependencies.

## How the lists change over time

- **A spec that ran keeps what it had and gains what it used this time.** Which files a spec runs can depend on its test data, such as a factory that picks an attribute at random. Replacing the list with the latest run's would drop a file seen earlier.
- **A list never shrinks.** A file a spec stopped using stays on its list until the map is deleted and recorded again. The cost is a spec selected more often than needed.
- **A spec that did not run keeps its list.** `specmap run` traces only the selected specs.
- **A spec file that no longer exists is dropped.**

## When the lists are not enough

A change the tracer could not attribute to any spec is not on any list. The map handles the common cases in other ways:

- A file that ran only at boot is a boot file, and a change to it runs everything.
- A new spec file, a changed spec file and a spec that failed last time are selected without looking at the lists.
- A file no spec ever used selects nothing.

The cases that still slip through, and the `specmap.yml` setting that covers each, are in [Known gaps](known_gaps.md).
