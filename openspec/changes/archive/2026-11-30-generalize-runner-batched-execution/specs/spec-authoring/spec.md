---
id: spec.authoring
kind: intent
statement: "WHEN the spec corpus is validated THE repository SHALL scope `openspec validate --strict` to the deployed specs while keeping active change deltas lint-clean under specodelic, so a change's specodelic half cannot fail corpus validation before archive strips it."
---

# spec-authoring validation scope

The dual-format mandate requires every active change delta to carry the
specodelic half (frontmatter, Constraints, Model, Properties tables), while
`openspec validate --strict` rejects any non-delta section inside an active
change — archive would strip those sections, so they cannot satisfy strict
delta validation. The corpus keeps both guarantees by scoping the strict
openspec validation to the deployed specs; active change deltas stay
lint-clean under `spk lint`, which enforces the dual-format grammar itself.
Surfaced by generalize-runner-batched-execution (eo0), the first spec change
since the dual-format migration.

## Constraints

| id | kind | expr | traces_to |
|----|------|------|-----------|
| C-corpus-dual | invariant | every `spec.md` under `openspec/specs/` and under active `openspec/changes/*/specs/` carries YAML frontmatter (`id: spec`, `kind: intent`, EARS statement) and the Constraints, Model, and Properties tables | [[spec.authoring]] |
| C-lint-clean | invariant | `spk lint` exits zero over the corpus, and the repo hook chain plus CI run it on every change to a spec file | [[spec.authoring]] |
| C-open-half-stable | invariant | migrating a file leaves its openspec requirement and scenario text textually identical (section-sync mirror and `ah check` stay green) | [[spec.authoring]] |
| C-adopters-unaffected | advisory | no espectacular product behavior requires dual format; plain openspec repos remain fully valid | [[spec.authoring]] |
| C-archive-rederive | invariant | when `openspec archive` merges new requirements into a deployed spec and strips its specodelic half, the half is re-derived — frontmatter copied from the archived delta, surviving constraint/property rows carried over from the pre-archive version, rows added for newly merged requirements — and the gates re-run | [[spec.authoring]] |
| C-validation-scope | invariant | `openspec validate --strict` runs over the deployed `openspec/specs/` tree only; active change deltas are validated without `--strict` and stay lint-clean under `spk lint`, because a change delta's specodelic half is not a delta section and archive strips it | [[spec.authoring]] |

## Model

### States

- `plain`
- `dual`
- `linted`

### Transitions

| id | from | to | guard |
|----|------|----|-------|
| t-migrate | plain | dual | [[spec.authoring.C-corpus-dual]] |
| t-lint | dual | linted | [[spec.authoring.C-lint-clean]] |
| t-stable | linted | linted | [[spec.authoring.C-open-half-stable]] |
| t-strip | linted | dual | [[spec.authoring.C-archive-rederive]] |
| t-validate | linted | linted | [[spec.authoring.C-validation-scope]] |

## Properties

| id | kind | derives_from | generator | predicate |
|----|------|--------------|-----------|-----------|
| P-corpus | unit | [[spec.authoring.C-corpus-dual]] | any `spec.md` under `openspec/` | the file parses as dual format: frontmatter plus all three tables present |
| P-lint | unit | [[spec.authoring.C-lint-clean]] | the full corpus after any edit to a spec file | `spk lint` exits zero |
| P-open-half | unit | [[spec.authoring.C-open-half-stable]] | the openspec half of a migrated file diffed against its pre-migration git blob | the diff is empty outside frontmatter and the three tables |
| P-adopter | unit | [[spec.authoring.C-adopters-unaffected]] | a plain openspec spec file with no frontmatter | `ah check` discovers scenarios and imposes no dual-format finding |
| P-rederive | unit | [[spec.authoring.C-archive-rederive]] | a deployed spec whose specodelic half was stripped by an archive that also merged new requirements | after re-derivation, constraint and property rows cover both pre-existing and newly merged requirements, and `spk lint` exits zero |
| P-validation-scope | unit | [[spec.authoring.C-validation-scope]] | an active change carrying a dual-format spec delta | `openspec validate --specs --strict` exits zero for the deployed specs while the corpus stays lint-clean under `spk lint` |

## Purpose

Make the entire spec corpus of this repository dual-format and machine-linted,
flipping this repo's own enforcement from opt-in to mandated while preserving
espectacular's opt-in promise to adopters, and keep corpus validation green
across a change's lifetime by scoping strict openspec validation to the
deployed specs.

## MODIFIED Requirements

### Requirement: Dual-Format Spec Corpus
The repository SHALL keep every spec file under `openspec/` in specodelic dual format, lint-clean under `spk lint`, with the mandate enforced by the repo hook chain and CI, SHALL re-derive the specodelic half after `openspec archive` merges new requirements into a deployed spec and strips it, and SHALL scope `openspec validate --strict` to the deployed specs so a change's specodelic half cannot fail corpus validation before archive strips it.

#### Scenario: Plain spec file rejected
- **GIVEN** a `spec.md` under `openspec/` carries no YAML frontmatter and no specodelic tables
- **WHEN** the repo hook chain or CI lints the corpus
- **THEN** `spk lint` emits a finding for the file
- **AND** the change cannot be committed
- **VERIFIES** [[spec.authoring.P-adopter]]

#### Scenario: Migration keeps the openspec half identical
- **GIVEN** a spec file is migrated to dual format
- **WHEN** its openspec requirement and scenario text is diffed against the pre-migration version
- **THEN** the diff shows no change outside the frontmatter and the Constraints, Model, and Properties tables
- **AND** `ah check` output is unchanged
- **VERIFIES** [[spec.authoring.P-open-half]]

#### Scenario: Archive strip is re-derived
- **GIVEN** `openspec archive` merged a delta's requirements into a deployed spec and stripped its specodelic half
- **WHEN** the contributor re-derives the half — frontmatter from the archived delta, surviving constraint and property rows from the pre-archive version, rows added for the newly merged requirements — and re-runs the gates
- **THEN** `spk lint` exits zero on the deployed spec again
- **AND** the constraints and properties cover both pre-existing and newly merged requirements
- **AND** the corpus-wide lint stays green
- **VERIFIES** [[spec.authoring.P-rederive]]

#### Scenario: Corpus parses as dual format
- **GIVEN** any non-archived `spec.md` under `openspec/`
- **WHEN** the corpus gate (`just spec-lint`) runs
- **THEN** every file parses as dual format: frontmatter plus Constraints, Model, and Properties tables present
- **VERIFIES** [[spec.authoring.P-corpus]]

#### Scenario: Corpus is lint clean
- **GIVEN** the full spec corpus after any edit to a spec file
- **WHEN** `spk lint` runs over the non-archived corpus
- **THEN** it exits zero with no findings
- **VERIFIES** [[spec.authoring.P-lint]]

#### Scenario: Strict validation spares active change deltas
- **GIVEN** an active change carries a dual-format spec delta whose specodelic half `openspec archive` will strip
- **WHEN** the corpus validation runs
- **THEN** `openspec validate --specs --strict` passes for the deployed specs
- **AND** the change delta is lint-clean under `spk lint` without failing strict delta validation
- **VERIFIES** [[spec.authoring.P-validation-scope]]

## Requirements

### Requirement: Dual-Format Spec Corpus
The repository SHALL keep every spec file under `openspec/` in specodelic dual format, lint-clean under `spk lint`, with the mandate enforced by the repo hook chain and CI, SHALL re-derive the specodelic half after `openspec archive` merges new requirements into a deployed spec and strips it, and SHALL scope `openspec validate --strict` to the deployed specs so a change's specodelic half cannot fail corpus validation before archive strips it.

#### Scenario: Plain spec file rejected
- **GIVEN** a `spec.md` under `openspec/` carries no YAML frontmatter and no specodelic tables
- **WHEN** the repo hook chain or CI lints the corpus
- **THEN** `spk lint` emits a finding for the file
- **AND** the change cannot be committed
- **VERIFIES** [[spec.authoring.P-adopter]]

#### Scenario: Migration keeps the openspec half identical
- **GIVEN** a spec file is migrated to dual format
- **WHEN** its openspec requirement and scenario text is diffed against the pre-migration version
- **THEN** the diff shows no change outside the frontmatter and the Constraints, Model, and Properties tables
- **AND** `ah check` output is unchanged
- **VERIFIES** [[spec.authoring.P-open-half]]

#### Scenario: Archive strip is re-derived
- **GIVEN** `openspec archive` merged a delta's requirements into a deployed spec and stripped its specodelic half
- **WHEN** the contributor re-derives the half — frontmatter from the archived delta, surviving constraint and property rows from the pre-archive version, rows added for the newly merged requirements — and re-runs the gates
- **THEN** `spk lint` exits zero on the deployed spec again
- **AND** the constraints and properties cover both pre-existing and newly merged requirements
- **AND** the corpus-wide lint stays green
- **VERIFIES** [[spec.authoring.P-rederive]]

#### Scenario: Corpus parses as dual format
- **GIVEN** any non-archived `spec.md` under `openspec/`
- **WHEN** the corpus gate (`just spec-lint`) runs
- **THEN** every file parses as dual format: frontmatter plus Constraints, Model, and Properties tables present
- **VERIFIES** [[spec.authoring.P-corpus]]

#### Scenario: Corpus is lint clean
- **GIVEN** the full spec corpus after any edit to a spec file
- **WHEN** `spk lint` runs over the non-archived corpus
- **THEN** it exits zero with no findings
- **VERIFIES** [[spec.authoring.P-lint]]

#### Scenario: Strict validation spares active change deltas
- **GIVEN** an active change carries a dual-format spec delta whose specodelic half `openspec archive` will strip
- **WHEN** the corpus validation runs
- **THEN** `openspec validate --specs --strict` passes for the deployed specs
- **AND** the change delta is lint-clean under `spk lint` without failing strict delta validation
- **VERIFIES** [[spec.authoring.P-validation-scope]]
