---
tags: [pipeline-run:tdd-ro5-2026-11-30-eo0-generalize-runner-batched-execution, pipeline-step:red]
---

RED: command=cargo test --bin ah batch_ ; expected failure=E0433 cannot find JoinStyle + E0609 no field batch on Config (3 new tests in src/config/tests.rs: batch_composition_parses_per_runner, batch_section_defaults_empty, unknown_join_style_fails_load) — missing behavior, not setup breakage. DESIGN AMENDMENT discovered in RED analysis: design D1's literal [runners.batch.<name>] nests a table under runners (HashMap<String,Vec<String>>) — TOML treats 'batch' as a runner name and collides with argv deserialization; corrected surface = top-level [batch.<name>] table (additive, no reserved keys, doctor --enable writes stay simple). Spec delta + design D1 wording to be amended in GREEN commit.
