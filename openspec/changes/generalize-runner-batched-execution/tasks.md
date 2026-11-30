# Tasks: generalize-runner-batched-execution

TDD throughout: each task is a red→green cycle; refactor commits separate
from feature commits. Tasks map to the spec scenarios their assertions cover.

## 1. Config parsing

- [ ] 1.1 RED: failing tests for `runners.batch.<name>` parsing — typed
      `BatchComposition` (selection prefix, join enum, reporter flag), unknown
      `join` value rejected structurally (covers `C-batch-configured`)
- [ ] 1.2 GREEN: implement parsing + validation in `src/config.rs`
- [ ] 1.3 REFACTOR: extract shared fixtures if the test shapes repeat

## 2. Eligibility generalization

- [ ] 2.1 RED: failing tests for `batchable(entry, composition)` — single
      selection token per prefix for all three join styles; empty token and
      non-token flags rejected; JS-only regex guard applies only to
      `join = "regex"` (covers `C-batch-threshold`, `C-unbatched-unchanged`
      eligibility clauses)
- [ ] 2.2 GREEN: generalize `src/batching/eligibility.rs`
- [ ] 2.3 REFACTOR: fold the vitest-specific tests into the built-in-default
      path (D2)

## 3. Composition

- [ ] 3.1 RED: failing tests for `plan()` reading `BatchComposition` — regex
      join argv byte-identical to today's vitest argv; positional and repeat
      join argv shapes; reporter flag from config; max-entry timeout
      unchanged (covers `P-batch-configured` composition, `C-batch-timeout`)
- [ ] 3.2 GREEN: implement the three join styles + built-in vitest default in
      `src/batching/execute.rs`
- [ ] 3.3 RED→GREEN: positional-join attribution re-matches tokens
      regex-escaped (covers `C-batch-attribution` for non-regex joins)

## 4. End-to-end gate scenarios

- [ ] 4.1 RED: fixture with a synthetic non-vitest runner (batch config +
      structured reporter) and >8 bindings — exactly one invocation,
      per-contract attribution incl. matched-zero and fallback re-run
      (covers "Configured non-vitest runner batches", "Matched-zero batched
      contract still fails", "Batch fallback re-runs per binding")
- [ ] 4.2 RED: vitest corpus with no `runners.batch` section batches as
      before (covers "Vitest batches without batch config")
- [ ] 4.3 RED: cargo/shell corpus with no batch config stays byte-identical
      (covers "Unbatched runners unchanged")
- [ ] 4.4 RED→GREEN: explicit `runners.batch.vitest` override composes per
      the section, not the built-in default (covers "Explicit vitest batch
      config overrides the built-in default")
- [ ] 4.5 GREEN: wire eligibility → execute through config in
      `src/batching.rs`

## 5. Contract correspondence

- [ ] 5.1 Refresh contract TOMLs for the new/modified gate scenarios via
      `ah sync`; commit the refreshed `.espectacular/gate/*.toml`
- [ ] 5.2 `ah check --changes generalize-runner-batched-execution --run-tests`
      green (all batch scenarios pass unchanged)

## 6. Docs

- [ ] 6.1 Document the `runners.batch` surface and the jest-compatible
      structured-output contract (schema + allowed `status` values) in
      README/config docs (covers D5)
- [ ] 6.2 Smoke-verify the declared join semantics against one real runner
      (config-author responsibility: under-selection manifests as
      matched-zero false failures, never false passes)
