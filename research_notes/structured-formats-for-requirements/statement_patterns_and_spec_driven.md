# Statement patterns and spec-driven formats for requirement content

## What are the EARS patterns and how would they map to structured fields?

### Takeaway
EARS has five basic patterns (ubiquitous, state-driven, event-driven, optional-feature, unwanted-behaviour) plus complex combinations, all sharing one fixed clause order: preconditions, trigger, system name, response. That maps cleanly to a record with `pattern`, `preconditions[]`, `trigger`, `feature`, `system`, `responses[]`, from which the sentence can be rendered and validated.

### Cited Findings
- Generic syntax: clauses in fixed order, optional preconditions, optional trigger, system name, then response. Zero or more preconditions, zero or one trigger, one system name, one or more responses. — [Mavin EARS page](https://alistairmavin.com/ears/)
- Ubiquitous (no keyword): "[system] shall [response]". — [Mavin EARS page](https://alistairmavin.com/ears/)
- State-driven (While): "While [precondition], [system] shall [response]". — [Mavin EARS page](https://alistairmavin.com/ears/)
- Event-driven (When): "When [trigger], [system] shall [response]". — [Mavin EARS page](https://alistairmavin.com/ears/)
- Optional feature (Where): "Where [feature is included], [system] shall [response]". — [Mavin EARS page](https://alistairmavin.com/ears/)
- Unwanted behaviour (If, Then): "If [trigger], then [system] shall [response]". — [Mavin EARS page](https://alistairmavin.com/ears/)
- Complex: combine keywords, e.g. "While [precondition], When [trigger], [system] shall [response]"; If/Then can appear inside complex requirements. — [Mavin EARS page](https://alistairmavin.com/ears/)
- Origin: Rolls-Royce, from analysing airworthiness regulations for a jet engine control system. — [Mavin EARS page](https://alistairmavin.com/ears/)
- Original paper: Mavin, Wilkinson, Harwood, Novak, "Easy Approach to Requirements Syntax (EARS)", RE'09, pp. 317-322, DOI 10.1109/RE.2009.9. Later: Big Ears (RE'10), Easy EARS (RE'11), Listens Learned (RE'16), Ten Years of EARS (IEEE Software 2019). — [Wikipedia](https://en.wikipedia.org/wiki/Easy_Approach_to_Requirements_Syntax)
- Kiro uses an uppercase variant: "WHEN [condition/event] THE SYSTEM SHALL [expected behavior]". — [Kiro feature specs](https://kiro.dev/docs/specs/feature-specs/)

### Inferences
- Proposed fields (my design, not from a source):
```yaml
statement:
  pattern: ubiquitous | state | event | optional | unwanted | complex
  while: [string]        # preconditions, 0..n
  when: string           # trigger, 0..1 (for unwanted pattern this is the "If" trigger)
  where: string          # feature, optional pattern
  system: string         # must match glossary term
  shall: [string]        # responses, 1..n
  negative: bool         # shall not
```
- JSON Schema `if/then` can enforce pattern/keyword consistency (e.g. `pattern: event` requires `when`, forbids `while` unless complex). Rendering is a deterministic template, so the stored sentence need not be free text. The fixed order makes round-trip parsing from Markdown feasible.
- For this repo (a CLI that fails toward running more), the "unwanted behaviour" pattern fits the "any uncertainty widens selection" rules well.

### Gaps
- Mavin's page does not give a full citation; the RE'09 citation comes from Wikipedia (secondary).
- Did not verify EARS+ or the 2019 retrospective contents.

## What attributes does INCOSE recommend for each requirement (id, rationale, verification method, etc.)?

### Takeaway
INCOSE GtWR v4 (July 2023) defines characteristics of well-formed requirements (C1 to C15) and 42 rules, and recommends attributes: unique ID, a separate rationale, and bidirectional traceability. Verification method is described but was not confirmed as a formal attribute in the sources I could read.

### Cited Findings
- Current version INCOSE-TP-2010-006-04, July 2023, harmonised with ISO/IEC/IEEE 15288 and SE Handbook v5. — [search result of INCOSE v4 summary sheet](https://www.incose.org/docs/default-source/working-groups/requirements-wg/guidetowritingrequirements/incose_rwg_gtwr_v4_summary_sheet.pdf) (the PDF itself returned 403 to me; claim comes from the search snippet)
- Individual characteristics: C1 Necessary, C2 Appropriate, C3 Unambiguous, C4 Complete, C5 Singular, C6 Feasible, C7 Verifiable (C8 Correct and C9 Conforming exist in the Guide but were not described in the article read). — [Jama summary](https://www.jamasoftware.com/requirements-management-guide/writing-requirements/incose-requirements-writing-guide/)
- Set characteristics: C10 Complete, C11 Unique (consistent), C12 Feasible, C15 Correct (C13, C14 not described in source). — [Jama summary](https://www.jamasoftware.com/requirements-management-guide/writing-requirements/incose-requirements-writing-guide/)
- 42 rules in v4. Examples: R1 consistent sentence pattern, R2 active voice, R4 glossary-defined terms, R7 no vague quantifiers, R8 no escape clauses, R16 limited negation, R18 one requirement per statement, R19 flag combinators, R31 implementation only with documented rationale, R34 measurable performance, R36 terms/units match ontology, R40 decimal numbering. — [Jama summary](https://www.jamasoftware.com/requirements-management-guide/writing-requirements/incose-requirements-writing-guide/)
- Recommended attributes: unique identifier; rationale as a separate attribute (why, and assumptions), not mixed into the statement; bidirectional traceability to parent needs/requirements. Verification via test, demonstration, analysis is described but not listed as a formal attribute in that article. — [Jama summary](https://www.jamasoftware.com/requirements-management-guide/writing-requirements/incose-requirements-writing-guide/)
- Hooks (INCOSE RWG): good requirement is necessary, verifiable, attainable; one thought per requirement. — [search result summary](https://www.incose.org/docs/default-source/working-groups/requirements-wg/gtwr/incose_rwg_gtwr_v4_040423_final_drafts.pdf)
- NASA SEH: state WHAT not HOW; don't mix rationale into the statement. — [NASA SEH App. C](https://www.nasa.gov/seh/appendix-c-how-to-write-a-good-requirement)
- StrictDoc default fields: UID, STATUS, TITLE, STATEMENT, RATIONALE, COMMENT; extensible (PRIORITY, OWNER, ASIL). Doorstop stores one YAML file per item with validations. — [StrictDoc docs](https://strictdoc.readthedocs.io/en/latest/strictdoc_01_user_guide.html), [Doorstop item reference](https://github.com/jacebrowning/doorstop/blob/develop/docs/reference/item.md)

### Inferences
- Minimal INCOSE-aligned record: `id`, `statement` (structured), `rationale`, `parents[]`/`children[]` (trace), `verification: {method: test|analysis|inspection|demonstration, ref}`, `status`, `priority`. Verification-method enum (Test/Analysis/Inspection/Demonstration) is standard systems-engineering practice but I did not find it cited in the INCOSE sources here.
- Several INCOSE rules are lintable mechanically: banned vague words (R7), escape clauses (R8: "as appropriate", "if practicable"), combinators in the statement (R19: "and"/"or"), exactly one "shall" (R18), glossary term check (R4), numeric units (R34/R36).

### Gaps
- INCOSE PDFs were inaccessible (403); full rule text, R1 to R42 names, and the official attribute list (the guide has an attributes chapter) were not verified. C8, C9, C13, C14 definitions not confirmed.

## How do Spec Kit, Kiro, and OpenSpec structure requirements files, and are they machine-validatable?

### Takeaway
All three use Markdown as the source of truth with convention-based structure; none uses JSON/YAML records for requirement content. OpenSpec has the most real tooling (`openspec validate --json`, delta sections); Kiro uses EARS lines; Spec Kit uses numbered FR/SC lines and Given/When/Then, validated mainly by the agent via templates and clarification markers.

### Cited Findings
- Spec Kit spec template: header fields (Feature Branch, Created, Status, Input); "User Scenarios & Testing" with `### User Story N - Title (Priority: P1)`, "Why this priority", "Independent Test", "Acceptance Scenarios" as `1. **Given** ..., **When** ..., **Then** ...`; Edge Cases; "Functional Requirements" as `- **FR-001**: System MUST ...`; Key Entities; "Success Criteria" as `- **SC-001**: ...` (technology-agnostic, measurable); Assumptions. — [spec-template.md](https://raw.githubusercontent.com/github/spec-kit/main/templates/spec-template.md)
- Spec Kit marks unclear items inline as `[NEEDS CLARIFICATION: ...]`. — [spec-template.md](https://raw.githubusercontent.com/github/spec-kit/main/templates/spec-template.md)
- Spec Kit commands: `/speckit-constitution`, `specify`, `plan`, `tasks`, `implement`, `converge` (loop until `Converged`); bug commands with verdicts verified/partial/failed. Repo has `.specify/memory/`, `.specify/bugs/<slug>/`. The README page documents no content validation of specs. — [Spec Kit repo](https://github.com/github/spec-kit)
- Kiro: `.kiro/specs/<feature>/` with `requirements.md` (user stories + acceptance criteria), `design.md`, `tasks.md`; bugfix specs use `bugfix.md` (current, expected, unchanged behavior). — [Kiro specs](https://kiro.dev/docs/specs/), [AWS Builder Center](https://builder.aws.com/content/3DWagLjqsjIIIJ9evVne8P4ZbD6/kiro-specs-stop-improvising-and-start-planning-features-with-ai)
- Kiro official example lines: `WHEN a user submits valid registration data THE SYSTEM SHALL create a new user account`, under `##`/`###` headings. — [Kiro requirements-first](https://kiro.dev/docs/specs/feature-specs/requirements-first/)
- Kiro "Analyze Requirements" is an LLM check for inconsistencies, ambiguities, conflicts, gaps, not a schema validator. — [Kiro feature specs](https://kiro.dev/docs/specs/feature-specs/)
- Third-party Kiro-style tooling (cc-sdd) uses numeric-ID requirement headings ("Requirement 1"); community, not official. — [Tessl](https://tessl.io/registry/skills/github/gotalab/cc-sdd/kiro-spec-requirements)
- OpenSpec layout: `openspec/specs/` (live), `openspec/changes/<name>/` with `proposal.md`, `specs/`, `design.md`, `tasks.md`; archived to `changes/archive/<date>-<name>/`. — [OpenSpec repo](https://github.com/Fission-AI/OpenSpec)
- OpenSpec spec format: `## Purpose`, `## Requirements`; `### Requirement: <name>` with normative text (SHALL/MUST per RFC 2119); `#### Scenario: <name>` with `**WHEN**`/`**THEN**` (GIVEN/WHEN/THEN/AND). Delta files use `## ADDED|MODIFIED|REMOVED Requirements`; removing the last requirement requires `retire_capabilities: true`. — [OpenSpec repo](https://github.com/Fission-AI/OpenSpec), [concepts.md](https://raw.githubusercontent.com/Fission-AI/OpenSpec/main/docs/concepts.md)
- OpenSpec `openspec validate` (`--all/--changes/--specs`, `--strict`, `--json`, `--concurrency`): structural checks; MODIFIED checked against main specs; zero-delta change fails unless `skip_specs: true` in `.openspec.yaml`. JSON: `version`, `results.changes[] {name, valid, warnings}`, `summary {total, valid, invalid}`. — [OpenSpec CLI doc](https://raw.githubusercontent.com/Fission-AI/OpenSpec/main/docs/cli.md)

### Inferences
- Only OpenSpec offers a deterministic validator with machine-readable output; its rules are structural (headings, deltas, scenarios), not EARS-conformance.
- Common denominator across all three: ID/name heading + one normative sentence + scenario list in Given/When/Then. This is easily represented as `{id, title, statement, scenarios[{given[], when, then[]}]}` and rendered to any of the three Markdown dialects.

### Gaps
- Official Kiro requirements.md full template and user-story line format were not found on official pages.
- OpenSpec's exact validation rules (SHALL required, at least one scenario) and RENAMED delta not confirmed in fetched pages. Spec Kit `spec-driven.md` and extension/validation scripts not read. Kiro/Spec Kit behavior changes quickly; verified only at time of fetch (Nov 2026).

## Other notations: Rupp/MASTeR, user stories, Gherkin, RFC 2119

### Takeaway
MASTeR is a slot-based sentence template (main template plus condition templates), Gherkin gives a strict keyword grammar for scenarios, and RFC 2119 (as clarified by RFC 8174) defines modal keywords. Each maps to a small set of fields.

### Cited Findings
- MASTeR (Rupp, SOPHIST, "Mustergueltige Anforderungen"): six slots A to F; a main template plus optional condition template; three condition types: time, event, logic. A 2024 Requirements Engineering study found MASTeR and Boilerplates achieve the best completeness among compared template systems. — [Springer RE journal 2024](https://link.springer.com/article/10.1007/s00766-024-00427-0) (via search snippets; full text not read), [KIT paper](https://publikationen.bibliothek.kit.edu/1000194588/183886163)
- Gherkin: one `Feature` per file; `Rule` (Gherkin 6+) groups scenarios; `Example`/`Scenario` with Given/When/Then/And/But/`*`, 3 to 5 steps recommended; `Background`; `Scenario Outline` with `Examples` tables and `<param>`; tags `@`; doc strings, data tables; `# language:` header. — [Cucumber Gherkin reference](https://cucumber.io/docs/gherkin/reference/)
- RFC 2119 (Bradner, 1997, BCP 14): MUST/REQUIRED/SHALL, MUST NOT/SHALL NOT, SHOULD/RECOMMENDED, SHOULD NOT/NOT RECOMMENDED, MAY/OPTIONAL. Updated by RFC 8174 (only uppercase carries the meaning). — [RFC 2119](https://datatracker.ietf.org/doc/html/rfc2119)
- User stories with acceptance criteria: Kiro's requirements.md and Spec Kit's `### User Story N (Priority: Pn)` both pair a story with testable criteria. — [Kiro](https://kiro.dev/docs/specs/), [Spec Kit template](https://raw.githubusercontent.com/github/spec-kit/main/templates/spec-template.md)

### Inferences
- Field mappings (my design):
  - Rupp: `condition: {kind: time|event|logic, text}`, `system`, `modality` (shall/should/will/may), `activity_kind` (autonomous / user-interaction / interface), `object`, `details`. Slot names beyond "A is the condition" are from my background knowledge, not verified.
  - User story: `story: {as_a, i_want, so_that}` plus `acceptance[]`; `so_that` doubles as rationale.
  - Gherkin: `scenarios[{name, tags[], given[], when, then[], examples?{columns, rows}}]`; `Rule` maps to a requirement grouping its scenarios. The messages/AST JSON protocol of the Cucumber Gherkin parser exists in my background knowledge but I did not verify it in sources; could be used to parse/validate `.feature` text.
  - RFC 2119: `modality` enum {must, must_not, should, should_not, may}; EARS "shall" equals MUST. Lint: uppercase-only keywords per RFC 8174.

### Gaps
- Rupp slots B to F and activity types not confirmed from a source. Gherkin machine-readable AST not confirmed in fetched docs.

## Which combination is most commonly recommended for a machine-readable requirements record?

### Takeaway
I found no single authoritative source recommending a combination. The pattern in practice: per-requirement record with ID + rationale + trace links (INCOSE/StrictDoc/Doorstop) + an EARS statement (Kiro, widely adopted) + Given/When/Then scenarios as acceptance criteria (Spec Kit, OpenSpec, Gherkin) + RFC 2119 modality.

### Cited Findings
- Kiro (EARS), Spec Kit (MUST + Given/When/Then), and OpenSpec (SHALL + WHEN/THEN scenarios) all converge on normative sentence plus testable scenarios. — see sources above.
- Requirements-as-code tools store structured fields: Doorstop (YAML, one file per item, validated), StrictDoc (UID/STATUS/TITLE/STATEMENT/RATIONALE/COMMENT, custom fields). sphinx-needs uses RST directives, not YAML. — [StrictDoc](https://strictdoc.readthedocs.io/en/latest/strictdoc_01_user_guide.html), [Doorstop](https://github.com/jacebrowning/doorstop/blob/develop/docs/reference/item.md)

### Inferences
- Suggested synthesis record (my proposal):
```yaml
id: FR13
title: Daily log files
status: accepted
priority: must
statement: {pattern: event, when: "a command runs", system: "specmap", shall: ["append a line to .specmap/logs/<date>.log"]}
rationale: "..."
verification: {method: test, ref: test/...}
trace: {parents: [], related: []}
scenarios:
  - {name: "...", given: [..], when: "..", then: [..]}
```
- Validate with JSON Schema (pattern/keyword consistency, enums, ID regex) plus lint rules for INCOSE-style checks; render Markdown (FR-001 style or OpenSpec style) from the record. Markdown stays a rendering target, not the source, which gives the validation OpenSpec/Spec Kit lack.

### Gaps
- No survey or authoritative source on "most common" combination; this is an inference from tool convergence.
