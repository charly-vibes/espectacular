---
tags: [pipeline-run:tdd-ro5-2026-11-30-eo0-generalize-runner-batched-execution, pipeline-step:green]
---

GREEN: BatchComposition{selection,join,reporter} + JoinStyle{Regex,Repeat,Positional} (serde lowercase; unknown variant fails load) added to src/config.rs; Config.batch: HashMap<String,BatchComposition> with #[serde(default)] — absent section = empty map (back-compat). Surface corrected to top-level [batch.<name>]: D1's [runners.batch.<name>] literal is not deserializable (TOML nests it under the runners argv map; 'batch' would parse as a runner name and collide). 15 constructor sites patched across adapters/batching/runner/config tests. Narrow: cargo test --bin ah batch_ 3 passed; module: config:: 21 passed 0 failed.
