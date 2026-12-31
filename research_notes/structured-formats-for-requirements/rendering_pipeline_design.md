# Structured requirements pipeline: one source of truth, JSON Schema validation, Markdown-first rendering

Scope note: about 17 tool calls. Sources are mixed. Official docs were fetched for MADR, Backstage, Ajv, yaml (eemeli), Pandoc, Nunjucks, CycloneDX, EARS, JSON Schema and Doorstop. Blog and vendor posts back the failure-mode and format-comparison material and are flagged where weak. Items without a source link are in Inferences and are my own judgement. Several design-analogy facts (OpenAPI, SPDX, Handlebars/Mustache internals, Doorstop UIDs and suspect links, Vitest tagging) could not be verified and are in Gaps.

## What is a minimal, widely recommended field set for a requirement record?

### Takeaway
No single standard exists for the fields, but the tools that do this (StrictDoc, Doorstop, Backstage, MADR) converge on a small core: stable unique ID, title, statement, status, plus typed links. Everything else (rationale, owner, priority, verification) is optional or schema-extensible.

### Cited Findings
- StrictDoc's default grammar has a UID field listed first, alongside status, links, title, statement and rationale. — [StrictDoc search result summary](https://strictdoc.readthedocs.io/en/latest/strictdoc_20_L1_Open_Requirements_Tool.html)
- StrictDoc supports two link directions: markers in source code pointing to requirements, and relations declared on the requirements side that leave source files untouched. The source-traceability feature is labelled experimental in its user guide. — [StrictDoc user guide](https://strictdoc.readthedocs.io/en/latest/strictdoc_01_user_guide.html)
- Doorstop stores each linkable item (requirement, test case) as one YAML file in a directory. Items in a directory form a document, and documents form a tree. Cross-document links use `doorstop link HLTC001 SRD002`. Running `doorstop` checks traceability integrity. Example IDs are a prefix plus number (SRD002, HLTC001). — [Doorstop docs](https://doorstop.readthedocs.io/en/latest/)
- Backstage uses an envelope of `apiVersion`, `kind`, `metadata` (required `metadata.name`) and a kind-specific `spec`. Names are 1-63 characters of letters and digits with `-`, `_`, `.`, and are unique per kind within a namespace, case-insensitively. References use `kind:namespace/name` with defaults. Relations are generated, not hand-written, and descriptors should not include them. — [Backstage descriptor format](https://backstage.io/docs/features/software-catalog/descriptor-format)
- MADR front matter is optional `status` (proposed, accepted, deprecated, superseded), `date`, `decision-makers`, `consulted` and `informed`. Required sections are Context and Problem Statement, Considered Options and Decision Outcome. Version 4.0.0 (2024-09-17) added "bare" and "minimal" templates. — [MADR](https://adr.github.io/madr/)
- EARS gives six sentence templates for the statement: ubiquitous, state-driven ("While..."), event-driven ("When..."), optional feature ("Where..."), unwanted behaviour ("If..., then..."), complex (combinations in fixed order). The pattern is "the [system] must [response]". — [Alistair Mavin, EARS](https://alistairmavin.com/ears/)
- Sphinx-Needs exports all needs as one JSON file, can import another project's needs.json as external needs, and has schema validation on that file. — [Sphinx-Needs search summary](https://sphinx-needs.readthedocs.io/)

### Inferences
- Suggested minimum record: `id` (immutable), `title`, `statement` (EARS-style sentence), `status` (draft, accepted, implemented, deprecated, superseded), `links` (typed: `verifiedBy`, `refines`, `supersedes`). Suggested optional fields: `rationale`, `owner`, `priority`, `since` (version), `tags`.
- Backstage's rule that relations are derived and not authored suggests the same for requirements. Store only one direction (test or code points to the requirement ID, or requirement lists tests) and compute the reverse in the renderer.
- Backstage's `apiVersion` is a model for the repo's own "version the map" rule: put a `schemaVersion` on the file and treat unknown versions as invalid.
- For this repo, the FR numbering already in docs (FR10, FR11, FR13) suggests IDs of the form `FR13`. Numbers must never be reused, even after deletion.

### Gaps
- No authoritative cross-tool "standard field set" was found. ISO/IEC/IEEE 29148 attributes (priority, verification method, etc.) were not fetched.

## Which rendering approaches are lightest for a Node/TypeScript CLI repo?

### Takeaway
A custom TypeScript renderer (template literals or small pure functions that return a string) is lightest. It adds no dependency and is unit-testable, which matches this repo's "do not add dependencies" and "logic in src/lib" rules. Pandoc is the right tool only when converting that Markdown to docx/PDF/HTML, and it stays an external binary.

### Cited Findings
- Pandoc reads YAML or JSON metadata via `--metadata-file`. Its templates support variables, conditionals, `for` loops, partials and pipes. It converts between many formats, supports Lua and JSON-AST filters, and outputs docx, HTML and PDF (PDF by default through LaTeX). — [Pandoc manual](https://pandoc.org/MANUAL.html)
- Nunjucks is Jinja2-inspired with block inheritance, autoescaping, macros and filters. It runs in Node, with a small runtime for precompiled templates. Its docs page gave no maintenance status, release dates or changelog. — [Nunjucks](https://mozilla.github.io/nunjucks/)
- Ajv compiles JSON Schema into optimized JavaScript. It supports drafts 04, 06, 07, 2019-09 and 2020-12, and JSON Type Definition. — [Ajv](https://ajv.js.org/)
- The `yaml` library (eemeli) defaults to YAML 1.2 core schema. Its Document API round-trips comments and blank lines (trailing comments can occasionally move). Errors carry line, column and a source excerpt. It ships TypeScript typings. — [yaml docs](https://eemeli.org/yaml/)
- CycloneDX publishes one specification in JSON, XML and Protobuf, each with its own media type, and is also standardised as ECMA-424. Version 1.7 was released 2025-10-21. — [CycloneDX overview](https://cyclonedx.org/specification/overview/)

### Inferences
- Comparison for a Markdown-first TS CLI:
  - Custom TS: zero deps, typed, golden-testable, full control of anchors, tables and the traceability matrix. Cost: you own the code (it is about 100-200 lines).
  - Handlebars or Mustache: logic-less, so tables and grouping need helpers or pre-shaped data. A small dependency, but it adds little over template literals.
  - Nunjucks: most expressive, but a heavier dependency, and I could not confirm maintenance health.
  - Pandoc templates: not a Node dependency but requires a binary in CI. Best used downstream (Markdown to PDF/docx), not as the primary renderer.
- Rendering rules that avoid trouble: sort deterministically (by ID), use a stable newline and no timestamps in output, add a "generated, do not edit" banner (a banner in the output, not a code comment), and run output through Prettier so formatting never fights the repo's format check.
- Validation: Ajv with 2020-12 and strict mode on. Generate TS types from the schema (or define in zod/TypeBox and emit JSON Schema) so the schema and types never diverge. Neither tool was verified here.

### Gaps
- Handlebars and Mustache docs were not fetched. Current maintenance status of Nunjucks, Handlebars and Mustache is unverified.
- TypeBox, zod-to-JSON-Schema and json-schema-to-ts were not researched.

## What are the known failure modes of generated requirements docs, and how do teams avoid them?

### Takeaway
The main failure modes are generated output drifting from the source, merge conflicts on committed generated files, and links rotting. The common mitigations are a CI step that regenerates and diffs, a schema plus referential-integrity checks, and treating generated files as build artifacts where possible.

### Cited Findings
- Git-Ape's docs-check workflow regenerates docs, runs `git diff` on the docs folder, and flags the PR as stale when the diff is non-empty. — [Git-Ape docs check](https://azure.github.io/git-ape/docs/workflows/git-ape-docs-check)
- One guide suggests regex checks for requirement IDs (such as `REQ-\d+`) in PR titles or descriptions, and failing builds when a spec changes without a matching code or test change. Another posts a requirement-to-changed-files trace table as a PR comment. — [Augment Code guide](https://www.augmentcode.com/guides/self-updating-documentation-docs-agents-sync), [DEV: keeping specs, tests, code in sync](https://dev.to/rosgluk/keeping-specs-tests-and-code-in-sync-in-ai-development-jm4)
- `req-cli` has a review command comparing requirements to `git diff <base>...HEAD`, emitting a markdown or JSON report, and excluding generated paths. — [req-cli](https://docs.rs/crate/req-cli/0.2.2/source/src/commands/review.rs)
- The search summary warned that a passing docs-diff check shows only that an edit happened, not that it is correct. It also noted that regenerate-and-diff tends to cause merge conflicts when branches touch generated files. Mitigation (regenerate in CI, treat as artifact) was that summary's own inference, not a sourced claim. — [Slite, docs as code](https://slite.com/learn/docs-as-code)
- Sphinx-Needs documentation of external needs notes that imported needs link out to the other project's web location, so cross-project links depend on that site being available. — [Sphinx-Needs](https://sphinx-needs.readthedocs.io/)

### Inferences
- Failure modes and mitigations:
  - Drift: add `npm run docs:check` (render to memory, compare to the committed file, fail with a hint to run the generator). Fits the `bin/ci` flow. Commit the rendered Markdown if humans read it on GitHub, since GitHub renders the Markdown but not the YAML as a doc.
  - Merge conflicts in the generated file: keep one file per requirement, or one stable-ordered list with one entry per block, so concurrent additions rarely touch the same lines. Never put a counter or "last updated" stamp in the output. Resolve conflicts in the source, then regenerate. Consider a `.gitattributes` `merge=ours`-style driver, or `linguist-generated`, for the rendered file (unverified).
  - ID collisions on parallel branches: sequential IDs conflict when two branches both add the next number. Either accept the conflict (it is rare, loud and cheap to fix) or reserve ranges. Hash or random IDs avoid this but hurt readability.
  - Dangling links: validate in code that every `links` target and every test-referenced ID exists, and that no deprecated or removed ID is referenced.
  - Silent staleness of the statement: if a requirement's text changes, linked tests may no longer verify it. Doorstop-style "suspect link" fingerprints address this, but I could not confirm Doorstop's mechanism (see Gaps).
  - Hand-editing the generated Markdown: the banner plus the CI check catch it.
- The "worst failure is a silently skipped spec" principle in AGENTS.md maps to: an unlinked requirement must show up as "uncovered" in the matrix, never be omitted.

### Gaps
- Evidence on merge-conflict behaviour is thin and vendor-blog quality. No primary source on `.gitattributes` handling of generated files was fetched.
- Doorstop's suspect-link and fingerprint behaviour is not in the page fetched. It is widely described elsewhere, but I found no source here.

## Is JSON, YAML, or TOML the better source format for human-edited requirements, and why?

### Takeaway
YAML is the pragmatic choice for human-edited, multi-line prose records, provided it is parsed as YAML 1.2 and validated by schema. JSON has no comments or trailing commas and is poor for prose. TOML avoids YAML's pitfalls but its array-of-tables syntax is awkward for long records and its ecosystem is smaller. A schema removes most of YAML's typing risk.

### Cited Findings
- Standard JSON (RFC 8259) forbids comments and trailing commas. One blog calls the trailing comma the most common parse error in human-edited JSON. JSONC and JSON5 add comments but fail in standard JSON parsers. — [DEV comparison, vendor-ish](https://dev.to/jsontoall_tools/json-vs-yaml-vs-toml-which-configuration-format-should-you-use-in-2026-1hlb), [Lucid: why JSON isn't a good configuration language](https://lucid.co/techblog/2018/07/16/why-json-isnt-a-good-configuration-language)
- YAML supports `#` comments. Its pain points are whitespace sensitivity (a tab is a parse error) and block scalar chomping indicators. TOML has comments and no indentation or trailing-comma problems, but critics cite thinner language support and confusing `[[ ]]` syntax. Converting commented YAML or TOML to JSON loses the comments. — [dev.to comparison](https://dev.to/jsontoall_tools/json-vs-yaml-vs-toml-which-configuration-format-should-you-use-in-2026-1hlb), [devtoolbox comparison](https://devtoolbox.dedyn.io/blog/json-vs-yaml-vs-toml) (blog-quality sources, flagged by the search summary as needing verification)
- In YAML 1.1 the bare value `NO` parses as boolean false (the "Norway problem"). Versions like `3.10` can be read as numbers and `Null` becomes null. — [Bram.us, The Norway Problem](https://bram.us/2022/01/11/yaml-the-norway-problem)
- StrictYAML avoids this by treating all values as strings unless a schema types them. It warns that validating the output of a standard parser still suffers the Norway problem and loses line numbers. — [StrictYAML: implicit typing removed](https://hitchdev.com/strictyaml/why/implicit-typing-removed/)
- The Node `yaml` package defaults to YAML 1.2 core schema, where `NO` is a string, and keeps comments through its Document API. — [yaml docs](https://eemeli.org/yaml/)
- Doorstop (YAML per item), Backstage (YAML descriptors) and Sphinx-Needs (JSON export, TOML config) show all three formats in this ecosystem. — [Doorstop](https://doorstop.readthedocs.io/en/latest/), [Backstage](https://backstage.io/docs/features/software-catalog/descriptor-format), [Sphinx-Needs setup](https://x-as-code.useblocks.com/tutorials/sphinx-needs-setup.html)

### Inferences
- Recommendation for this repo: YAML 1.2 source, parsed with the `yaml` package, validated with Ajv, with JSON Schema published as `requirements.schema.json` so editors (the YAML language server via a `# yaml-language-server` pragma, which this repo's no-comments rule forbids, so use `.vscode/settings.json` `yaml.schemas` instead) give completion and inline errors. Note that the no-comments rule makes YAML's comment advantage moot for this repo. That tilts the choice somewhat toward JSON, but JSON's multi-line strings (escaped `\n`) are very poor for prose statements and rationale.
- If the zero-surprise requirement dominates, quote all string scalars or use a restricted YAML subset enforced by a lint (no anchors, no merge keys, no implicit booleans). Using `yaml`'s `failsafe` or `core` schema plus Ajv `type: string` on IDs and titles prevents `NO`-style surprises.
- TOML would suit a flat key-value config, not a list of 50+ records with prose.
- Readability for non-engineers: use block scalars (`|`) for statements, keep records flat (few nested levels), keep keys short and obvious, and give them the rendered Markdown as the reading surface. Non-engineers should rarely need to read the YAML itself.
- One file per requirement (Doorstop style) vs one file for all: one file gives smaller diffs and fewer conflicts but more files. One file is easier to review as a whole. For under about 100 requirements, a single file per area (or one file) is likely enough.

### Gaps
- The format-comparison sources are blogs, some vendor-driven. No standard-body source on authoring ergonomics exists.
- No usability study of non-engineers editing YAML was found.

## How should requirements link to tests and code (IDs, matrices, ID stability)?

### Takeaway
Put the requirement ID in the test title or a test tag, extract IDs by script, and generate a coverage matrix from the intersection of requirement IDs and test IDs. Fail CI on dangling or uncovered IDs. Keep IDs immutable.

### Cited Findings
- A Cypress approach loads requirements from JSON files, tags each test with its requirement ID, and runs a script over the results to extract IDs. — [Zdanovich, requirements in the codebase](https://ivanzdanovich.github.io/notes/Testing/integrating-requirements-into-codebase.html)
- `@actualwave/traceability-matrices` has a Cypress adapter that writes trace records and generates matrices. — [npm](https://npmjs.com/package/@actualwave/traceability-matrices)
- Test names of the form `CUST_API_001: Should list all customers` are used as IDs, and tags map to Allure labels. Another page describes tag validation against a registry with `@cypress/grep`. — [NextSpark Allure](https://www.nextspark.dev/docs/testing/allure-reporting), [NextSpark tag validation](https://www.nextspark.dev/docs/testing/tag-validation-system)
- A JUnit-based approach reads requirement IDs from `<property name="requirement" value="REQ-010"/>` in XML reports. — search summary at [Testomat](https://testomat.io/?p=33780) (secondary)
- Eclipse S-CORE docs-as-code uses Bazel and sphinx-needs to generate links between implementation, tests and documentation, merging per-repo JSON caches and turning test results into external needs. — [S-CORE source code linker](https://eclipse-score.github.io/docs-as-code/main/internals/extensions/source_code_linker.html)
- StrictDoc supports markers in source code and relation-side links. — [StrictDoc user guide](https://strictdoc.readthedocs.io/en/latest/strictdoc_01_user_guide.html)
- Backstage generates relations from reference fields and treats relations as authoritative, not the raw spec. — [Backstage](https://backstage.io/docs/features/software-catalog/descriptor-format)

### Inferences
- Concrete scheme for Vitest and RSpec: put `[FR13]` (or `FR13:`) in `describe`/`it` titles, and extract with a regex over the test sources (static, fast, no test run needed) or over the JUnit and Vitest JSON reporter output (reflects what actually ran). Use a strict regex `\bFR\d+\b` and validate every match against the requirement list.
- Matrix outputs: requirement to tests (with file paths), plus an "uncovered" list and an "orphan test tags" list. Render it as a Markdown table, sorted by ID.
- CI gates: (1) every requirement with status `implemented` must have at least one test, (2) every ID found in tests exists, (3) no test references a `deprecated` or `superseded` ID without a note.
- ID stability rules: IDs are never renumbered or reused. Retire by `status: deprecated` (with `supersededBy`), not by deleting. A rename of title or statement does not change the ID. A lint can compare against the previous git revision of the source to catch deleted or renumbered IDs (not verified in any tool).
- Static scanning of test titles has a gap: a test title can claim an ID without really verifying it. This is a human review concern, so list "verifiedBy" explicitly where precision matters.

### Gaps
- No Vitest-specific requirement-tagging documentation was found. The Vitest search result returned only generic config docs.
- RSpec-specific tagging (metadata such as `requirement: "FR13"`) was not researched.

## What lint rules improve requirement quality, and what design analogies apply (OpenAPI, SPDX, CycloneDX, Backstage, MADR)?

### Takeaway
Combine schema checks (shape), referential checks (links, IDs) and wording checks (EARS-style, one "must" per statement). The one-spec, many-renderings model is exactly what CycloneDX, Backstage and (per my knowledge, unverified here) OpenAPI do.

### Cited Findings
- CycloneDX is one spec with JSON, XML and Protobuf encodings and distinct media types, versioned (1.7) and standardised as ECMA-424. — [CycloneDX](https://cyclonedx.org/specification/overview/)
- Backstage: versioned envelope, per-kind spec, deterministic naming rules, derived relations. — [Backstage](https://backstage.io/docs/features/software-catalog/descriptor-format)
- MADR: a Markdown template with optional front matter. It has no automatic tooling for ADRs, and uses markdownlint for linting. For large projects, ADR numbers can be unique only within a subdirectory category. — [MADR](https://adr.github.io/madr/)
- JSON Schema: `additionalProperties: false` only sees properties in its own subschema and can break `allOf` extensions. `unevaluatedProperties` (draft 2019-09 onward) fixes that. `required` is empty by default. Unanchored `patternProperties` regexes match substrings, so anchor with `^...$`. — [JSON Schema object reference](https://json-schema.org/understanding-json-schema/reference/object)
- EARS templates (above) provide a checkable wording pattern. — [EARS](https://alistairmavin.com/ears/)

### Inferences
- Schema rules: `id` with `pattern: "^FR[0-9]+$"`, `status` as an enum, `statement` with `minLength`, `unevaluatedProperties: false` at the record level to catch typos, `schemaVersion` const.
- Referential rules: unique IDs, all link targets exist, no cycles in `supersedes`, `implemented` implies test coverage, `deprecated` implies `supersededBy` or a reason.
- Wording rules (custom lint, cheap regex): statement contains exactly one `must`/`shall`, begins with an EARS keyword or "The `<system>`", and avoids vague words ("fast", "user-friendly", "etc.", "and/or", "as appropriate"). Treat these as warnings and the structural rules as errors. These are a standard INCOSE/EARS-style checklist, not verified against INCOSE here.
- Analogy summary: OpenAPI (one document, many generators: Swagger UI, Redoc, codegen) is the canonical "single spec, many renderings" example, but I could not fetch its docs in this session. SPDX likewise ships JSON, YAML, RDF and tag-value serialisations of one model (unverified here).

### Gaps
- OpenAPI, SPDX and INCOSE guide content were not fetched, so claims about them are unverified background and should be checked before being quoted.
- CycloneDX `bom-ref` linking and the JSON schema internals were not found on the fetched page.
