//! Batched runner execution for eligible bindings.
//!
//! Purpose: execute a runner type's eligible bindings as ONE composed
//! invocation — per its declared `[batch.<name>]` composition (or vitest's
//! built-in default) — when their per-runner count exceeds
//! `batching::BATCH_THRESHOLD`, and fall back to per-binding runs otherwise.
//!
//! Responsibilities: the per-runner batch/per-binding split, per-binding
//! attribution of batched verdicts, and the named degradation warning when a
//! batched invocation cannot attribute results (C-batch-fallback).
//!
//! Rationale: runner startup dominates push-gate time, but batching must
//! never weaken falsification — a degenerate batch degrades to per-binding
//! exit-code verdicts and says so in a warning-severity finding.

use super::execute::{run_binding_fallback, ExecutionState};
use super::report::{batch_fallback_report, execution_report, no_tests_ran_report};
use super::scope::ResolvedScenario;
use crate::batching;
use crate::config;
use std::path::Path;

/// Batched runner execution (batch-runner-spawns): above the threshold, the
/// collected eligible bindings run as ONE OR-joined invocation with
/// per-binding attribution from structured output; at or below it they keep
/// per-binding spawns.
pub(crate) fn run_batched(
    repo_root: &Path,
    cfg: &config::Config,
    specs_root: &Path,
    sorted_scenarios: &[&ResolvedScenario],
    run: &mut ExecutionState,
) {
    let count = run.batchable.len();
    if count == 0 {
        return;
    }
    if count > batching::BATCH_THRESHOLD {
        run_batched_invocation(repo_root, cfg, specs_root, sorted_scenarios, run);
    } else {
        run_each_binding(repo_root, cfg, specs_root, sorted_scenarios, run);
    }
}

fn run_batched_invocation(
    repo_root: &Path,
    cfg: &config::Config,
    specs_root: &Path,
    sorted_scenarios: &[&ResolvedScenario],
    run: &mut ExecutionState,
) {
    // Group by runner type: each group batches independently, above its own
    // threshold (generalize-runner-batched-execution task 4.5,
    // C-batch-threshold is per runner type). Deterministic order keeps the
    // findings sequence stable.
    let mut groups: std::collections::BTreeMap<String, Vec<(usize, batching::BatchableBinding)>> =
        Default::default();
    for (scenario_index, binding) in std::mem::take(&mut run.batchable) {
        groups
            .entry(binding.runner.clone())
            .or_default()
            .push((scenario_index, binding));
    }
    for (runner, bindings) in groups {
        if bindings.len() <= batching::BATCH_THRESHOLD {
            for (scenario_index, binding) in bindings {
                let scenario = &sorted_scenarios[scenario_index].scenario;
                run_binding_fallback(repo_root, cfg, specs_root, scenario, &binding, run);
            }
            continue;
        }
        let plain: Vec<batching::BatchableBinding> = bindings
            .iter()
            .map(|(_, binding)| binding.clone())
            .collect();
        let verdicts = batching::run_batch(repo_root, cfg, &runner, &plain);
        for ((scenario_index, binding), verdict) in bindings.into_iter().zip(verdicts) {
            let scenario = &sorted_scenarios[scenario_index].scenario;
            match verdict {
                batching::BatchedVerdict::Passed => run.passed += 1,
                batching::BatchedVerdict::TestFailing(result) => {
                    let finding = execution_report(scenario, specs_root, result);
                    run.findings.push(finding);
                }
                batching::BatchedVerdict::NoTestsRan(result) => {
                    let finding = no_tests_ran_report(scenario, specs_root, result);
                    run.findings.push(finding);
                }
                batching::BatchedVerdict::Fallback(reason) => {
                    // batch-runner-spawns task 2.2 (C-batch-fallback): the
                    // degradation is named, non-silently surfaced as a
                    // warning-severity finding, and the per-binding re-run
                    // carries the authoritative verdict.
                    let finding = batch_fallback_report(scenario, specs_root, &reason);
                    run.findings.push(finding);
                    run_binding_fallback(repo_root, cfg, specs_root, scenario, &binding, run);
                }
            }
        }
    }
}

fn run_each_binding(
    repo_root: &Path,
    cfg: &config::Config,
    specs_root: &Path,
    sorted_scenarios: &[&ResolvedScenario],
    run: &mut ExecutionState,
) {
    let batchable = std::mem::take(&mut run.batchable);
    for (scenario_index, binding) in batchable {
        let scenario = &sorted_scenarios[scenario_index].scenario;
        run_binding_fallback(repo_root, cfg, specs_root, scenario, &binding, run);
    }
}
