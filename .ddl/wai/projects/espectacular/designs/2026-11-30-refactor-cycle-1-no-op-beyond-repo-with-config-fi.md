---
tags: [pipeline-run:tdd-ro5-2026-11-30-eo0-generalize-runner-batched-execution, pipeline-step:refactor]
---

REFACTOR cycle 1: no-op beyond repo_with_config fixture (already shared by 2 of 3 new tests); deeper folding (task 2.3, vitest tests folded into built-in-default path) deferred to the eligibility cycle where it has compile-time cover. 15 struct-literal constructor sites carry batch: HashMap::new() — acceptable construction shape, no extraction warranted at this size.
