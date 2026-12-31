# Standards and interchange formats for requirements (ReqIF, OSLC RM, ISO 29148, SysML, JSON/YAML schemas)

Research date: 2026-11-29. Source dates are given inline where known. Several sources are secondary or search snippets; flagged where so. Full text of ISO 29148 is paywalled and was not read (the iTeh sample PDF contains only front matter, TOC and definitions).

## 1. ReqIF data model, serialization, tooling, adoption, and any JSON equivalent

### Takeaway
ReqIF is an OMG XML interchange format (latest 1.2, July 2016) built from SpecObjects (typed by SpecTypes), SpecRelations and hierarchical Specifications. Its normative machine-readable artefacts are XSD and CMOF/XMI only. I found no official JSON form of ReqIF. The OMG page's RDF/JSON-LD links are metadata about the spec document, not a ReqIF serialization.

### Cited Findings
- ReqIF is an XML-based exchange format for requirements and metadata, developed in the automotive industry — [Wikipedia: ReqIF](https://en.wikipedia.org/wiki/Requirements_Interchange_Format)
- Data model: SpecObject is the container for a requirement and holds user-defined attributes; SpecRelation links objects and can carry its own attributes; Specification is a hierarchical tree structuring SpecObjects, and one SpecObject can be referenced multiple times — [Wikipedia: ReqIF](https://en.wikipedia.org/wiki/Requirements_Interchange_Format)
- Attribute datatypes: Boolean, Integer, Real, String, Enumeration (user-defined values), XHTML (formatted text, embedded images); some can be range-constrained — [Wikipedia: ReqIF](https://en.wikipedia.org/wiki/Requirements_Interchange_Format)
- SpecType (informal description from the Eclipse RMF tutorial): the list of attributes a SpecObject can carry. Only informal; the normative PDF was not read — [search result summary of RMF tutorial](https://eclipse.googlesource.com/rmf/org.eclipse.rmf.documentation/+/e44f016eef50e7e7e2c390428098d8cff914a21a/org.eclipse.rmf.documentation/rmf-latex/tutorial.tex)
- Serialization: XML root element `REQ-IF` holding file header, datatype definitions and content; extensions `.reqif` and `.reqifz` (zipped); GUIDs give identity across the supply chain; files must validate against the schema and exchange partners must agree on a common data model — [Wikipedia: ReqIF](https://en.wikipedia.org/wiki/Requirements_Interchange_Format)
- History: RIF 2004 by HIS (German automotive consortium); 2008 maintenance to ProSTEP iViP; 2010 submitted to OMG and renamed ReqIF (to avoid clash with W3C Rule Interchange Format); 1.0.1 adopted April 2011; 1.1 October 2013; 1.2 July 2016. XSD and model unchanged across 1.0.1, 1.1, 1.2 so files are equivalent — [Wikipedia: ReqIF](https://en.wikipedia.org/wiki/Requirements_Interchange_Format); [OMG ReqIF page](https://www.omg.org/spec/ReqIF)
- OMG normative machine-readable files for 1.2: `reqif.cmof` (CMOF/XMI), `reqif.xsd`, `driver.xsd` — [OMG ReqIF page](https://www.omg.org/spec/ReqIF)
- The OMG page links RDF and JSON-LD, but these are About-ReqIF.rdf / About-ReqIF.jsonld, i.e. spec-document metadata, not ReqIF content serializations — [OMG ReqIF page](https://www.omg.org/spec/ReqIF). This contradicts a search-engine summary that claimed OMG publishes ReqIF in JSON-LD; that claim is unsupported.
- The OMG issue tracker has open items for a 1.3 revision (e.g. REQIF13-16 on SpecRelation source/target handling), so 1.2 is still current as of the search — [OMG issues](https://issues.omg.org/issues/spec/ReqIF)
- Tooling: Eclipse RMF is the reference implementation (with an implementer forum doing cross-vendor interop tests); reqifsharp (.NET, open source); ReqEdit (commercial) — [Wikipedia: ReqIF](https://en.wikipedia.org/wiki/Requirements_Interchange_Format). Python `reqif` library (from the StrictDoc project) parses/unparses ReqIF into an object tree mirroring the XML — [PyPI reqif](https://pypi.org/project/reqif); StrictDoc exports ReqIF per its FAQ — [StrictDoc FAQ](https://strictdoc.readthedocs.io/en/latest/strictdoc_02_faq.html)
- Adoption: pioneered by automotive OEMs, mainly for early-phase requirements exchange between partners using different tools; lossless versus Word/Excel/PDF; described as industry-agnostic — [Wikipedia: ReqIF](https://en.wikipedia.org/wiki/Requirements_Interchange_Format)
- No Python or other ReqIF-to-JSON converter was found in search; a Python object tree can be serialized by hand — [PyPI reqif](https://pypi.org/project/reqif) (absence of evidence)

### Inferences
- ReqIF is an exchange/envelope format, not an authoring format; it is verbose XML and schema-flexible (user-defined SpecTypes), so two ReqIF files from different tools only interoperate if the type model is agreed.
- Rendering to other formats means going through a library (RMF, `reqif`, StrictDoc) rather than a standard transform; XHTML attributes make HTML rendering the easy case.

### Gaps
- Normative ReqIF 1.2 PDF not read; exact SpecType/SpecObject/Specification element names (e.g. SPEC-OBJECT-TYPE, SPEC-HIERARCHY) and cardinalities not verified from the spec.
- Vendor ReqIF support lists (DOORS, Polarion, Jama) not verified; Wikipedia gives only general adoption.
- No evidence found for any current-year (2026) adoption statistics.

## 2. ISO/IEC/IEEE 29148: required attributes and document structure

### Takeaway
29148:2018 (2nd edition, Nov 2018) prescribes the construct of well-formed textual requirements via characteristics, language criteria and attributes (clause 5.2.5 to 5.2.8), plus information items (StRS, SyRS, SRS, ConOps/OpsCon). It is not a schema: it does not mandate a serialization, and I could not retrieve its exact attribute list. The best accessible attribute catalogue is INCOSE's GtWR (49 attributes, 42 rules), which is a close sibling.

### Cited Findings
- Edition and scope: ISO/IEC/IEEE 29148, Second edition 2018-11, "Systems and software engineering — Life cycle processes — Requirements engineering"; provides details for the construct of well-formed textual requirements including characteristics and attributes, guidance for 15288/12207 processes, and identifies requirements-engineering information items and their content — [ISO 29148:2018 sample PDF](https://cdn.standards.iteh.ai/samples/72089/62bb2ea1ef8b4f33a80d984f826267c1/ISO-IEC-IEEE-29148-2018.pdf)
- TOC structure: 5.2.5 Characteristics of individual requirements; 5.2.6 Characteristics of a set of requirements; 5.2.7 Requirement language criteria; 5.2.8 Requirements attributes (examples, including requirement type); clause 9 holds content outlines (e.g. 9.5 system and 9.6 software specification items such as user characteristics, software system attributes) — [ISO 29148:2018 sample PDF](https://cdn.standards.iteh.ai/samples/72089/62bb2ea1ef8b4f33a80d984f826267c1/ISO-IEC-IEEE-29148-2018.pdf)
- The standard defines "attribute" per ISO 9000 as a permanent or assigned characteristic — [ISO 29148:2018 sample PDF](https://cdn.standards.iteh.ai/samples/72089/62bb2ea1ef8b4f33a80d984f826267c1/ISO-IEC-IEEE-29148-2018.pdf)
- Individual-requirement characteristics (INCOSE GtWR list shown in a 2024 arXiv paper, which says it is aligned with 29148): Necessary, Appropriate, Singular, Correct, Conforming, Unambiguous, Complete, Verifiable/Validatable (plus Feasible in the GtWR set of nine) — [Wheaton and Herber, arXiv 2401.16330](https://arxiv.org/pdf/2401.16330)
- A vendor summary lists eight of the nine named characteristics (Necessary, Complete, Singular, Unambiguous, Correct, Verifiable, Appropriate, Feasible) and says nine exist; it omits one (Conforming per the other source) — [Modern Requirements](https://www.modernrequirements.com/?p=32595) (secondary, internally inconsistent)
- Requirement-set characteristics (five): Complete, Consistent, Feasible, Comprehensible, Validatable — [Modern Requirements](https://www.modernrequirements.com/?p=32595); the arXiv paper's profile lists six set characteristics (adds Correct), noting it is its own profile — [arXiv 2401.16330](https://arxiv.org/pdf/2401.16330). Sources conflict; verify against the standard.
- Document family: BRS, OpsCon (Annex A, normative), StRS, SyRS, SRS — [Modern Requirements](https://www.modernrequirements.com/?p=32595) (secondary)
- Attributes: the INCOSE GtWR defines 49 attributes (A01 Rationale, A02 Trace to Parent, A03 Trace to Source, A04 States and Modes, A15 Unique Identifier, A16 Name, A18 Date Entered, A26 Stability/Volatility, A36 Risk of Implementation, A40 Type, A34 Priority, V&V attributes A09-A13, etc.) with an asterisk-marked minimum set (A02, A15, A36, A40 shown in the excerpt) — [arXiv 2401.16330](https://arxiv.org/pdf/2401.16330)
- 29148 templates and 42 INCOSE rules are cited as drivers for structured statements; the paper stresses that the "shall" statement is only one attribute of a well-managed requirement — [arXiv 2401.16330](https://arxiv.org/pdf/2401.16330)
- 29148 is not a regulatory standard and there is no certification against it — [Modern Requirements](https://www.modernrequirements.com/?p=32595) (secondary)

### Inferences
- A practical minimal attribute set consistent with these sources: unique ID, statement text (single "shall"), type, rationale, trace to parent/source, priority, status, verification method/V&V link, owner, version/date. This is my synthesis, not a quote from 29148.
- 29148 says nothing on file format, so any JSON/YAML/Markdown layout is conformant provided the attributes and characteristics are covered.

### Gaps
- Exact clause 5.2.8 attribute list and the exact wording of clause 5.2.5/5.2.6 not obtained (paywall; the previews found only show TOC). The nine-characteristic list above is corroborated only by the INCOSE-derived paper plus a vendor summary.
- Exact SRS/SyRS/StRS outlines (clause 9 sub-structure) not extracted.
- Did not verify whether the INCOSE GtWR minimum attribute set (asterisks) is complete in the excerpt.

## 3. OSLC Requirements Management, SysML requirements, and other standards

### Takeaway
OSLC RM 2.1 is an OASIS Standard (21 June 2021): a REST/Linked-Data API (RDF-based) for requirement tools, not a document format. SysML models requirements as model elements (v1: ID, name, text plus derive/refine/satisfy/verify; v2: requirement definitions with subject and constraint semantics). Both are enterprise/tool-integration oriented.

### Cited Findings
- OSLC RM Version 2.1 approved as OASIS Standard on 21 June 2021; three parts: prose spec, vocabulary (Turtle) and resource shape constraints (Turtle); builds on OSLC Core 3.0 — [OASIS announcement/search summary](https://www.oasis-open.org/?p=7442); [spec](https://docs.oasis-open.org/oslc-domains/oslc-rm/v2.1/cs01/part1-requirements-management-spec/oslc-rm-v2.1-cs01-part1-requirements-management-spec.html)
- Resource types: `oslc_rm:Requirement` ("what stakeholders need ... and what the system must do") and `oslc_rm:RequirementCollection` (grouping); relationship example `oslc_rm:elaboratedBy`; links are RDF triples — [OSLC RM spec editor's draft](https://oslc-op.github.io/oslc-specs/specs/rm/requirements-management-spec.html)
- Serializations: RDF/XML and XML required for servers; JSON optional (following OSLC Core JSON guidelines); Turtle and JSON-LD appear only as examples — [OSLC RM spec editor's draft](https://oslc-op.github.io/oslc-specs/specs/rm/requirements-management-spec.html)
- Conformance requires a ServiceProvider, creation factory, query (`oslc.where`, `oslc.select`, `oslc.properties`, `oslc.prefix`), delegated UI dialogs; partial update optional — [OSLC RM spec editor's draft](https://oslc-op.github.io/oslc-specs/specs/rm/requirements-management-spec.html)
- SysML v1 requirement: primary attributes ID, name, text; relationships derive, refine, satisfy, verify, trace (trace discouraged); rationale and type are tool/profile customizations; requirements tables are non-normative — [arXiv 2401.16330](https://arxiv.org/pdf/2401.16330)
- SysML v2: requirement definition is a constraint definition with stakeholder-facing metadata (text/doc, subject); requirement must have a subject; `satisfy` is a requirement usage binding a feature to the subject; definition vs usage distinction aids reuse; short names like `<'REQ-BRK-001'>` serve as IDs — [PTC Modeler docs](https://support.ptc.com/help/modeler/r10.3/en/Modeler/sysml2/requirements.html); [Ran Wei SysML v2 tutorial](https://wrwei.github.io/tutorials/sysml/SysMLv2_Module5_Requirements_EN.html) (third-party; not the OMG spec)

### Inferences
- OSLC's data model is graph-shaped (RDF); a repo-local requirement file could be mapped into JSON-LD with an `oslc_rm` context, but no tooling for doing that from flat files was found.

### Gaps
- OMG SysML v2 normative spec (and its release date/status in 2026) not consulted; verify keyword syntax there.
- OSLC RM vocabulary property list (dcterms and oslc_rm properties) not enumerated; adoption data (IBM ELM, Polarion, Jama support) not verified.

## 4. JSON/YAML schemas for requirements; practicality for small teams vs enterprise

### Takeaway
No widely adopted, standards-body JSON/YAML schema for requirements exists in what I found; the de facto options are tool-owned formats (Doorstop YAML or Markdown+frontmatter, ReqView JSON with published JSON Schemas, StrictDoc's own text markup, Sphinx-Needs RST). For a single repo, plain text-in-git tools win; ReqIF and OSLC suit multi-vendor enterprise exchange.

### Cited Findings
- Doorstop: one YAML file per item; fields active, derived, normative, level, header, reviewed (fingerprint), links (parent UID plus fingerprint), references/ref, text (Markdown); custom extended attributes allowed; alternative `markdown` item format with YAML frontmatter; selectable per document via `itemformat` in `.doorstop.yml`; YAML pitfall: `level: 1.10` parses as float so quote it — [Doorstop item reference](https://github.com/jacebrowning/doorstop/blob/develop/docs/reference/item.md)
- StrictDoc: own plain-text markup (not YAML), file-per-document; exports HTML, RST/Sphinx, ReqIF, PDF, Excel; shares no code with Doorstop — [StrictDoc FAQ](https://strictdoc.readthedocs.io/en/latest/strictdoc_02_faq.html)
- Sphinx-Needs: extends reStructuredText with requirement syntax, file-per-document — [StrictDoc FAQ](https://strictdoc.readthedocs.io/en/latest/strictdoc_02_faq.html) (secondhand description)
- ReqView: project data stored as human-readable JSON (single `.reqw` or folder with `project.json`, `documents/*.json`, `config/`), described by published JSON Schemas, validated on open (schema then unique-ID and link checks); attribute types int, bool, string, date (ISO 8601), real, enum, xhtml (mirrors ReqIF types); system attributes id, heading, text, discussion, history, level — [ReqView file data format](https://reqview-homepage.netlify.app/doc/file-data-format); [ReqView custom attributes](https://reqview-homepage.netlify.app/doc/custom-requirement-attributes) (vendor docs; ReqView is commercial)
- NIST OSCAL has JSON/YAML/XML schemas but is for security controls, not requirements — [NIST OSCAL reference](https://pages.nist.gov/OSCAL-Reference/models/v1.2.0/catalog/json-outline/) (appeared in search; I did not evaluate it as a requirements model)
- RTEMS documents using a requirements-as-code tooling approach in its engineering manual — [RTEMS tooling](https://docs.rtems.org/docs/6.2/eng/req/tooling.html) (snippet only; not read)

### Inferences
- For a one-repo CLI project: YAML or Markdown-with-frontmatter, one item per file or one file per feature, with ID, text, rationale, status, priority, trace links, verification link (spec/test path) maps cleanly onto 29148 attributes and the SysML satisfy/verify relations, and can export to ReqIF later via StrictDoc/`reqif` if exchange is ever needed.
- ReqIF, OSLC and SysML tooling carry licensing/infrastructure cost and are justified by multi-organization exchange, tool integration or MBSE, not by a single repo.
- ReqView's JSON Schemas are the closest thing to a published JSON requirements schema, but are product-specific.

### Gaps
- No evidence of a vendor-neutral JSON/YAML requirements standard; absence based on limited searching (about 15 calls), not exhaustive.
- Current maintenance status/activity of Doorstop, StrictDoc, Sphinx-Needs in 2026 not checked.
- Vendor docs for IBM DOORS, Polarion, Jama (ReqIF import/export, REST/OSLC) not retrieved.
