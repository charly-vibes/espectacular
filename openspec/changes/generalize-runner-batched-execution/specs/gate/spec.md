---
id: gate
kind: intent
statement: "WHEN a runner type declares batch composition in `.espectacular/config.toml` and its contracts declare more single-selection-token bindings than the batching threshold THE gate SHALL execute those bindings as one invocation composed from the declared selection flag, join style, and structured-reporter flag, and SHALL derive each binding's execution verdict from that invocation's structured per-test output."
---

# generalize runner-batched execution

Batching today is vitest-only by construction: eligibility admits exactly
`--testNamePattern=<regex>` bindings and composition hardcodes the vitest
runner lookup, `--reporter=json`, and a regex-OR join. This change makes both
config-driven: a `runners.batch.<name>` section in `.espectacular/config.toml`
declares, per runner, the selection-flag prefix whose bindings are batchable,
the join style that composes the tokens into one invocation, and the flag
that turns on a structured reporter. The jest-compatible report schema
(`fullName` + `status` per test) becomes the documented structured-output
contract; attribution reuses its existing parse-and-rematch unchanged. Vitest
batching keeps working byte-identically for repos without the new section
via a built-in default, so no existing corpus changes behavior.

## Constraints

| id | kind | expr | traces_to |
|----|------|------|-----------|
| C-batch-configured | invariant | batch composition is carried per runner in `.espectacular/config.toml` under `runners.batch.<name>` (selection-flag prefix, join style, structured-reporter flag); runners without batch composition configured — except vitest's built-in default — never batch; an explicit `runners.batch.vitest` section overrides the built-in default; the join style composes selection tokens into one invocation by regex alternation, repeated flag, or positional arguments | [[gate]] |
| C-batch-threshold | invariant | bindings of one runner type with batch composition configured (or vitest's built-in default) whose flags are a single selection token under that runner's rule batch into a single composed invocation when their count exceeds the fixed threshold (8), and never batch at or below it | [[gate]] |
| C-batch-attribution | invariant | a batched contract passes only when every structured-output test matched by its selection token reports passed; any matched test failed or skipped/todo emits a test-failing or no-tests-ran verdict for that contract | [[gate]] |
| C-batch-matched-zero | invariant | a batched contract whose selection token matches no test in the structured output emits no-tests-ran regardless of the batched invocation exit code | [[gate]] |
| C-batch-fallback | invariant | an unparseable, errored, or timed-out batched invocation emits a named fallback signal and re-runs its bindings per-contract with exit-code verdicts | [[gate]] |
| C-batch-timeout | invariant | the batched invocation runs under the maximum timeout_seconds across its batched entries and reports timed_out on expiry before falling back | [[gate]] |
| C-unbatched-unchanged | invariant | runner types without batch composition configured, bindings whose flags are not a single selection token under their runner's eligibility rule (including JS-only regex constructs for regex-join runners), and sets at or below the threshold keep per-binding exit-code execution byte-identical | [[gate]] |

## Model

### States
- validating
- executing
- attributed
- reported

### Transitions

| id | from | to | guard |
|----|------|----|-------|
| t-load | validating | executing | [[gate.C-batch-configured]] ([[gate.C-unbatched-unchanged]] keeps unconfigured runners per-binding) |
| t-attribute | executing | attributed | batched or per-binding invocations produce per-binding results | [[gate.C-batch-attribution]] |
| t-report | attributed | reported | verdicts emit findings and matched-zero emits no-tests-ran | [[gate.C-batch-matched-zero]] |

## Properties

| id | kind | derives_from | generator | predicate |
|----|------|--------------|-----------|-----------|
| P-batch-configured | unit | [[gate.C-batch-configured]] | a corpus with more than 8 bindings for a non-vitest runner carrying `runners.batch` config | exactly one invocation executes for that runner composed per its declared selection flag, join style, and reporter flag; a corpus with no `runners.batch` section still batches vitest via the built-in default, an explicit `runners.batch.vitest` section overrides that default, and unconfigured runners never batch |
| P-batch-count | unit | [[gate.C-batch-threshold]] | a corpus with more than 8 bindings sharing one runner with batch composition configured | exactly one runner invocation executes for that runner type; a corpus with 8 or fewer keeps per-binding spawns |
| P-attribution | unit | [[gate.C-batch-attribution]] | a batched contract whose selection token matches two tests where one fails | that contract emits test-failing while contracts whose matched tests all pass succeed |
| P-zero | unit | [[gate.C-batch-matched-zero]] | a batched invocation whose structured output contains no test matched by one contract's selection token | that contract emits no-tests-ran while the invocation's exit code does not cover it |
| P-fallback | unit | [[gate.C-batch-fallback]] | a batched invocation whose structured output is truncated | a named fallback signal is emitted and every affected binding re-runs per-contract |
| P-timeout | unit | [[gate.C-batch-timeout]] | batched entries declaring timeouts of 10 and 30 seconds | the invocation runs under a 30-second bound and a hang reports timed_out before fallback |
| P-unchanged | unit | [[gate.C-unbatched-unchanged]] | a corpus of cargo and shell bindings with no batch composition configured | check output is byte-identical to pre-change behavior |

## Purpose

Reach the batching speedup on non-vitest corpora — measured (bogart,
2026-12-29) at one JVM startup per contract, 1.66s floor per 3-assertion var,
~33 min on a 892-command `--all-tests` path — while keeping every
per-contract falsification property (matched-zero, timeout, per-binding
attribution, conservative fallback) exactly as strong as before, and keeping
unconfigured runners byte-identical.

## MODIFIED Requirements

### Requirement: Test Runner Execution
The system SHALL run every declared test binding and derive each binding's execution verdict from its command's exit code, or, when eligible bindings of one runner with batch composition configured are batched into a single invocation, from that invocation's structured per-test output.

#### Scenario: Run configured unit test
- **GIVEN** `.espectacular/config.toml` maps `unit` to `["uv", "run", "pytest"]`
- **AND** a scenario contract declares `[[tests.unit]]` with `flags = "tests/test_parser.py::test_empty_input"`
- **WHEN** a user runs `ah check`
- **THEN** the command executes argv `["uv", "run", "pytest", "tests/test_parser.py::test_empty_input"]` without a shell from the repository root
- **AND** records the command exit code in JSON output
- **VERIFIES** [[gate.P-execution]]

#### Scenario: Run shell test
- **GIVEN** a scenario contract declares `[[tests.shell]]` with `command = "ah --version | grep -q 'ah '"`
- **WHEN** a user runs `ah check`
- **THEN** the command executes the shell command through `/bin/sh -c` from the repository root
- **AND** records the command exit code in JSON output
- **VERIFIES** [[gate.P-execution]]

#### Scenario: Enforce test timeout
- **GIVEN** a declared test command runs longer than its configured timeout
- **WHEN** a user runs `ah check`
- **THEN** the command stops the test command
- **AND** emits a `test-failing` execution finding with `timed_out = true`
- **AND** exits non-zero
- **VERIFIES** [[gate.P-execution]]

#### Scenario: Capture bounded output tails
- **GIVEN** a declared test command writes more than 8 KiB to stdout and stderr
- **WHEN** `ah check` emits JSON output
- **THEN** the execution finding includes only the final 8 KiB of stdout
- **AND** includes only the final 8 KiB of stderr
- **VERIFIES** [[gate.P-execution]]

#### Scenario: Missing runner fails structurally
- **GIVEN** a scenario contract declares `[[tests.integration]]`
- **AND** `.espectacular/config.toml` does not define `runners.integration`
- **WHEN** a user runs `ah check`
- **THEN** the command emits a `missing-runner` structural finding
- **AND** exits non-zero
- **VERIFIES** [[gate.P-execution]]

#### Scenario: Invalid TOML syntax fails structurally
- **GIVEN** a scenario contract file contains invalid TOML syntax
- **WHEN** a user runs `ah check`
- **THEN** the command emits a `malformed-contract` structural finding
- **AND** exits non-zero
- **VERIFIES** [[gate.P-execution]]

#### Scenario: Malformed test entry fails structurally
- **GIVEN** a non-shell test entry omits `flags`
- **WHEN** a user runs `ah check`
- **THEN** the command emits a `malformed-contract` structural finding
- **AND** exits non-zero
- **VERIFIES** [[gate.P-execution]]

#### Scenario: Non-zero declared test fails check
- **GIVEN** a declared test command exits non-zero
- **WHEN** a user runs `ah check`
- **THEN** the command emits a `test-failing` execution finding
- **AND** exits non-zero
- **VERIFIES** [[gate.P-execution]]

#### Scenario: Batch eligible bindings into one invocation
- **GIVEN** more than 8 contracts declare bindings for one runner type with batch composition configured and single-selection-token flags
- **WHEN** a user runs `ah check --run-tests`
- **THEN** exactly one runner invocation executes for that runner type composed from its declared selection flag, join style, and structured-reporter flag
- **VERIFIES** [[gate.P-batch-count]]

#### Scenario: Configured non-vitest runner batches
- **GIVEN** `.espectacular/config.toml` declares `runners.batch` composition (selection flag, join style, structured-reporter flag) for a non-vitest runner
- **AND** more than 8 contracts declare single-selection-token bindings for that runner
- **WHEN** a user runs `ah check --run-tests`
- **THEN** exactly one invocation executes for that runner type with the declared reporter
- **AND** each contract's verdict derives from the structured per-test output
- **VERIFIES** [[gate.P-batch-configured]]

#### Scenario: Vitest batches without batch config
- **GIVEN** more than 8 contracts declare `--testNamePattern` bindings for vitest
- **AND** `.espectacular/config.toml` declares no `runners.batch` section
- **WHEN** a user runs `ah check --run-tests`
- **THEN** vitest batches exactly as before this change via its built-in default composition
- **VERIFIES** [[gate.P-batch-configured]]

#### Scenario: Explicit vitest batch config overrides the built-in default
- **GIVEN** `.espectacular/config.toml` declares `runners.batch.vitest` with a composition different from the built-in default
- **AND** more contracts than the threshold declare single-selection-token bindings for vitest
- **WHEN** a user runs `ah check --run-tests`
- **THEN** vitest composes its batched invocation from the explicit section, not the built-in default
- **VERIFIES** [[gate.P-batch-configured]]

#### Scenario: Attribute batched contract from structured output
- **GIVEN** a batched contract whose selection token matches two tests where one fails
- **WHEN** a user runs `ah check --run-tests`
- **THEN** that contract emits a `test-failing` execution finding
- **AND** contracts whose matched tests all passed succeed
- **VERIFIES** [[gate.P-attribution]]

#### Scenario: Matched-zero batched contract still fails
- **GIVEN** a batched invocation whose structured output contains no test matched by one contract's selection token
- **WHEN** a user runs `ah check --run-tests`
- **THEN** that contract emits a `no-tests-ran` execution finding
- **AND** the batched invocation's exit code does not cover it
- **VERIFIES** [[gate.P-zero]]

#### Scenario: Batch fallback re-runs per binding
- **GIVEN** a batched invocation whose structured output is truncated and unparseable
- **WHEN** a user runs `ah check --run-tests`
- **THEN** a named fallback signal is emitted in JSON output
- **AND** every affected binding re-runs per-contract with exit-code verdicts
- **VERIFIES** [[gate.P-fallback]]

#### Scenario: Batched timeout bound
- **GIVEN** batched entries declare timeouts of 10 and 30 seconds
- **WHEN** the batched invocation hangs beyond 30 seconds
- **THEN** the invocation stops with `timed_out = true`
- **AND** every affected binding re-runs per-contract with exit-code verdicts
- **VERIFIES** [[gate.P-timeout]]

#### Scenario: Unbatched runners unchanged
- **GIVEN** a corpus of cargo and shell bindings where no batch composition is configured for either runner
- **WHEN** a user runs `ah check --run-tests`
- **THEN** each binding spawns per-contract with exit-code verdicts
- **AND** the check output is byte-identical to pre-change behavior
- **VERIFIES** [[gate.P-unchanged]]

## Requirements

### Requirement: Test Runner Execution
The system SHALL run every declared test binding and derive each binding's execution verdict from its command's exit code, or, when eligible bindings of one runner with batch composition configured are batched into a single invocation, from that invocation's structured per-test output.

#### Scenario: Run configured unit test
- **GIVEN** `.espectacular/config.toml` maps `unit` to `["uv", "run", "pytest"]`
- **AND** a scenario contract declares `[[tests.unit]]` with `flags = "tests/test_parser.py::test_empty_input"`
- **WHEN** a user runs `ah check`
- **THEN** the command executes argv `["uv", "run", "pytest", "tests/test_parser.py::test_empty_input"]` without a shell from the repository root
- **AND** records the command exit code in JSON output
- **VERIFIES** [[gate.P-execution]]

#### Scenario: Run shell test
- **GIVEN** a scenario contract declares `[[tests.shell]]` with `command = "ah --version | grep -q 'ah '"`
- **WHEN** a user runs `ah check`
- **THEN** the command executes the shell command through `/bin/sh -c` from the repository root
- **AND** records the command exit code in JSON output
- **VERIFIES** [[gate.P-execution]]

#### Scenario: Enforce test timeout
- **GIVEN** a declared test command runs longer than its configured timeout
- **WHEN** a user runs `ah check`
- **THEN** the command stops the test command
- **AND** emits a `test-failing` execution finding with `timed_out = true`
- **AND** exits non-zero
- **VERIFIES** [[gate.P-execution]]

#### Scenario: Capture bounded output tails
- **GIVEN** a declared test command writes more than 8 KiB to stdout and stderr
- **WHEN** `ah check` emits JSON output
- **THEN** the execution finding includes only the final 8 KiB of stdout
- **AND** includes only the final 8 KiB of stderr
- **VERIFIES** [[gate.P-execution]]

#### Scenario: Missing runner fails structurally
- **GIVEN** a scenario contract declares `[[tests.integration]]`
- **AND** `.espectacular/config.toml` does not define `runners.integration`
- **WHEN** a user runs `ah check`
- **THEN** the command emits a `missing-runner` structural finding
- **AND** exits non-zero
- **VERIFIES** [[gate.P-execution]]

#### Scenario: Invalid TOML syntax fails structurally
- **GIVEN** a scenario contract file contains invalid TOML syntax
- **WHEN** a user runs `ah check`
- **THEN** the command emits a `malformed-contract` structural finding
- **AND** exits non-zero
- **VERIFIES** [[gate.P-execution]]

#### Scenario: Malformed test entry fails structurally
- **GIVEN** a non-shell test entry omits `flags`
- **WHEN** a user runs `ah check`
- **THEN** the command emits a `malformed-contract` structural finding
- **AND** exits non-zero
- **VERIFIES** [[gate.P-execution]]

#### Scenario: Non-zero declared test fails check
- **GIVEN** a declared test command exits non-zero
- **WHEN** a user runs `ah check`
- **THEN** the command emits a `test-failing` execution finding
- **AND** exits non-zero
- **VERIFIES** [[gate.P-execution]]

#### Scenario: Batch eligible bindings into one invocation
- **GIVEN** more than 8 contracts declare bindings for one runner type with batch composition configured and single-selection-token flags
- **WHEN** a user runs `ah check --run-tests`
- **THEN** exactly one runner invocation executes for that runner type composed from its declared selection flag, join style, and structured-reporter flag
- **VERIFIES** [[gate.P-batch-count]]

#### Scenario: Configured non-vitest runner batches
- **GIVEN** `.espectacular/config.toml` declares `runners.batch` composition (selection flag, join style, structured-reporter flag) for a non-vitest runner
- **AND** more than 8 contracts declare single-selection-token bindings for that runner
- **WHEN** a user runs `ah check --run-tests`
- **THEN** exactly one invocation executes for that runner type with the declared reporter
- **AND** each contract's verdict derives from the structured per-test output
- **VERIFIES** [[gate.P-batch-configured]]

#### Scenario: Vitest batches without batch config
- **GIVEN** more than 8 contracts declare `--testNamePattern` bindings for vitest
- **AND** `.espectacular/config.toml` declares no `runners.batch` section
- **WHEN** a user runs `ah check --run-tests`
- **THEN** vitest batches exactly as before this change via its built-in default composition
- **VERIFIES** [[gate.P-batch-configured]]

#### Scenario: Explicit vitest batch config overrides the built-in default
- **GIVEN** `.espectacular/config.toml` declares `runners.batch.vitest` with a composition different from the built-in default
- **AND** more contracts than the threshold declare single-selection-token bindings for vitest
- **WHEN** a user runs `ah check --run-tests`
- **THEN** vitest composes its batched invocation from the explicit section, not the built-in default
- **VERIFIES** [[gate.P-batch-configured]]

#### Scenario: Attribute batched contract from structured output
- **GIVEN** a batched contract whose selection token matches two tests where one fails
- **WHEN** a user runs `ah check --run-tests`
- **THEN** that contract emits a `test-failing` execution finding
- **AND** contracts whose matched tests all passed succeed
- **VERIFIES** [[gate.P-attribution]]

#### Scenario: Matched-zero batched contract still fails
- **GIVEN** a batched invocation whose structured output contains no test matched by one contract's selection token
- **WHEN** a user runs `ah check --run-tests`
- **THEN** that contract emits a `no-tests-ran` execution finding
- **AND** the batched invocation's exit code does not cover it
- **VERIFIES** [[gate.P-zero]]

#### Scenario: Batch fallback re-runs per binding
- **GIVEN** a batched invocation whose structured output is truncated and unparseable
- **WHEN** a user runs `ah check --run-tests`
- **THEN** a named fallback signal is emitted in JSON output
- **AND** every affected binding re-runs per-contract with exit-code verdicts
- **VERIFIES** [[gate.P-fallback]]

#### Scenario: Batched timeout bound
- **GIVEN** batched entries declare timeouts of 10 and 30 seconds
- **WHEN** the batched invocation hangs beyond 30 seconds
- **THEN** the invocation stops with `timed_out = true`
- **AND** every affected binding re-runs per-contract with exit-code verdicts
- **VERIFIES** [[gate.P-timeout]]

#### Scenario: Unbatched runners unchanged
- **GIVEN** a corpus of cargo and shell bindings where no batch composition is configured for either runner
- **WHEN** a user runs `ah check --run-tests`
- **THEN** each binding spawns per-contract with exit-code verdicts
- **AND** the check output is byte-identical to pre-change behavior
- **VERIFIES** [[gate.P-unchanged]]
