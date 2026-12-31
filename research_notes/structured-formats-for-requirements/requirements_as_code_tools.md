# Requirements-as-code / docs-as-code tools (structured plain text in git), state as of 2026-11-29

Note: GitHub landing pages showed empty "Releases" sections via fetch, so release dates come from the GitHub releases API and PyPI JSON where noted. Star counts are from landing pages and may be stale.

## Which tools use a formal schema or own grammar as source of truth and generate other formats?

### Takeaway
StrictDoc (own `.sdoc` grammar, user-definable per document), Doorstop (YAML items, fixed core fields plus configurable extended attributes), reqstool (YAML) and Sphinx-Needs (RST directives, now with JSON-Schema validation) are the main schema-driven options. OpenFastTrace and Tracey instead mine IDs from Markdown or source and trace them, rather than owning a schema. Of these, StrictDoc and Doorstop are closest to "structured file is source of truth, render everything else".

### Cited Findings
- StrictDoc: plain-text `.sdoc` with bracketed blocks. A minimal file has `[DOCUMENT]` with TITLE and `[REQUIREMENT]` with UID, TITLE, STATEMENT. Python 3.10+, `pip install strictdoc`, Apache-2.0. — [GitHub](https://github.com/strictdoc-project/strictdoc)
- StrictDoc supports a custom `[GRAMMAR]` block: per-element `ELEMENTS` (SECTION, TEXT, REQUIREMENT) with typed fields and REQUIRED flags; example adds a custom `VERIFICATION` field alongside UID, TITLE, STATEMENT, COMMENT, and a requirement can then say `VERIFICATION: Test`. — [StrictDoc user guide source](https://raw.githubusercontent.com/strictdoc-project/strictdoc/main/docs/strictdoc_01_user_guide.sdoc)
- StrictDoc built-in fields seen in the guide: MID, UID, STATUS (e.g. `Active`), TITLE, STATEMENT (single line or multiline `>>>` block), RATIONALE, RELATIONS (Parent links to other UIDs, File links to source paths). — same user guide source
- StrictDoc export: the introduction lists HTML, RST, ReqIF, PDF, JSON, Excel. `strictdoc export .` produces static HTML; `strictdoc server .` runs a web UI (default http://127.0.0.1:5111) whose edits are written back to `.sdoc` and Markdown files; the guide says the server is not hardened for public networks. — [GitHub](https://github.com/strictdoc-project/strictdoc), user guide source above
- StrictDoc traceability: Parent/Child relations, Documentation Coverage, a "Compliance Matrix" example, project statistics (TBD/TBC counts), and links to source files. DATE/VERSION fields accept `@GIT_VERSION`, `@GIT_BRANCH`, `@GIT_COMMIT_DATETIME` macros. — user guide source above
- Doorstop: each linkable item is a YAML file in a directory; items in a directory form a document; documents form a tree. Links via `doorstop link HLTC001 SRD002`; running `doorstop` with no args validates the tree. `doorstop publish all ./public` generates HTML (landing page names only HTML; other formats not confirmed there). Python 3.10+, LGPLv3. — [GitHub](https://github.com/doorstop-dev/doorstop), [PyPI](https://pypi.org/pypi/doorstop/json)
- Doorstop item schema: `active`, `derived`, `header`, `level`, `links`, `normative`, `ref`, `reviewed` (a content hash for suspect-link detection), `text`. Items can also be Markdown with YAML frontmatter (header from first H1, body is text). Extra attributes are enabled under `attributes` and `publish` config. — [Doorstop item docs source](https://raw.githubusercontent.com/doorstop-dev/doorstop/develop/docs/reference/item.md)
- Sphinx-Needs: a Sphinx extension; requirements live in RST directives, e.g. `.. req:: User needs to login` with options `:id:`, `:status:`, `:tags:` (semicolon-separated), `:links:`. `id` must match `needs_id_regex`; `status` can be restricted via `needs_statuses`. — [directive docs](https://sphinx-needs.readthedocs.io/en/latest/directives/need.html)
- Sphinx-Needs schema validation: JSON-Schema-based `schemas.json` (or dict in `conf.py`) with severity violation/warning/info, local and network (linked-needs) checks; field/link types declared in `ubproject.toml` under `[needs.fields]` / `[needs.links]`. Described as intended to replace legacy `needs_constraints`/`needs_warnings`; docs shown are for 9.3.0. — [schema docs](https://sphinx-needs.readthedocs.io/en/latest/schema/index.html)
- Sphinx-Needs repo is a uv workspace with sphinx-codelinks (source-code markers to needs), sphinx-test-reports (JUnit, ctest, googletest, tox results to needs), sphinx-ai-index; exchange file `needs.json`; MIT. — [GitHub](https://github.com/useblocks/sphinx-needs)
- reqstool: requirements in `docs/reqstool/requirements.yml`, with references across systems/microservices; code and tests linked by `@Requirements` / `@SVCs` annotations (Java, Python, TypeScript); `reqstool status local -p docs/reqstool`; generates AsciiDoc/PDF reports and JSON export. Field names not confirmed (schema pages not read). — [reqstool docs](https://reqstool.github.io/reqstool/index.html)
- reqcov: reads requirements from Markdown, YAML, Doorstop items and ReqIF; JUnit XML for results; markers in any language via comments/decorators/macros; outputs `index.html` matrix, `matrix.csv`, `coverage.json`, `summary.md`, optional PDF and ReqIF; GitHub Action posts PR comment. v0.3.2, Nov 11 2026, MIT. — [PyPI](https://pypi.org/project/reqcov/)
- Reqord: stores requirements as YAML + Markdown in git, aimed at AI-assisted workflows; source-available-on-network-use license. Only a search snippet seen, not verified. — [search listing](https://github.com/kicchann/reqord)

### Inferences
- Only StrictDoc (grammar), Sphinx-Needs (JSON Schema), and Doorstop (fixed YAML schema plus extension attributes) give true schema enforcement. OFT and Tracey enforce only ID syntax and link integrity.
- A small project could also skip all of these and use plain YAML/JSON plus a JSON Schema and a tiny script; none of the tools above is required for that (this is my inference, not sourced).

### Gaps
- reqstool's field-level YAML schema and Reqord's real format were not fetched.
- Doorstop non-HTML publish formats (Markdown, text, LaTeX) were not confirmed from fetched pages.

## What do example requirement records look like?

### Takeaway
Records are small: an ID, a statement, and links, with status, rationale and verification as either built-in or custom fields. StrictDoc and Sphinx-Needs allow richer metadata; Doorstop is minimal; OFT and Tracey encode the ID inline in prose.

### Cited Findings
- StrictDoc:
  ```
  [REQUIREMENT]
  UID: REQ-002
  STATUS: Active
  TITLE: Move nodes between documents
  STATEMENT: >>>
  ...
  <<<
  RATIONALE: ...
  RELATIONS:
  - TYPE: Parent
    VALUE: REQ-001
  ```
  (assembled from the fields/values reported in the guide; exact RELATIONS layout was paraphrased by the fetcher, so check the guide before copying) — [user guide source](https://raw.githubusercontent.com/strictdoc-project/strictdoc/main/docs/strictdoc_01_user_guide.sdoc)
- Doorstop:
  ```yaml
  active: true
  derived: false
  header: |
    Identifiers
  level: 2.1
  links: []
  normative: true
  ref: ''
  reviewed: 9TcFUzsQWUHhoh5wsqnhL7VRtSqMaIhrCXg7mfIkxKM=
  text: |
    Doorstop **shall** provide unique and permanent identifiers to linkable
    sections of text.
  ```
  — [Doorstop item docs](https://raw.githubusercontent.com/doorstop-dev/doorstop/develop/docs/reference/item.md)
- Sphinx-Needs:
  ```
  .. req:: User needs to login
     :id: ID123
     :status: open
     :tags: user;login

     Our users needs to get logged in via our login forms.
  ```
  — [directive docs](https://sphinx-needs.readthedocs.io/en/latest/directives/need.html)
- OpenFastTrace Markdown: item ID format `artifact-type~name~revision` (e.g. `dsn~my-requirement~1`; `#` accepted instead of the second `~`); a Markdown heading directly before the ID becomes the title; `Covers: req~a~1, req~b~2`, `Depends:` list, `Needs: impl, utest`, `Tags: a, b`. Status and Rationale are listed as optional fields but no Markdown syntax for them was found in the design doc read. — [OFT design doc](https://raw.githubusercontent.com/itsallcode/openfasttrace/main/doc/spec/design.md)
- Tracey spec: rule written as `r[channel.id.allocation]` on its own line followed by text; versioned `r[auth.login+3]`; code annotations `// r[impl req.id]`, `// r[verify req.id]`, also `depends`, `related`. Can also read StrictDoc `.sdoc` UIDs. Config in `.config/tracey/config.styx`. — [Tracey README](https://raw.githubusercontent.com/bearcove/tracey/main/README.md)

### Inferences
- No tool ships priority as a built-in; it would be a custom field (StrictDoc grammar, Sphinx-Needs option, Doorstop extended attribute).
- For a project like specmap, a record of id, title, statement, rationale, status, links (to code/tests), verification maps directly onto StrictDoc's grammar or Sphinx-Needs options.

### Gaps
- No confirmed example of priority fields in any tool.

## Traceability, rendering, and maintenance status; best fit for a small single-repo CLI project

### Takeaway
All main tools were released in 2026 except Tracey's cadence is bursty. StrictDoc is the most self-contained single-tool option (Python, one pip install, HTML/PDF/RST/ReqIF/Excel/JSON, code links, matrix). OFT and Tracey are the lightest if requirements already live in Markdown and only code/test coverage tracing is wanted. Sphinx-Needs is powerful but pulls in the Sphinx stack.

### Cited Findings
- StrictDoc: latest 0.32.2 published 2026-11-26 (0.32.1 and 0.32.0 on 2026-11-22), very active; 7,219 commits, 159 open issues, 469 stars; Apache-2.0. Pre-1.0 version. — [GitHub releases API](https://api.github.com/repos/strictdoc-project/strictdoc/releases?per_page=3), [GitHub](https://github.com/strictdoc-project/strictdoc), [PyPI](https://pypi.org/pypi/strictdoc/json)
- Sphinx-Needs: 9.3.0 on 2026-11-19; 9.2.0 on 2026-11-04; 9.1.0 on 2026-10-22; 9.0.0 on 2026-10-14. Very active. 2,160 commits, 330 stars, MIT. — [PyPI](https://pypi.org/pypi/sphinx-needs/json), [GitHub](https://github.com/useblocks/sphinx-needs)
- Sphinx-Needs rendering: `needtable`, `needflow` directives; Sphinx outputs (HTML, PDF via LaTeX, etc.) and `needs.json`. Safety-standard topics (DO-178C, ISO 26262, IEC 61508). — [directive docs](https://sphinx-needs.readthedocs.io/en/latest/directives/need.html), [GitHub](https://github.com/useblocks/sphinx-needs)
- Doorstop: v3.2 on 2026-07-10, v3.1 on 2026-01-31, v3.0.2 on 2025-06-16; slower cadence but maintained; 2,853 commits, 706 stars, LGPLv3. — [GitHub releases API](https://api.github.com/repos/doorstop-dev/doorstop/releases?per_page=3), [GitHub](https://github.com/doorstop-dev/doorstop)
- OpenFastTrace: 4.12.1 and 4.12.0 on 2026-11-27, 4.11.0 on 2026-10-18; Java 17+; GPL-3.0; 221 stars. Tracing reports: plain text and HTML (summary, progress bar); ReqM2 SpecObject export; Maven/Gradle plugins, JBang, CLI; plugin-based reporters. Needs coverage by artifact type (`Needs: impl, utest`) is the core check. — [GitHub releases API](https://api.github.com/repos/itsallcode/openfasttrace/releases?per_page=3), [GitHub](https://github.com/itsallcode/openfasttrace), [design doc](https://raw.githubusercontent.com/itsallcode/openfasttrace/main/doc/spec/design.md)
- Tracey (bearcove): "CLI, Web, LSP, and MCP toolkit to measure spec coverage in Rust codebases"; Apache-2.0; 262 stars; not archived; last push 2026-11-21; releases v1.4.0 (2026-05-15), v1.3.0 (2026-03-04), v1.2.0 (2026-03-03); 1.0.0 reported late Dec 2025 (search summary). Commands: `tracey query status|uncovered|untested|stale|unmapped|validate`, `--deny warnings` for CI, `tracey pre-commit` fails if rule text changed without version bump, `tracey bump`, web dashboard, MCP server, installable agent skill. Its annotation model is language-comment based; Rust-focused by description but markers are comments. — [GitHub API](https://api.github.com/repos/bearcove/tracey), [releases API](https://api.github.com/repos/bearcove/tracey/releases?per_page=3), [README](https://raw.githubusercontent.com/bearcove/tracey/main/README.md), [search summary](https://rust-digger.code-maven.com/crates/tracey)
- Other Rust options named in search: duvet (AWS, spec-to-implementation linker), mantra, qa, trace-doc. Not examined; maintenance unknown. — [search results](https://github.com/cryspen/duvet)
- RTEMS evaluated requirements tools and found rmToo and Doorstop best candidates, requiring plain-text storage with no database. — [RTEMS tooling docs](https://docs.rtems.org/docs/5.3/eng/req/tooling.html)
- Zettelkasten-style: no dedicated requirements tool found in this research; nothing sourced.
- Newer (2025-2026) entrants found: reqstool, reqcov (v0.3.2, Nov 2026), Reqord, Tracey. Maintenance of reqstool and Reqord not checked.

### Inferences
- Best fit for a small single-repo CLI project (TypeScript/Ruby, no Sphinx/Java in the stack): (1) StrictDoc if you want one structured source with HTML/PDF/matrix output, accepting a Python dependency and pre-1.0 churn; (2) Tracey if you prefer Markdown rules with `r[...]` IDs and code-comment links, strong CI gating and version-bump discipline, plus it reads `.sdoc` too; (3) Doorstop for minimal YAML-per-item but slower development; (4) OFT only if a JVM is acceptable. Sphinx-Needs is heavy for this size.
- Given the repo rule "no code comments anywhere", comment-based code annotations (Tracey `// r[impl ...]`, OFT, reqcov markers, Sphinx-CodeLinks) conflict with it; StrictDoc's RELATIONS with File links, or linking via test names/IDs in a map file, avoid code comments. This is my inference from the repo's AGENTS.md rule and the tools' annotation syntax.
- Adding any of these would add a dependency, which AGENTS.md rule 8 says needs an explicit ask.

### Gaps
- Doorstop and StrictDoc maintainer-count/bus-factor not assessed.
- OFT HTML report CLI selection flag not confirmed.
- StrictDoc code-linking syntax details (beyond File relations) and second fetch of the truncated half of the user guide were not read.
- No sourced Zettelkasten-style requirements tooling.
