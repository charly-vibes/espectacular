---
tags: [pipeline-run:tdd-ro5-2026-11-30-eo0-generalize-runner-batched-execution, pipeline-step:orient]
---

ORIENT: task=espectacular-eo0 (config-driven runner-batched execution beyond vitest). Plan approved: openspec change generalize-runner-batched-execution (proposal Rule-of-5-amended, ah check --changes green, staged contracts in .espectacular/changes/). Authoritative cycles: tasks.md phases 1-6. Prior art: batch-runner-spawns (archived 2026-10-09) introduced vitest-only batching; hardwiring confirmed in eligibility.rs (--testNamePattern) + execute.rs (.get(vitest), --reporter=json). Design decisions D1-D6 in design.md.
