# Proposal: generalize-runner-batched-execution

Tracked as espectacular-eo0.

## Why

Runner-batched execution (`batch-runner-spawns`, archived 2026-10-09) cuts
runner startup from one process per contract to one per runner type — but
eligibility is hardwired to vitest (`src/batching/eligibility.rs` admits only
`--testNamePattern=<regex>` bindings) and composition is hardcoded
(`src/batching/execute.rs` reads `.get("vitest")` and injects
`--reporter=json`). Consumer evidence (bogart, verified live 2026-12-29):

- a corpus of 506 contracts declaring 892 `[[tests.shell]]` commands pays one
  JVM per contract; a 3-assertion var has a measured floor of 1.66s wall
  (~85–90% JVM startup), and the full `--all-tests` path takes ~33 min.
- the corpus declares `[[tests.shell]]` instead of a dedicated clojure runner
  type because a non-vitest runner cannot batch today — so the
  scenario-scoped-tests guidance and the batching speedup are mutually
  unreachable outside vitest.

## What Changes

- Generalize eligibility: admit bindings of any runner type whose flags are a
  single selection token (the same shape `--testNamePattern=` has for vitest)
  — e.g. clojure ns/var, pytest node ids, cargo libtest filters — as declared
  by the runner's batch config.
- Carry batch composition per runner in `.espectacular/config.toml`
  (`runners.batch.<name>`: selection-flag prefix, join style, structured
  reporter flag) so `execute.rs` stops hardcoding the vitest argv. Vitest
  batching keeps working unchanged for repos without the new config section
  via a built-in default (no deprecation cycle needed).
- Declare the jest-compatible report schema (`fullName` + `status` per test)
  as the documented structured-output contract any runner reporter can
  satisfy; attribution's parse is reused unchanged, the rematch escapes
  selection tokens for non-regex join styles, and matched-zero →
  no-tests-ran semantics carry over.
- Keep the conservative fallback chain unchanged (batch-fallback finding,
  timeout re-run) — it is already runner-agnostic.
- Update the `C-unbatched-unchanged` constraint deliberately: it stays true
  for runners without batch config; runners with batch config join the
  batched path.

Verification path: the gate capability's batch properties (`P-batch-count`,
`P-attribution`, `P-zero`, `P-fallback`, `P-timeout`, `P-unchanged`, and the
new `P-batch-configured`) are exercised via the property-derived PF
contracts (`C-property-contract`) — a synthetic non-vitest runner with batch
config + structured reporter must batch >8 bindings into exactly one
invocation with all existing scenarios passing unchanged.

Unverified (accepted): real-world reporter conformance of specific
third-party runners — bogart registers its own reporter; its pilot runs
downstream under bogart-zkf4.

Config-author responsibility: whether a runner's joined selection semantics
truly OR-match its per-binding semantics is not checked by ah, and it cannot
be: a runner that under-selects (e.g. ignores extra positional args) exits
cleanly with parseable output, so no fallback fires and each unmatched
token's contract hits the matched-zero rule and emits `no-tests-ran`. A
mis-declared join therefore produces loud false *failures* — never a false
pass — and config authors must smoke-verify the join declaration once per
runner (task 6.2).

## Capabilities

### New Capabilities

None — this change modifies the existing `gate` capability, which already
owns Test Runner Execution and the batch constraints.

### Modified Capabilities

- `gate`: `C-batch-threshold` and `C-unbatched-unchanged` expressions are
  reworded from vitest-specific to config-driven; a new
  `C-batch-configured`/`P-batch-configured` pair pins the config surface
  (composition keys, built-in vitest default, no-config-never-batches);
  the modified `Test Runner Execution` requirement updates the batch
  scenarios and adds the non-vitest batching scenario.
