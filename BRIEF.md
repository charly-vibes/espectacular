# Project status brief

## Purpose / current state

none

## Focus

none

## In flight

- espectacular-6wf — Implement Hegel property tests (status: open; priority: 1; age: 25d; blocked by: espectacular-z1r)
- espectacular-au1 — Adopt kaya: research record as the single source of truth (status: open; priority: 1; age: 16d)
- espectacular-au1.1 — Bootstrap kaya record: inventory, seed, capture recipe, kaya check green locally (status: open; priority: 1; age: 16d)
- espectacular-au1.5 — kaya record gates: hooks, CI parity, record-lag (status: open; priority: 1; age: 16d; blocked by: espectacular-au1.1)
- espectacular-au1.6 — kaya publication: generated dossier in docs + link check (status: open; priority: 1; age: 16d; blocked by: espectacular-au1.5)
- espectacular-au1.7 — kaya SSOT cutover: versions.ddl.toml pin + duplicate-doc retirement (status: open; priority: 1; age: 16d; blocked by: espectacular-au1.6)
- espectacular-dxy — P1: Upgrade value proposition to falsifiable VP in README, AGENTS.md, openspec (status: in_progress; priority: 1; age: 14d)
- espectacular-hf6 — docs: apply README front-door standard v0.4 (§5.1) (status: open; priority: 1; age: 25d; blocked by: espectacular-dxy)
- espectacular-k3c — epic: EGRP frozen acceptance specs — core-scenario hash, derived section, manual scenarios (EGRP G0 / Q2) (status: open; priority: 1; age: 0d)
- espectacular-k3c.2 — ah check: core-scenario hash + signed-record verification (EGRP G0) (slice 1) (status: open; priority: 1; age: 0d; blocked by: espectacular-k3c.1)
- espectacular-k3c.3 — ah check: non-manual core scenario without bound passing test fails (EGRP G0) (slice 1) (status: open; priority: 1; age: 0d; blocked by: espectacular-k3c.1)
- espectacular-k3c.4 — ah check: derived-section exclusion + re-sign revision flow (EGRP G0) (slice 2) (status: open; priority: 1; age: 0d; blocked by: espectacular-k3c.2)
- espectacular-k3c.5 — ah check: emit `manual: true` scenarios as a checklist in the JSON envelope for the wai digest (slice 2) (status: open; priority: 1; age: 0d; blocked by: espectacular-k3c.3)
- espectacular-z1r — Research: Hegel property-based testing plan (antithesis-research) (status: open; priority: 1; age: 25d)
- espectacular-k3c.1 — DESIGN: frozen-core spec format — signature record, core hash, derived section, `manual: true` (EGRP G0) (status: open; priority: 2; age: 0d)

## Blocked / waiting

- espectacular-6wf — Implement Hegel property tests (status: open; priority: 1; age: 25d; blocked by: espectacular-z1r)
- espectacular-au1.5 — kaya record gates: hooks, CI parity, record-lag (status: open; priority: 1; age: 16d; blocked by: espectacular-au1.1)
- espectacular-au1.6 — kaya publication: generated dossier in docs + link check (status: open; priority: 1; age: 16d; blocked by: espectacular-au1.5)
- espectacular-au1.7 — kaya SSOT cutover: versions.ddl.toml pin + duplicate-doc retirement (status: open; priority: 1; age: 16d; blocked by: espectacular-au1.6)
- espectacular-hf6 — docs: apply README front-door standard v0.4 (§5.1) (status: open; priority: 1; age: 25d; blocked by: espectacular-dxy)
(4 more omitted)

## Next / ready

- espectacular-au1 — Adopt kaya: research record as the single source of truth (status: open; priority: 1; age: 16d)
- espectacular-au1.1 — Bootstrap kaya record: inventory, seed, capture recipe, kaya check green locally (status: open; priority: 1; age: 16d)
- espectacular-k3c — epic: EGRP frozen acceptance specs — core-scenario hash, derived section, manual scenarios (EGRP G0 / Q2) (status: open; priority: 1; age: 0d)
- espectacular-z1r — Research: Hegel property-based testing plan (antithesis-research) (status: open; priority: 1; age: 25d)
- espectacular-k3c.1 — DESIGN: frozen-core spec format — signature record, core hash, derived section, `manual: true` (EGRP G0) (status: open; priority: 2; age: 0d)

## Parked

none

### Needs re-triage

none

## Recent

- 86177f5ece965269f9ce0359aa5735503bd8339f beads: apply issue-review fixes to EGRP tickets (splits ≤120m, deps, red gates, files, base_commit, x-repo blocks) (2026-12-11T14:47:41Z)
- fd86ed110104f6b5ed5ff423edad50967e42b0a4 beads: file EGRP v0.3 implementation tickets (epic + children, phase-ordered) (2026-12-11T14:34:07Z)
- c7dbe2f41a639be7e639dcd13f3cabe2d69e8822 deps: genesis-vibes 0.17 — CreateIssueOptions.host field (2026-12-03T21:41:33Z)
- b1e290cf2ca2bb64180e410fe1dfc5e801bdb037 refactor(check): CheckSelection param struct; changed_files_from_range onto genesis::git::changed_files_between (tpf 3.2) (2026-12-03T19:26:59Z)
- 678dc8f185e929092d97c36e2e6aa20daf3fbb29 adoption: ddl 0.12.0 init --gates — armed pre-commit gates, canonical beads-semantics block, ticket-schema validation, status record + brief renders (DDL-44k) (2026-12-01T21:56:21Z)
(195 more omitted)

## Health + confidence

Health: **amber** — basis: signals — owner: none — reason: orphan_commits: 27 commits in the 14-day window link no tracker id or open work-item path: 0829497dedaeed4591177d3abab6ada1f61526ce (feat(spec-authoring): scope openspec --strict to deployed specs; eo0 5.2 green (HITL-approved)); 0865b56061dd0fcb1a5ade99d30cae934d346abf (feat(batching): generalize eligibility to batchable(entry, composition) across all join styles (eo0 cycle 2)); 2eb043e527d105a77d9b6e6769e86c4ecaf9854a (feat(check): per-runner-type batched grouping — configured non-vitest runners batch e2e (eo0 cycle 4)); 36559619631c8265db1cf7b5205ca5ff3695677c (refactor(hooks): retire 5sm.3 lefthook-wiring fork onto genesis::git_hooks 0.14 (genesis-5sm.3)); 4aa807f962319d5e53044934a9fe769b1b9c162e (chore: release v0.13.0 — config-driven batching beyond vitest); 4b1a9b72178e0e01064c3dc8751f076e49365602 (feat(config): [batch.<name>] composition parsing — selection/join/reporter per runner (eo0 cycle 1)); 634ebf0e4ba20c04775f6ee2948ba6cf54cf31f7 (fix(batching): literal-token equality rematch + config validation (eo0 ro5u cycle-3)); 678dc8f185e929092d97c36e2e6aa20daf3fbb29 (adoption: ddl 0.12.0 init --gates — armed pre-commit gates, canonical beads-semantics block, ticket-schema validation, status record + brief renders (DDL-44k)); 6970e9bff385344017ed89bb8053e493731a1fb6 (feat(batching): composition-driven batch planning — three join styles + escaped literal rematch (eo0 cycle 3)); 6f5488f05303bb0bc4293dfbd98cfd2e4f8c5394 (fix(release): pin wild-vibes extractor to 0.2.0 — 0.2.1 does not exist on crates.io (v0.12.5 publish job)); 77d532aa2b7705f1ab913ea030d329928663ec96 (chore(wai): session handoff — eo0 cycle 1 shipped, resume at tasks.md 2.1 (tdd-ro5 run complete)); 79e98654bad2bbc61365b0509b28d18cbe515588 (merge eo0: generalize runner-batched execution beyond vitest); 7f7ac2d11134e8b3ea9e4b84e0d2c60721244c38 (chore(beads): issue-review remediation — eo0 lane/estimate/files/plan-pointer, hf6 blocked-by dxy, z1r/6wf/hf6 estimates + base anchors, au1.7 README co-mod note); 814f323697181d684db0853ccc355973bc406274 (chore(openspec): plan generalize-runner-batched-execution — proposal, gate delta, design, tasks, staged contracts (eo0, approved)); 86134dcec76df157d2a83b0f849280ab41698f30 (chore(archive): generalize-runner-batched-execution — specs merged, dual halves re-derived, contracts deployed); 86177f5ece965269f9ce0359aa5735503bd8339f (beads: apply issue-review fixes to EGRP tickets (splits ≤120m, deps, red gates, files, base_commit, x-repo blocks)); a2dccfb8f9269a939d79273c4e1cfa10f8c39a72 (chore(openspec): tick eo0 tasks 5.1/6.1/6.2 — contracts in sync, docs + smoke verified (eo0 cycles 5-6)); b1e290cf2ca2bb64180e410fe1dfc5e801bdb037 (refactor(check): CheckSelection param struct; changed_files_from_range onto genesis::git::changed_files_between (tpf 3.2)); c7dbe2f41a639be7e639dcd13f3cabe2d69e8822 (deps: genesis-vibes 0.17 — CreateIssueOptions.host field); c85cb527e5a44c84978dc3c9e958fc78b2e468a3 (test(config): pin unknown-join failure to the serde variant error (eo0 ro5u LOW-1)); cc46f9303df8fe006ceabefffa9fe9082f096ced (chore(beads): eo0 progress note — cycles 2-4+6 shipped, 5.2 blocked on dual-format/strict-validation contract contradiction); e2d10f1419c760baa1acaff8d0e5b8f402876f63 (chore(release): v0.12.5 — genesis 0.15 pin, wild contract bundle on releases); f42e3b483997b98bb07b55efdd10dbf6458646da (chore(beads): eo0 progress note — cycle 1 shipped, resume at tasks.md 2.1); f4be286b68a201a6471bcc831b0437b31fdb2096 (chore(beads): eo0 note — 5.2 green, tasks.md 18/18); fa22b0aee9a9834d2662d7aaf94410f39542526c (refactor: adopt genesis 0.15 — atomic fs writes, remote_key for extract_repository (genesis-mqt, genesis-jxg.3)); fd86ed110104f6b5ed5ff423edad50967e42b0a4 (beads: file EGRP v0.3 implementation tickets (epic + children, phase-ordered)); fdb7f7db6fb7c661755c433cf6ef51a8b8b3b134 (feat(release): attach wild contract bundle to releases (bd wild-39w))
- signal: orphan commits — 27 commits in the 14-day window link no tracker id or open work-item path: 0829497dedaeed4591177d3abab6ada1f61526ce (feat(spec-authoring): scope openspec --strict to deployed specs; eo0 5.2 green (HITL-approved)); 0865b56061dd0fcb1a5ade99d30cae934d346abf (feat(batching): generalize eligibility to batchable(entry, composition) across all join styles (eo0 cycle 2)); 2eb043e527d105a77d9b6e6769e86c4ecaf9854a (feat(check): per-runner-type batched grouping — configured non-vitest runners batch e2e (eo0 cycle 4)); 36559619631c8265db1cf7b5205ca5ff3695677c (refactor(hooks): retire 5sm.3 lefthook-wiring fork onto genesis::git_hooks 0.14 (genesis-5sm.3)); 4aa807f962319d5e53044934a9fe769b1b9c162e (chore: release v0.13.0 — config-driven batching beyond vitest); 4b1a9b72178e0e01064c3dc8751f076e49365602 (feat(config): [batch.<name>] composition parsing — selection/join/reporter per runner (eo0 cycle 1)); 634ebf0e4ba20c04775f6ee2948ba6cf54cf31f7 (fix(batching): literal-token equality rematch + config validation (eo0 ro5u cycle-3)); 678dc8f185e929092d97c36e2e6aa20daf3fbb29 (adoption: ddl 0.12.0 init --gates — armed pre-commit gates, canonical beads-semantics block, ticket-schema validation, status record + brief renders (DDL-44k)); 6970e9bff385344017ed89bb8053e493731a1fb6 (feat(batching): composition-driven batch planning — three join styles + escaped literal rematch (eo0 cycle 3)); 6f5488f05303bb0bc4293dfbd98cfd2e4f8c5394 (fix(release): pin wild-vibes extractor to 0.2.0 — 0.2.1 does not exist on crates.io (v0.12.5 publish job)); 77d532aa2b7705f1ab913ea030d329928663ec96 (chore(wai): session handoff — eo0 cycle 1 shipped, resume at tasks.md 2.1 (tdd-ro5 run complete)); 79e98654bad2bbc61365b0509b28d18cbe515588 (merge eo0: generalize runner-batched execution beyond vitest); 7f7ac2d11134e8b3ea9e4b84e0d2c60721244c38 (chore(beads): issue-review remediation — eo0 lane/estimate/files/plan-pointer, hf6 blocked-by dxy, z1r/6wf/hf6 estimates + base anchors, au1.7 README co-mod note); 814f323697181d684db0853ccc355973bc406274 (chore(openspec): plan generalize-runner-batched-execution — proposal, gate delta, design, tasks, staged contracts (eo0, approved)); 86134dcec76df157d2a83b0f849280ab41698f30 (chore(archive): generalize-runner-batched-execution — specs merged, dual halves re-derived, contracts deployed); 86177f5ece965269f9ce0359aa5735503bd8339f (beads: apply issue-review fixes to EGRP tickets (splits ≤120m, deps, red gates, files, base_commit, x-repo blocks)); a2dccfb8f9269a939d79273c4e1cfa10f8c39a72 (chore(openspec): tick eo0 tasks 5.1/6.1/6.2 — contracts in sync, docs + smoke verified (eo0 cycles 5-6)); b1e290cf2ca2bb64180e410fe1dfc5e801bdb037 (refactor(check): CheckSelection param struct; changed_files_from_range onto genesis::git::changed_files_between (tpf 3.2)); c7dbe2f41a639be7e639dcd13f3cabe2d69e8822 (deps: genesis-vibes 0.17 — CreateIssueOptions.host field); c85cb527e5a44c84978dc3c9e958fc78b2e468a3 (test(config): pin unknown-join failure to the serde variant error (eo0 ro5u LOW-1)); cc46f9303df8fe006ceabefffa9fe9082f096ced (chore(beads): eo0 progress note — cycles 2-4+6 shipped, 5.2 blocked on dual-format/strict-validation contract contradiction); e2d10f1419c760baa1acaff8d0e5b8f402876f63 (chore(release): v0.12.5 — genesis 0.15 pin, wild contract bundle on releases); f42e3b483997b98bb07b55efdd10dbf6458646da (chore(beads): eo0 progress note — cycle 1 shipped, resume at tasks.md 2.1); f4be286b68a201a6471bcc831b0437b31fdb2096 (chore(beads): eo0 note — 5.2 green, tasks.md 18/18); fa22b0aee9a9834d2662d7aaf94410f39542526c (refactor: adopt genesis 0.15 — atomic fs writes, remote_key for extract_repository (genesis-mqt, genesis-jxg.3)); fd86ed110104f6b5ed5ff423edad50967e42b0a4 (beads: file EGRP v0.3 implementation tickets (epic + children, phase-ordered)); fdb7f7db6fb7c661755c433cf6ef51a8b8b3b134 (feat(release): attach wild contract bundle to releases (bd wild-39w))

## Sources & freshness

| source | status | observed_at | staleness | detail |
| --- | --- | --- | --- | --- |
| beads | present | 2026-12-11T16:03:12Z | fresh | none |
| git | present | 2026-12-11T14:47:41Z | fresh | none |
| openspec | present | 2026-12-01T00:02:58Z | fresh | none |
| whisper | present | 2026-11-30T22:01:43Z | fresh | none |
| curation | present | 2026-11-18T21:12:08Z | stale | none |

Curation: updated_at 2026-11-18T21:12:08Z; confirmed_at none.

Freshness: generated_at 2026-12-11T16:04:19Z; per-source observed_at and staleness are listed above.
