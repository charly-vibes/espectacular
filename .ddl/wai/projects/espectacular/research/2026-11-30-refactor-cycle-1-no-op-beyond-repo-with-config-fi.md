---
tags: [pipeline-run:tdd-ro5-2026-11-30-eo0-generalize-runner-batched-execution, pipeline-step:refactor]
---

REFACTOR cycle 1: no-op beyond repo_with_config fixture (already shared by 2 of 3 tests); deeper folding (task 2.3, vitest tests → built-in-default path) deferred to eligibility cycle. 15 constructor sites carry batch: HashMap::new() — struct-literal construction, acceptable.
