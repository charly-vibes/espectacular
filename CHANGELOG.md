# Changelog

All notable changes to `ah` are documented here.

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Versioning: [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [0.14.0] — 2026-12-29

### Added

- **`ah agents-doc`**: prints the static version-locked agent guide
  (trigger line + always-on rules + playbook pointers) per the fleet's
  agents-doc contract (genesis-ucv8) — `ddl agents sync` captures it into
  `.ddl/agents/ah.md` and re-homes the ah root block onto its `always`
  section.

## [0.13.0] — 2026-11-30

### Added

- **Config-driven batching beyond vitest** — any runner can batch now: a
  top-level `[batch.<name>]` table in `.espectacular/config.toml` declares
  the composition per runner (`selection` selection-flag prefix, `join` =
  `regex` | `repeat` | `positional`, `reporter` structured-output flag).
  Bindings whose flags are exactly `selection + token` batch into ONE
  composed invocation above the per-runner threshold (8); each contract's
  verdict is attributed from the invocation's structured output.
  Unconfigured runners never batch; vitest keeps its built-in default
  (`--testNamePattern=` / `regex` / `--reporter=json`) with zero config, and
  an explicit `[batch.vitest]` section overrides it.
- **Literal-join attribution by exact match** — `repeat` and `positional`
  tokens re-match the structured report by exact `fullName` equality, so a
  token cannot inherit a differently-named test's verdict; a repeat
  selection ending in whitespace composes as two argv elements per token
  (`--var`, value).
- **Batch config validation** — `batch.<name>.selection` must end at a
  token delimiter and an empty selection is positional-only; an empty
  `reporter` is rejected — all at config load, like other malformed config.

### Changed

- **`openspec validate --strict` scoped to deployed specs** — active change
  deltas keep the mandatory dual-format half without failing strict delta
  validation (`spec-authoring/p-open-half` contract now runs
  `openspec validate --specs --strict`); surfaced by the first spec change
  since the dual-format migration (generalize-runner-batched-execution).

### Fixed

- Staged contract `vitest-batches-without-batch-config` bound to a test
  filter matching zero tests; pointed at its actual covering e2e test.

## [0.12.5] — 2026-11-30

### Changed

- **genesis-vibes 0.15** — pin bumped from 0.13 (genesis-5sm.3 fork
  retirement + genesis-mqt/jxg.3 adoption). `ah init`'s lefthook wiring no
  longer carries a local fork of the stage-scan logic: the hand-rolled
  per-stage `ah check` scan is replaced by
  `genesis::git_hooks::lefthook::is_wired`, and marker splicing /
  per-stage-section idempotence stay in
  `genesis::git_hooks::lefthook::ensure_wired`. The `ah:managed` markers and
  the `ah-check` command entry remain espectacular config values. Envelope
  constructors gained a caller `envelope_version` argument (`ah` passes its
  own `CARGO_PKG_VERSION` for both version slots). Config and feedback
  writes now go through genesis 0.15's atomic fs writes
  (`extract_repository` gained `remote_key` handling).

### Added

- **Release artifacts carry the wild contract bundle** — the release
  workflow attaches a bundle of the repo's contract corpus
  (`scripts/make-contract-bundle.sh`) to GitHub releases (bd wild-39w).

## [0.12.4] — 2026-11-25

### Changed

- **genesis-vibes 0.14** — pin bumped from 0.13 (genesis-5sm.3 fork
  retirement). `ah init`'s lefthook wiring no longer carries a local
  fork of the stage-scan logic: the hand-rolled per-stage `ah check`
  scan is replaced by `genesis::git_hooks::lefthook::is_wired`, and
  marker splicing / per-stage-section idempotence stay in
  `genesis::git_hooks::lefthook::ensure_wired`. The `ah:managed`
  markers and the `ah-check` command entry remain espectacular config
  values. Envelope constructors gained a caller `envelope_version`
  argument (`ah` passes its own `CARGO_PKG_VERSION` for both version
  slots).

## [0.12.4] — 2026-11-25

### Changed

- **One `spk lint` spawn per linted root** — `ah lint` and `ah sync` invoked
  `spk lint <file>` once per dual-format spec, and every invocation rescans
  the corpus context, so a consumer corpus paid that scan N times. The
  bridge now invokes `spk lint <root>` once per linted directory root and
  partitions the envelope's issues by their per-issue `file` field. On a
  41-spec consumer corpus this turns a ~420s lint/sync pass into ~10–15s.
  `spk graph` stays per-file (it does not rescan the corpus).
- **Named degradation instead of lost findings** — a dir-mode envelope that
  fails as a whole (one unparseable spec) falls back to the per-file pass, so
  broken files get their advisory and good files keep their findings; an
  `spk` whose envelope carries no per-issue `file` attribution (older pins)
  emits one `spk-bridge-fallback` advisory and re-runs per file. Issues for
  files the walker did not surface are still reported by path, and envelope
  warnings about skipped non-spec files never become findings.

### Fixed

- **Release freshness** — the `0.12.3` entry was missing from this file
  while the tag existed; it is backfilled below.

## [0.12.3] — 2026-11-17

### Fixed

- **Runner-tail truncation** — result blocks from the truncated prefix stay
  in the findings tail, so the zero-tests guard no longer reports
  `no-tests-ran` for contracts whose tests actually ran in a multi-crate
  workspace (catherine-j17).

## [0.12.2] — 2026-11-15

### Changed

- **Module decomposition to meet the quality gate** — `src/check.rs` (3276
  lines) is now 21 focused modules (scope resolution, VERIFIES coverage,
  structural rules, stale-contract drift, selection, execution, batching,
  orchestration, report schema, ordering, contract discovery); `doctor`,
  `explain`, `batching`, `runner`, `quality`, `scenario`, `lint`, `bridge`,
  `sync`, `config`, `derive`, `openspec` and `archive` were split the same
  way. Hotspot functions delegate to named steps; no rule, guard, exit code
  or JSON field changed. `pretender check --mode gate` now exits 0 with no
  threshold or baseline changes.

### Fixed

- **openspec 1.x strict validation** — duplicate `TBD - created by
  archiving change ...` Purpose sections in the adapters, cli and explain
  specs were removed; `openspec validate --all --strict` passes 8/8.
  `just validate` and CI now pass `--no-interactive`.
- **CI installs testaruda** — `just ci`'s test step has required testaruda
  since the DDL test-runner standard; the pinned 0.5.9 install unbreaks the
  Test & Build job.

## [0.12.0] — 2026-10-14

### Added

- **Range-based contract selection for pre-push gating** —
  `ah check --run-tests --base <ref> [--head <ref>]` selects contract tests
  from a commit range instead of the worktree diff. `@{push}` covers exactly
  the commits being pushed; degenerate ranges never pass vacuously (empty
  diff or unresolvable ref runs every declared contract); `--head` without
  `--base` is a usage error. Layer-1 selection: capabilities with changed
  spec or contract files are selected, the rest skipped, with an escape
  hatch (`--all-tests`) reported in the JSON. Zero-overlap guards never
  deselect anything (conservative run-all, bypass reported).

### Fixed

- **Batched runner follows vitest 5's json-report-to-file notice (GH#46)** —
  vitest 5 routes `--reporter=json` to a file and only prints a
  `JSON report written to <path>` notice on stdout, which made stdout-only
  parsing return nothing and degraded every batch to per-binding fallback
  (tambor: 329/658 fallbacks, no batching win from 0.11.0). Attribution now
  follows the notice: relative paths resolve against the invocation cwd,
  the named file is parsed under the same parse cap. No new CLI flags —
  stdout-streaming runners (jest, vitest ≤4) are unaffected.
- **`ah init` no longer duplicates a user-authored `ah check` gate (GH#47)** —
  the managed-block injection now scans the target lefthook stage's section
  for an existing `ah check` invocation (per-stage, mirroring the `prek`
  guard) and skips wiring that stage. Stages without the user gate are
  still wired; the scan is per-stage so a pre-push-only gate cannot
  suppress the pre-commit wiring.
- **`ah report` applies the VERIFIES redirect like `ah check` (GH#34)** —
  scenarios reaching contracts through `VERIFIES` bullets were counted
  missing by `ah report` while `ah check` reported 0 findings on the same
  corpus. Report now attributes through the shared redirect (direct lookup
  stays the fast path and fallback). On the espectacular corpus: covered
  238 / missing 0.

### Internal

- `changed_files_from_git` migrated onto `genesis::git`
  (genesis-tpf.3 / espectacular-o77); CLI command handlers extracted into
  `cli/cmd_*` modules (m53 pretender hotspot cleanup); `src/init.rs` split
  into `init_hooks` + `init_contracts` + slim `run_init`; `run_report`
  split into named phases; `tests/check_cli.rs` split into focused modules
  (m53); dependabot dep bumps fix-forwarded.

## [0.11.0] — 2026-10-09

### Added

- **Batched contract test execution (GH#40)** — above a fixed threshold (8),
  pattern-scoped vitest bindings of one runner type share ONE
  `--reporter=json --testNamePattern=((?:p_a)|(?:p_b)|…)` invocation instead
  of one process per contract; each contract's verdict is attributed from the
  structured per-test output (every matched test passed → pass; any matched
  failure → `test-failing`; matched-nothing or skipped/todo → `no-tests-ran`,
  regardless of the batched exit code). Below the threshold, and for
  cargo/shell/pytest, behavior is unchanged. Tambor measured 658 spawns per
  push (~93% of the gate) — batching collapses the pattern-scoped mass to one
  invocation per runner type.
- **Named batch fallbacks** — an unparseable, oversized, errored, or
  timed-out batched invocation emits a warning-severity `batch-fallback`
  finding per affected scenario (non-gating) and re-runs every binding
  per-contract with exit-code verdicts, so degradation is never silent.
  New explain topic: `ah explain batch-fallback`.
- **JS-only-regex eligibility guard** — bindings whose patterns use
  lookaround or backreferences (non-compilable by the Rust attribution
  engine) are excluded from batching at eligibility time and keep
  per-binding spawns.

### Fixed

- **JSON envelopes: `ok` now agrees with the exit code for `report`,
  `sync --check`, and `lint`** — all three emitted `ok:true` before exiting
  nonzero (the same unclassifiable `(ok, exit_code)` drift class fixed for
  `check` in 0.9.x). Warning-only lint findings exit 0 and stay `ok:true`;
  error findings exit 1 with `ok:false`. (espectacular-yr9)
- **Runner pipe deadlock** — `execute_command_full` polled the child before
  draining the pipes, so any runner output beyond the ~64 KiB pipe buffer
  deadlocked until the timeout killed it. Output now drains on reader
  threads while the timeout loop polls; batched JSON (megabytes on large
  corpora) made this the expected case, not the exception.
- **`overlay-conflict` false positive** — the finding no longer fires when a
  selected change carries a byte-identical scenario (carry-along); only
  genuinely redefined bodies conflict. (espectacular-4u6)
- **check-output schema drift** — the kind enum was missing `no-tests-ran`
  (emitted since the zero-tests-ran guard) and `contract-stale` (since DDL
  4.2); JSON consumers rejected valid envelopes. Both added along with the
  new `batch-fallback` kind.

## [0.9.3] — 2026-10-08

### Fixed

- **Dual-format detection follows specodelic Revision 18** — `ah` hardcoded
  the legacy `id: spec` frontmatter marker as THE dual-format convention.
  Revision 18's parent-dir naming law (`linter.id_matches_file`) means
  deployed dual-format files now carry real ids (`auth.tokens`, not `spec`),
  which `ah sync` and the spk lint/trace bridges silently skipped — sync
  became a no-op on rev-18 trees and rekeys orphaned every derived contract.
  Detection is now "frontmatter with an `id:` line"; the id VALUE is spk's
  `id_matches_file` to enforce, never espectacular's. The
  `spk-frontmatter-mismatch` check narrows accordingly (fires only for
  `kind: intent` frontmatter with no id line).


## [0.9.2] — 2026-10-03

### Fixed

- **Bounded retry on `ETXTBSY` in the test-command spawn path** — executing a
  runner that was just written (write-then-exec under parallel load) could
  transiently fail with os error 26 (Text file busy); a short bounded retry
  resolves the race without masking real failures (`NotFound` still surfaces).

### Changed

- Runtime dependencies: `toml` 0.8 → 1.1.6+spec (contract/config parsing,
  no API changes), `clap` 4.6.4 → 4.6.7.

## [0.9.1] — 2026-10-03

### Fixed

- **`ah check` now reports `slug-collision` for deployed specs** — the gate
  collapsed base scenarios into a `(spec, id)` map before collision detection,
  so same-id/different-body scenario pairs never reached the finding (only
  `ah doctor` saw them). Detection now runs on the raw discovery list before
  the collapse; map semantics are unchanged downstream.

### Added

- **`scenario-scoped-tests` explain topic** — documented recommended pattern
  for scenario-scoped test entries: scope each `[[tests.*]]` entry to the
  single test that verifies the scenario (cargo substring filter, pytest
  node id/`-k`, vitest `-t`); for filter-less frameworks (Julia `Test`),
  dispatch on the scenario id inside the test file. Addresses GH#32 — the
  whole-file-include pattern re-runs the entire suite once per contract.

## [0.9.0] — 2026-10-02

### Added

- **`ah sync` — property-derived contracts** — derive scenario contracts from
  lint-clean specodelic Properties rows (`spk parse --json` IR). Refuses to
  derive from lint-dirty files; missing `spk` fails with `spk-unavailable`.
  Sync-owned fields (`id`, `description`, `archetype`, `falsifiability_class`,
  `derived_from`) are authoritative; human-owned fields (`tests`, `status`,
  `superseded_by`) are never overwritten. `ah sync --check` reports missing and
  stale contracts without writing (CI mode).
- **`contract-stale` structural finding** — a derived contract whose
  `derived_from` hash no longer matches its source Properties row (canonical
  sha256 over the parsed row); `ah sync` refreshes it.
- **VERIFIES coverage in the gate** — a scenario carrying
  `- **VERIFIES** [[spec.P-x]]` is covered by the property's derived contract
  when it exists; multi-link scenarios cover every linked contract. Unlinked
  scenarios keep today's rule (their own contract).
- **`no-tests-ran` execution finding** — a runner whose output reports zero
  passing tests (`cargo`'s `0 passed; N filtered out`) fails the gate instead
  of passing vacuously.
- **Advisory trace checks in `ah lint`** — `verifies-dangling`,
  `scenario-unlinked`, and `property-untraced` report the VERIFIES coverage
  convention's gaps without affecting the exit code.
- **`spk graph` relay in `ah lint`** — specodelic graph typing violations and
  dangling references relay as `spk.graph.*` warnings; silent-degrade on
  invocation failure.
- **`spk-frontmatter-mismatch` lint finding** — a `kind: intent` file the
  dual-format bridge would skip silently is named with its expected frontmatter
  id.
- **Four new `ah explain` topics** — `contract-stale`, `run_ah_sync`,
  `spk-frontmatter-mismatch`, `verifies-dangling` (plus `scenario-unlinked`,
  `property-untraced`); topic count 42 → 48.

### Changed

- **genesis-vibes 0.11.1** — pin bumped from 0.11.
- **specodelic 0.4.0** — pinned (Rev 7 kinds, tiered `single_root_reachable`,
  interface-shaped graph dangling messages); CI installs from crates.io.
- **Full corpus on property-derived contracts** — all 60 specodelic Properties
  rows across 8 capabilities are VERIFIES-linked to covering scenarios with
  sync-derived, committed `p-*` contracts; CI runs `spk graph` and
  `ah sync --check` beside the spec corpus mandate.

### Fixed

- **`ah feedback` in non-Rust git repos** — a missing `Cargo.toml` no longer
  hard-fails; the tool degrades to the default target repo (GH#28.3).
- **`ah check` on a missing specs directory** — degrades to a clean zero-
  finding result with named IO errors instead of a bare ENOENT (GH#28.2).
- **`ah init` false unanchorable-stage error** — hook-marker comments
  mentioning a stage name no longer abort init (genesis-side fix, GH#28.1,
  pinned by an e2e test plus the lefthook marker glue fix).

### Infrastructure

- **Governance** — derived contracts are committed artifacts refreshed by sync
  (lockfile-like); the repo rule "don't commit `.espectacular/` state" names
  the contract carve-out explicitly.

## [0.8.0] — 2026-10-01

### Added

- **`falsifiability_class` contract field** — scenario contracts may declare
  `falsifiability_class = "safety"` or `"liveness"` (optional, absent by
  default; contracts without it validate exactly as before). Liveness claims
  are only falsifiable under bounded execution: a liveness-tagged contract
  whose test entries all omit `timeout_seconds` emits a
  `missing-liveness-timeout` **warning** suggesting an explicit timeout —
  warnings do not fail the gate.
- **`invalid-falsifiability-class` structural finding** — an invalid value
  fails the gate and blocks the scenario's declared tests from running.
- **`severity` field on findings** — gate-level severity (`"error"` for
  structural/execution findings, `"warning"` for non-gating findings);
  external custom-runner findings that omit it default to `"error"`.
- **`ah doctor` falsifiability nudge** — session suggestion (advisory, never
  fails the doctor run) to tag contracts whose scenario text contains
  "eventually" — the classic liveness marker.
- **`ah lint` malformed-spec finding** — a spec file that cannot be parsed
  emits an error-severity lint finding instead of aborting the walk.
- **Mutation ownership doctor check** — raw mutator commands
  (cargo-mutants, mutmut, stryker, pit) in `quality.mutation.command` are
  flagged as `mutation-ownership`: pretender owns mutation execution and
  scoring; the supported wiring is
  `command = ["pretender", "mutation", "--format", "json"]`.
- **Contract schema** — `falsifiability_class` added to
  `schemas/scenario-contract.schema.json`; 7 new gate spec scenarios carry
  repo-local proof contracts wired to their unit/CLI tests.

### Changed

- **Specodelic dual-format spec corpus** — all 9 deployed specs migrated to
  specodelic dual format (YAML frontmatter intent + fixed-schema tables),
  constraint `traces_to` wiring wired corpus-wide, and specodelic gates
  (`spk lint`) added to repo tooling and CI.

### Fixed

- **CI** — tap/scoop update steps now skip cleanly when `TAP_GITHUB_TOKEN`
  is absent (secrets context is unavailable in step-level `if`); specodelic
  is installed from git in both CI jobs.
- **Contract** — `cli/enable-already-active-capability-is-a-no-op` shell
  entry repointed at the surviving test; the stale `_is_noop` filter matched
  0 tests and emitted a `no-tests-ran` finding on every `--run-tests` run
  (espectacular-65d).

## [0.7.0] — 2026-09-30

### Added

- **`ah lint` — spec-quality linter** — finding registry and walker over
  `.espectacular/` contracts with mirror dedupe, routed as a CLI subcommand:
  - **Scenario-flow checks** — vague-qualifier, imperative-step,
    conjunctive-bloat (`[lint] max_and_steps`, default 5),
    missing-negative-scenario
  - **Spec-shape checks** — missing-non-goals, unresolved-ambiguity,
    entangled-spec
  - **CLI flags** — `--changes`, `--check` scoping and exit-code helper
  - **Dual-format bridge** — relays `spk.<rule_id>` findings (advisory-only)
  - **Doctor/explain integration** — lint session suggestion plus lint-kind
    explain topics
  - Deployed `lint` spec (9 requirements) via the archived
    `add-spec-quality-checks` change

### Fixed

- **Mutation gate runnable by default** — `doctor --enable mutation` writes
  command `["{}"]` (was the unspawnable default `[""]`) and the mutation
  engine substitutes the `{}` placeholder in the program position too, so the
  gate runs end-to-end without a custom runner (espectacular-mu5).
- **Fixture version literals** — test fixture `tool_version` literals derive
  from `CARGO_PKG_VERSION` instead of hardcoded strings that only break when
  the crate version changes (espectacular-n8o).

## [0.6.0] — 2026-09-29

### Added

- **Pre-push gating** — `ah init` now wires `ah check` into the lefthook
  `pre-push` stage in addition to `pre-commit`, so spec-test correspondence
  gates pushes too.
- **`hook-wired` doctor diagnostic** — stage-scoped check (via
  `genesis::git_hooks::lefthook::is_wired`): emits an Error when the
  lefthook `pre-commit` stage does not run `ah check`, and when the
  `pre-push` stage does not run it. A detected-but-unwired hook is
  decorative.

### Changed

- **genesis v0.8.1** — dependency bump (0.6 → 0.8.1, suite-wide round).
- **Hook detection delegated to `genesis::git_hooks`** — the local
  `HookFramework`/`detect_hook_framework` parallel types are deleted;
  `git_hooks::framework()` is the canonical detector. Behavior changes:
  - prek is now detected via `prek.toml` (was `.prek`/`prek.yml`)
  - Husky repos are detected via hook-file sigils; `ah init` reports a
    manual-wiring concern instead of erroring, and `ah doctor` no longer
    flags them as an unsupported framework
  - `resolve_hooks_dir` honors `core.hooksPath` (previously ignored)

---

## [0.5.0] — 2026-08-05

### Added

- **Suite-trio quality signals** — `quality-composability` (vampiro),
  `quality-cost` (crua), `quality-boundary-coverage` (livin) finding kinds
  with `[quality.*]` config blocks. Each tool emits a custom-runner JSON
  envelope; findings are informational only.
- **Config path traversal validation** — `paths.specs` and `paths.changes`
  now reject absolute (`/`) or `..`-containing paths.

### Changed

- **genesis v0.6.0** — adopt breaking envelope API: `cli_version` is now
  caller-supplied (`env!("CARGO_PKG_VERSION")`) in all `Envelope::success`
  and `Envelope::error` calls.
- **Remove local doctor types** — `DoctorReport`, `DoctorDiagnostic`,
  `DoctorRecommendation` replaced with `genesis::doctor` equivalents.
  JSON output now routes through `genesis::envelope::Envelope`. Domain-
  specific `CapabilitySuggestion` retained for framework recommendations.

### Fixed

- `ah --help` now shows descriptions for all subcommands (was blank for
  check, doctor, init, report, archive, type, explain, upgrade, scenario).
- `ah init` stubs use `CARGO_PKG_VERSION` instead of hardcoded `"0.1.0"`.
- README no longer falsely claims an `espectacular` binary.
- README commands table now includes `ah check --run-tests`, `ah report`,
  `ah feedback`, `ah completions`.
- AGENTS.md version string updated from 0.3.0 to 0.4.0.
- 3 pre-existing clippy warnings removed (unused imports).
- 9 bugs from previous session: zero_tests_ran false-positive, report
  archetype attribution + failing counts, configured specs root,
  quality_findings schema, process group timeout, README/docs JSON
  envelope, doctor --enable mutation writes, `{}` placeholder substitution
  in mutation runner.

---

## [0.4.0] — 2026-07-31

### Added

- `ah doctor --json` — emit structured recommendation findings
- `ah report` — display a conformance coverage matrix
- genesis v0.4.0 modules: doctor, feedback, cli, status, scaffold
- Behavioral guardrails in AGENTS.md

### Changed

- `ah doctor` output now routes through `genesis::envelope`

---

## [0.3.0] — 2026-07-21

### Added

- `ah check --run-tests` — explicit flag to execute contract tests. Without this
  flag, `ah check` runs fast static analysis only (spec/contract correspondence).
- `just validate` recipe across all 13 charly OpenSpec projects — one-command
  spec-test correspondence gate via `ah check`.
- `docs/src/agent-workflow.md` — replicable agent workflow pattern for `ah check`
  as a specification gate.
- `docs/src/audit-spec-validation-patterns.md` — audit of agent spec-validation
  patterns from April–July 2026.

### Changed

- `ah check` now defaults to fast static analysis. Use `--run-tests` to execute
  contract tests. Previous behavior ran all contract tests unconditionally.

---

## [0.2.2] — 2026-07-16

### Fixed

- `ah check` without `--json` now outputs human-readable diagnostics instead of
  raw JSON, matching `ah doctor` behavior. The `--json` flag continues to emit
  machine-readable JSON for CI/scripting use.

---

## [0.2.0] — 2026-07-08

### Added

- `ah doctor --json` — emit structured recommendation findings (`kind=recommendation`, `playbook_command`, `apply_command`) instead of text lines.
- `ah report` — display a conformance coverage matrix across all deployed specs and archetypes.
- `ah report --json` — emit the coverage matrix as machine-readable JSON.

### Changed

- `ah check` now reports 0 structural findings on a clean project (all contracts wired).

### Fixed

- `diagnose-correspondence-wiring` contract test filter changed from `ah_doctor_` (matched 0 tests) to `doctor_` (matches all 11 doctor integration tests).
- All 61 remaining stub contracts wired with test entries across adapters, gate, and explain specs.

---

## [0.1.0] — 2026-06-17

Initial stable release. Covers two deployed change proposals:
`add-spec-assertions` and `add-quality-measurement-and-adapters`.

### Added

#### Core gate (`add-spec-assertions`)

- `ah check` — validate deployed specs and run all declared tests; emits stable JSON to stdout.
- `ah check --changes <id>` — validate with one or more staged change overlays.
- `ah init` — create or refresh `.espectacular/` directory, config, AGENTS.md managed block, and pre-commit hook integration (lefthook, prek).
- `ah doctor` — diagnose config, path, hook, collision, orphan, archetype, and managed-block issues.
- `ah scenario new` — append a new scenario to a staged change spec and create its TOML contract stub.
- `ah scenario supersede` — stage a supersession update for an existing deployed contract.
- `ah archive <change>` — promote staged change contracts into deployed `.espectacular/` paths.
- `ah upgrade` — detect and repair `tool_version` drift in `.espectacular/config.toml`.
- `ah type` / `ah type <code>` — list or describe built-in archetypes (PF, SA, BP, CE, NR).
- Versioned, append-only archetype catalog embedded in the binary.
- Stable JSON output schema at `schemas/check-output.schema.json`.
- Scenario contract TOML schema at `schemas/scenario-contract.schema.json`.
- Config TOML schema at `schemas/config.schema.json`.

#### Language adapters and quality signals (`add-quality-measurement-and-adapters`)

- **Language adapter dispatch** — `ah check` auto-detects and routes test execution through the correct adapter based on config and project manifest:
  - Python: pytest (via `pyproject.toml`, `pytest.ini`, `setup.cfg`, environment import, or explicit config)
  - Rust: cargo test (via `Cargo.toml` or explicit config)
  - TypeScript: vitest (via `package.json` dependency or explicit config)
  - Custom: arbitrary runner via JSON envelope protocol (see below)
- **Custom runner protocol** — configure any test runner under `[runners.custom.<name>]`; the runner must emit a JSON envelope (`exit_code`, `passed`, `findings[]`) on stdout. Schema at `schemas/custom-runner.schema.json`.
- **`ah explain <topic>`** — print playbook guidance for any finding kind or suggested action; supports `--json` and `--list`.
- **`ah doctor --enable <adapter>`** — detect adapter readiness and write the corresponding runner or quality config block into `.espectacular/config.toml`.
- **Quality signals** (opt-in, emitted as `quality-*` findings when checks pass):
  - `quality-mutation` — mutation kill rate measured against a configured threshold.
  - `quality-property` — property-based test suite present and passing.
  - `quality-snapshot` — snapshot test suite present and passing.
- **`ah signals`** — read `.dont/events/*.json` and emit drift signal JSON for integration with the `dont` evidence layer.
- All findings now carry `suggested_action` and `playbook_command` fields for agent-consumable remediation.
- `summary.counts_by_kind` added to `ah check` JSON output.

### Finding kinds

| Kind | Category |
| --- | --- |
| `no-toml` | structural |
| `orphan-toml` | structural |
| `slug-collision` | structural |
| `id-mismatch` | structural |
| `no-tests-declared` | structural |
| `missing-runner` | structural |
| `malformed-contract` | structural |
| `missing-replacement` | structural |
| `overlay-conflict` | structural |
| `test-failing` | execution |
| `quality-mutation` | quality |
| `quality-property` | quality |
| `quality-snapshot` | quality |

---

[0.9.2]: https://github.com/charly-vibes/espectacular/compare/v0.9.1...v0.9.2
[0.9.1]: https://github.com/charly-vibes/espectacular/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/charly-vibes/espectacular/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/charly-vibes/espectacular/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/charly-vibes/espectacular/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/charly-vibes/espectacular/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/charly-vibes/espectacular/releases/tag/v0.5.0
[0.4.0]: https://github.com/charly-vibes/espectacular/releases/tag/v0.4.0
[0.3.0]: https://github.com/charly-vibes/espectacular/releases/tag/v0.3.0
[0.2.2]: https://github.com/charly-vibes/espectacular/releases/tag/v0.2.2
[0.2.0]: https://github.com/charly-vibes/espectacular/releases/tag/v0.2.0
[0.1.0]: https://github.com/charly-vibes/espectacular/releases/tag/v0.1.0
