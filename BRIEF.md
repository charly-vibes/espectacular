# Project status brief

## Purpose / current state

none

## Focus

none

## In flight

- espectacular-6wf — Implement Hegel property tests (status: open; priority: 1; age: 29d; blocked by: espectacular-z1r)
- espectacular-au1 — Adopt kaya: research record as the single source of truth (status: open; priority: 1; age: 20d)
- espectacular-au1.1 — Bootstrap kaya record: inventory, seed, capture recipe, kaya check green locally (status: open; priority: 1; age: 20d)
- espectacular-au1.5 — kaya record gates: hooks, CI parity, record-lag (status: open; priority: 1; age: 20d; blocked by: espectacular-au1.1)
- espectacular-au1.6 — kaya publication: generated dossier in docs + link check (status: open; priority: 1; age: 20d; blocked by: espectacular-au1.5)
- espectacular-au1.7 — kaya SSOT cutover: versions.ddl.toml pin + duplicate-doc retirement (status: open; priority: 1; age: 20d; blocked by: espectacular-au1.6)
- espectacular-dxy — P1: Upgrade value proposition to falsifiable VP in README, AGENTS.md, openspec (status: in_progress; priority: 1; age: 18d)
- espectacular-hf6 — docs: apply README front-door standard v0.4 (§5.1) (status: open; priority: 1; age: 29d; blocked by: espectacular-dxy)
- espectacular-k3c — epic: EGRP frozen acceptance specs — core-scenario hash, derived section, manual scenarios (EGRP G0 / Q2) (status: open; priority: 1; age: 4d)
- espectacular-k3c.2 — ah check: core-scenario hash + signed-record verification (EGRP G0) (slice 1) (status: open; priority: 1; age: 4d; blocked by: espectacular-k3c.1)
- espectacular-k3c.3 — ah check: non-manual core scenario without bound passing test fails (EGRP G0) (slice 1) (status: open; priority: 1; age: 4d; blocked by: espectacular-k3c.1)
- espectacular-k3c.4 — ah check: derived-section exclusion + re-sign revision flow (EGRP G0) (slice 2) (status: open; priority: 1; age: 4d; blocked by: espectacular-k3c.2)
- espectacular-k3c.5 — ah check: emit `manual: true` scenarios as a checklist in the JSON envelope for the wai digest (slice 2) (status: open; priority: 1; age: 4d; blocked by: espectacular-k3c.3)
- espectacular-z1r — Research: Hegel property-based testing plan (antithesis-research) (status: open; priority: 1; age: 29d)
- espectacular-1hi — native .ddl/espectacular/ state lookup (ddl DDL-5e98.3.8) (status: open; priority: 2; age: 1d)
(1 more omitted)

## Blocked / waiting

- espectacular-6wf — Implement Hegel property tests (status: open; priority: 1; age: 29d; blocked by: espectacular-z1r)
- espectacular-au1.5 — kaya record gates: hooks, CI parity, record-lag (status: open; priority: 1; age: 20d; blocked by: espectacular-au1.1)
- espectacular-au1.6 — kaya publication: generated dossier in docs + link check (status: open; priority: 1; age: 20d; blocked by: espectacular-au1.5)
- espectacular-au1.7 — kaya SSOT cutover: versions.ddl.toml pin + duplicate-doc retirement (status: open; priority: 1; age: 20d; blocked by: espectacular-au1.6)
- espectacular-hf6 — docs: apply README front-door standard v0.4 (§5.1) (status: open; priority: 1; age: 29d; blocked by: espectacular-dxy)
(4 more omitted)

## Next / ready

- espectacular-au1 — Adopt kaya: research record as the single source of truth (status: open; priority: 1; age: 20d)
- espectacular-au1.1 — Bootstrap kaya record: inventory, seed, capture recipe, kaya check green locally (status: open; priority: 1; age: 20d)
- espectacular-k3c — epic: EGRP frozen acceptance specs — core-scenario hash, derived section, manual scenarios (EGRP G0 / Q2) (status: open; priority: 1; age: 4d)
- espectacular-z1r — Research: Hegel property-based testing plan (antithesis-research) (status: open; priority: 1; age: 29d)
- espectacular-1hi — native .ddl/espectacular/ state lookup (ddl DDL-5e98.3.8) (status: open; priority: 2; age: 1d)
(1 more omitted)

## Parked

none

### Needs re-triage

none

## Recent

- e53086747ea1c922de2c78e31afd043290c60ba5 Merge pull request #69 from charly-vibes/feat/ddl-5f0m-env-rollout (2026-12-15T15:42:11Z)
- c4d87229c058fb4b9e025f21c8967677a6504689 test: nest sync_cli fixture under the checkout so the spk shim resolves the repo lock (2026-12-15T15:27:14Z)
- 410c150ce923223ec12f3f9a1dc4b06160f270af chore: bump the environment to ddl 0.14.3 (npm-channel bind fix) (2026-12-15T15:22:37Z)
- f791a839c7c5196461f293d0887c1ab094377f7b fix: install openspec from npm at the locked version (ddl 0.14.2 npm-channel bind is broken) (2026-12-15T14:44:33Z)
- 90b129a1fe20740b54c6cabf22e6710dc28ca6b7 fix: make the bootstrapped ddl win PATH over rust-cache's stale cargo-installed one (2026-12-15T14:40:39Z)
(195 more omitted)

## Health + confidence

Health: **amber** — basis: signals — owner: none — reason: orphan_commits: 15 commits in the 14-day window link no tracker id or open work-item path: 1aa7c14bf28843b55ce1c0c15d0db6357e08ec57 (beads: EGRP tickets — files metadata as JSON lists, issue-review source prompt, release+reinstall ticket); 410c150ce923223ec12f3f9a1dc4b06160f270af (chore: bump the environment to ddl 0.14.3 (npm-channel bind fix)); 4aa807f962319d5e53044934a9fe769b1b9c162e (chore: release v0.13.0 — config-driven batching beyond vitest); 678dc8f185e929092d97c36e2e6aa20daf3fbb29 (adoption: ddl 0.12.0 init --gates — armed pre-commit gates, canonical beads-semantics block, ticket-schema validation, status record + brief renders (DDL-44k)); 69360088622551dc9c6676836e69afec86d11094 (chore: declare the tool environment and convert CI to the lock (DDL-5f0m)); 86134dcec76df157d2a83b0f849280ab41698f30 (chore(archive): generalize-runner-batched-execution — specs merged, dual halves re-derived, contracts deployed); 86177f5ece965269f9ce0359aa5735503bd8339f (beads: apply issue-review fixes to EGRP tickets (splits ≤120m, deps, red gates, files, base_commit, x-repo blocks)); 90b129a1fe20740b54c6cabf22e6710dc28ca6b7 (fix: make the bootstrapped ddl win PATH over rust-cache's stale cargo-installed one); b1e290cf2ca2bb64180e410fe1dfc5e801bdb037 (refactor(check): CheckSelection param struct; changed_files_from_range onto genesis::git::changed_files_between (tpf 3.2)); c4d87229c058fb4b9e025f21c8967677a6504689 (test: nest sync_cli fixture under the checkout so the spk shim resolves the repo lock); c7dbe2f41a639be7e639dcd13f3cabe2d69e8822 (deps: genesis-vibes 0.17 — CreateIssueOptions.host field); c81a659d93137e5bf205ab8e8937924a57135ea7 (chore(gates): arm EGRP gates via ddl init --gates (DDL-c0a9.11)); e53086747ea1c922de2c78e31afd043290c60ba5 (Merge pull request #69 from charly-vibes/feat/ddl-5f0m-env-rollout); f791a839c7c5196461f293d0887c1ab094377f7b (fix: install openspec from npm at the locked version (ddl 0.14.2 npm-channel bind is broken)); fd86ed110104f6b5ed5ff423edad50967e42b0a4 (beads: file EGRP v0.3 implementation tickets (epic + children, phase-ordered))
- signal: orphan commits — 15 commits in the 14-day window link no tracker id or open work-item path: 1aa7c14bf28843b55ce1c0c15d0db6357e08ec57 (beads: EGRP tickets — files metadata as JSON lists, issue-review source prompt, release+reinstall ticket); 410c150ce923223ec12f3f9a1dc4b06160f270af (chore: bump the environment to ddl 0.14.3 (npm-channel bind fix)); 4aa807f962319d5e53044934a9fe769b1b9c162e (chore: release v0.13.0 — config-driven batching beyond vitest); 678dc8f185e929092d97c36e2e6aa20daf3fbb29 (adoption: ddl 0.12.0 init --gates — armed pre-commit gates, canonical beads-semantics block, ticket-schema validation, status record + brief renders (DDL-44k)); 69360088622551dc9c6676836e69afec86d11094 (chore: declare the tool environment and convert CI to the lock (DDL-5f0m)); 86134dcec76df157d2a83b0f849280ab41698f30 (chore(archive): generalize-runner-batched-execution — specs merged, dual halves re-derived, contracts deployed); 86177f5ece965269f9ce0359aa5735503bd8339f (beads: apply issue-review fixes to EGRP tickets (splits ≤120m, deps, red gates, files, base_commit, x-repo blocks)); 90b129a1fe20740b54c6cabf22e6710dc28ca6b7 (fix: make the bootstrapped ddl win PATH over rust-cache's stale cargo-installed one); b1e290cf2ca2bb64180e410fe1dfc5e801bdb037 (refactor(check): CheckSelection param struct; changed_files_from_range onto genesis::git::changed_files_between (tpf 3.2)); c4d87229c058fb4b9e025f21c8967677a6504689 (test: nest sync_cli fixture under the checkout so the spk shim resolves the repo lock); c7dbe2f41a639be7e639dcd13f3cabe2d69e8822 (deps: genesis-vibes 0.17 — CreateIssueOptions.host field); c81a659d93137e5bf205ab8e8937924a57135ea7 (chore(gates): arm EGRP gates via ddl init --gates (DDL-c0a9.11)); e53086747ea1c922de2c78e31afd043290c60ba5 (Merge pull request #69 from charly-vibes/feat/ddl-5f0m-env-rollout); f791a839c7c5196461f293d0887c1ab094377f7b (fix: install openspec from npm at the locked version (ddl 0.14.2 npm-channel bind is broken)); fd86ed110104f6b5ed5ff423edad50967e42b0a4 (beads: file EGRP v0.3 implementation tickets (epic + children, phase-ordered))

## Sources & freshness

| source | status | observed_at | staleness | detail |
| --- | --- | --- | --- | --- |
| beads | present | 2026-12-14T15:46:12Z | fresh | none |
| git | present | 2026-12-15T15:42:11Z | fresh | none |
| openspec | present | 2026-12-01T00:07:43Z | fresh | none |
| whisper | present | 2026-11-30T22:01:43Z | stale | none |
| curation | present | 2026-11-18T21:12:08Z | stale | none |

Curation: updated_at 2026-11-18T21:12:08Z; confirmed_at none.

Freshness: generated_at 2026-12-15T18:46:39Z; per-source observed_at and staleness are listed above.
