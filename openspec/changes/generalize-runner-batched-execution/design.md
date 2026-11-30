# Design: generalize-runner-batched-execution

## Context

`src/batching/` has three modules: `eligibility.rs` (admits exactly
`--testNamePattern=<regex>` bindings, guards JS-only regex constructs),
`execute.rs` (`plan()` reads `config.runners.get("vitest")`, appends
`--reporter=json` and a regex-OR-joined pattern under the max entry timeout),
`attribution.rs` (parses the jest-compatible JSON schema —
`{"testResults":[{"assertionResults":[{"fullName","status"}]}]}` — and
re-matches each binding's pattern). `Config.runners` maps runner name → argv
(`HashMap<String, Vec<String>>`); config I/O delegates to genesis
(`ConfigFile`). The gate spec pins six batch constraints; attribution,
matched-zero, fallback, and timeout are already runner-agnostic.

## Goals

- Any runner type can batch when its repo declares batch composition.
- Existing vitest corpora (no config changes) behave byte-identically.
- The structured-output contract is documented, not implicit.

## Non-Goals

- Shipping reporter implementations for third-party runners (bogart registers
  its own under bogart-zkf4).
- Changing BATCH_THRESHOLD (8), the fallback chain, or attribution semantics.
- Making batching opt-out (unconfigured runners keep per-binding spawns).

## Decisions

### D1 — Config surface: `[batch.<name>]` table

```toml
[runners]
vitest = ["npx", "vitest", "run"]

[batch.vitest]        # optional; overrides the built-in default
selection = "--testNamePattern="
join = "regex"                # regex | repeat | positional
reporter = "--reporter=json"
```

Amended during implementation (eo0 cycle 1 RED): the originally proposed
`[runners.batch.<name>]` literal is not deserializable — TOML nests
`[runners.batch]` *inside* the `runners` table, so `batch` would parse as a
runner name and collide with the argv map (`HashMap<String, Vec<String>>`).
A top-level `[batch]` table is additive (no reserved runner names, `ah
doctor --enable` writes stay simple) and keeps composition in the same file
beside the runners it composes. Parsed into a typed
`BatchComposition { selection, join, reporter }`; an unknown `join` value
fails structurally at config load, like other malformed config.

### D2 — Built-in vitest default keeps today's behavior

`BatchComposition::for_runner(config, name)` → config lookup, falling back to
the hardcoded vitest entry (`--testNamePattern=`, `regex`, `--reporter=json`).
Rationale: existing corpora batch vitest with zero config; requiring a config
migration would violate `C-unbatched-unchanged`/`C-range-unchanged`-style
byte-identity expectations. The default is a documented legacy shim — a
future deprecation cycle can require explicit config.

### D3 — Three join styles, composed in `plan()`

- `regex`: wrap each token in `(?:…)`, OR-join, append to the selection flag
  (today's vitest shape). The JS-only-regex guard applies (Rust regex engine
  compiles the rematch).
- `positional`: append bare tokens as positional argv entries (pytest node
  ids, libtest filters). Attribution re-matches tokens by **exact fullName
  equality** (ro5u cycle-3 HIGH-1: containment could let `p_a` inherit
  `p_ab`'s verdict — a false pass), which also makes `::`, `()`, `.` in node
  ids inert.
- `repeat`: append the selection once per token — concatenated
  (`--var=ns/a`) when the selection ends in a non-whitespace delimiter, or
  as two argv elements (`--var`, `ns/a`) when it ends in whitespace, so the
  space-separated flag/value shape is expressible.

All three are cheap once composition is config-driven, and bogart's clojure
runner needs a flag-repeating shape (`:var` selectors) while pytest/libtest
need positional — shipping only `regex` would reopen this ticket immediately.

### D4 — Eligibility generalization

`batchable_pattern(entry)` becomes `batchable(entry, composition) ->
Option<Token>`: flags must be exactly `selection_prefix + token` with a
non-empty token; the JS-only guard runs only for `join = "regex"`. Bindings
still group by their `tests.<type>` key; the threshold stays 8 per runner
type. Correctness never depends on the guard: a false admit surfaces as an
attribution fallback, a false reject as a per-binding spawn — every guard
error only costs an extra per-binding run.

### D5 — Structured-output contract made explicit

The jest-compatible schema stays THE contract; `attribution.rs` is reused
unchanged, including matched-zero → `no-tests-ran`. The contract (schema,
required `fullName`/`status` values) is documented in the config docs so a
runner author can satisfy it without reading attribution source.

### D6 — Spec deltas keep the whole batch slice

The gate delta restates all six batch constraints/properties (two reworded)
plus the new pair, so archive-time wholesale replacement of the requirement
and tables cannot drop untouched batch semantics (repair lesson from
`batch-runner-spawns` archive: archive replaces MODIFIED requirements
wholesale).

## Open Questions

None blocking. bogart's exact reporter wiring is downstream (bogart-zkf4) and
does not affect this config surface.

## Risks / Trade-offs

- A mis-declared join style is a config-author error ah cannot detect: a
  runner that under-selects (e.g. ignores extra positional args) still exits
  cleanly with parseable output, so no fallback fires and each unmatched
  token's contract emits `no-tests-ran` — a loud false failure, never a
  false pass (misconfiguration can make batching stricter than per-binding,
  never more lenient; that is the accepted failure direction). Config
  authors smoke-verify the join declaration once per runner (task 6.2).
  Over-selecting joins only waste batched work: attribution re-match still
  gates each contract's verdict, and degenerate outcomes fall back
  per-binding.
- `repeat` join multiplies argv length where today's per-binding spawns
  carry one token each; a pathological corpus could hit `E2BIG`, which is an
  invocation error — the named fallback path re-runs its bindings
  per-binding, so the degradation is safe.
