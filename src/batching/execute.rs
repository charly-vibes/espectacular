//! Batched invocation: composition, execution, and degeneration to fallback.
//!
//! Purpose: run every eligible binding as ONE OR-joined invocation and hand
//! the captured output to attribution, never letting the batched exit code
//! produce a verdict by itself.
//!
//! Responsibilities: compose the runner argv (structured reporter, OR-joined
//! pattern, max-entry timeout) and map any degenerate outcome to named
//! per-binding fallbacks.
//!
//! Rationale: batching only pays off when its result is exactly as strict as
//! per-binding execution; anything doubtful must re-run per binding.

use super::attribution::{attribute, BatchedVerdict};
use super::{BatchableBinding, MAX_PARSE_BYTES};
use crate::config::{BatchComposition, Config, JoinStyle};
use crate::runner::{execute_command_full, PlannedCommand, TestResult, DEFAULT_TIMEOUT_SECONDS};
use std::path::Path;

/// Run all bindings as one OR-joined batched invocation and attribute each
/// binding's verdict from the structured per-test output. Any degenerate
/// outcome (composition failure, invocation error, timeout, unparseable or
/// oversized output) degrades every binding to [`BatchedVerdict::Fallback`]
/// so the caller re-runs them per-binding with exit-code verdicts — the
/// batched invocation's exit code never produces a verdict by itself.
pub(crate) fn run_batch(
    repo_root: &Path,
    config: &Config,
    runner_name: &str,
    bindings: &[BatchableBinding],
) -> Vec<BatchedVerdict> {
    let fallback_all = |reason: String| vec![BatchedVerdict::Fallback(reason); bindings.len()];
    let composition = match BatchComposition::for_runner(config, runner_name) {
        Some(composition) => composition,
        None => {
            return fallback_all(format!(
            "batched invocation composition failed: no batch composition for runner {runner_name}"
        ))
        }
    };
    let planned = match plan(config, runner_name, bindings, &composition) {
        Ok(planned) => planned,
        Err(error) => {
            return fallback_all(format!("batched invocation composition failed: {error}"))
        }
    };
    let (result, stdout) = match execute_command_full(repo_root, &planned) {
        Ok(captured) => captured,
        Err(error) => return fallback_all(format!("batched invocation failed: {error}")),
    };
    batched_verdicts(bindings, &result, &stdout, repo_root, composition.join)
        .unwrap_or_else(fallback_all)
}

/// Attribute the captured batched invocation. Every degenerate outcome
/// becomes a named reason (batch-runner-spawns task 2.2: non-silent fallback
/// signals) instead of a verdict.
fn batched_verdicts(
    bindings: &[BatchableBinding],
    result: &TestResult,
    stdout: &[u8],
    repo_root: &Path,
    join: JoinStyle,
) -> Result<Vec<BatchedVerdict>, String> {
    if result.timed_out {
        return Err(
            "batched invocation timed out; per-binding re-runs carry the verdicts".to_string(),
        );
    }
    if stdout.len() > MAX_PARSE_BYTES {
        return Err(
            "batched structured output exceeds the parse cap; per-binding re-runs carry the verdicts"
                .to_string(),
        );
    }
    let text = String::from_utf8_lossy(stdout);
    attribute(bindings, result, &text, repo_root, join).ok_or_else(|| {
        "batched structured output unparseable; per-binding re-runs carry the verdicts".to_string()
    })
}

/// Compose the single batched invocation: the runner argv plus the structured
/// reporter and the selection tokens joined per the declared composition
/// (generalize-runner-batched-execution tasks 3.1-3.2), under the maximum
/// timeout_seconds across the batched entries (C-batch-timeout).
fn plan(
    config: &Config,
    runner_name: &str,
    bindings: &[BatchableBinding],
    composition: &BatchComposition,
) -> anyhow::Result<PlannedCommand> {
    let runner = config
        .runners
        .get(runner_name)
        .ok_or_else(|| anyhow::anyhow!("missing runner for {runner_name}"))?;

    let argv = compose_argv(runner, composition, bindings);

    let timeout_seconds = bindings
        .iter()
        .map(|b| b.entry.timeout_seconds.unwrap_or(DEFAULT_TIMEOUT_SECONDS))
        .max()
        .unwrap_or(DEFAULT_TIMEOUT_SECONDS);
    anyhow::ensure!(timeout_seconds > 0, "timeout_seconds must be positive");

    Ok(PlannedCommand {
        test_type: runner_name.to_string(),
        display: argv.join(" "),
        argv,
        timeout_seconds,
    })
}

/// Append the structured reporter flag and the selection tokens joined per
/// the declared composition (design D3). Each regex-join token is wrapped in
/// a non-capturing group so anchors and `|` inside one token cannot bleed
/// into the join; an unbalanced token surfaces as a Rust-regex compile
/// failure in attribution → fallback. Literal joins append selection+token
/// (repeat) or bare tokens (positional) instead.
fn compose_argv(
    runner: &[String],
    composition: &BatchComposition,
    bindings: &[BatchableBinding],
) -> Vec<String> {
    let mut argv = runner.to_vec();
    argv.push(composition.reporter.clone());
    match composition.join {
        JoinStyle::Regex => {
            let joined = bindings
                .iter()
                .map(|b| format!("(?:{})", b.token))
                .collect::<Vec<_>>()
                .join("|");
            argv.push(format!("{}({joined})", composition.selection));
        }
        JoinStyle::Repeat => {
            for binding in bindings {
                argv.push(format!("{}{}", composition.selection, binding.token));
            }
        }
        JoinStyle::Positional => {
            for binding in bindings {
                argv.push(binding.token.clone());
            }
        }
    }
    argv
}

#[cfg(test)]
mod tests {
    use super::{plan, run_batch, BatchableBinding};
    use crate::batching::test_support::{entry_with_pattern, script_config, vitest_config};
    use crate::batching::BatchedVerdict;
    use crate::config::{BatchComposition, Config, JoinStyle};
    use crate::contracts::TestEntry;

    // batch-runner-spawns task 2.2 (C-batch-fallback): a batched invocation
    // that degenerates (here: timed out) yields per-binding Fallback verdicts
    // carrying a named reason so the caller can re-run per-contract and
    // surface the degradation non-silently.
    #[test]
    fn run_batch_reports_fallback_with_reason_on_timed_out_batch() {
        let dir = tempfile::tempdir().unwrap();
        let config = script_config(dir.path(), "sleepy.sh", "sleep 3");
        let mut first = entry_with_pattern("p_a");
        first.entry.timeout_seconds = Some(1);
        let mut second = entry_with_pattern("p_b");
        second.entry.timeout_seconds = Some(1);

        let verdicts = run_batch(dir.path(), &config, "vitest", &[first, second]);

        assert_eq!(verdicts.len(), 2);
        for verdict in &verdicts {
            match verdict {
                BatchedVerdict::Fallback(reason) => {
                    assert!(
                        reason.contains("timed out"),
                        "fallback reason must be named: {reason}"
                    );
                }
                other => panic!("expected Fallback, got {other:?}"),
            }
        }
    }

    // batch-runner-spawns task 2.3: a batched invocation whose structured
    // output exceeds the parse cap degrades to per-binding fallback instead
    // of ballooning memory or mis-attributing.
    #[test]
    fn oversized_structured_output_falls_back_per_binding() {
        let dir = tempfile::tempdir().unwrap();
        // ~65 MiB of output, above the 64 MiB parse cap.
        let config = script_config(dir.path(), "bulky.sh", "head -c 68157440 /dev/zero");
        let bindings = vec![entry_with_pattern("p_a"), entry_with_pattern("p_b")];

        let verdicts = run_batch(dir.path(), &config, "vitest", &bindings);

        assert_eq!(verdicts.len(), 2);
        for verdict in &verdicts {
            match verdict {
                BatchedVerdict::Fallback(reason) => {
                    assert!(
                        reason.contains("parse cap"),
                        "oversized output must name the cap: {reason}"
                    );
                }
                other => panic!("expected Fallback, got {other:?}"),
            }
        }
    }

    // C-batch-timeout: the batched invocation runs under the maximum
    // timeout_seconds across its entries.
    #[test]
    fn plan_uses_max_timeout_across_entries() {
        let mut short = entry_with_pattern("p_a");
        short.entry.timeout_seconds = Some(10);
        let mut long = entry_with_pattern("p_b");
        long.entry.timeout_seconds = Some(30);

        let planned = plan(
            &vitest_config(),
            "vitest",
            &[short, long],
            &BatchComposition::vitest_default(),
        )
        .unwrap();

        assert_eq!(planned.timeout_seconds, 30);
        assert_eq!(
            planned.argv[2..],
            [
                "--reporter=json".to_string(),
                "--testNamePattern=((?:p_a)|(?:p_b))".to_string()
            ]
        );
    }

    // ---- generalize-runner-batched-execution tasks 3.1-3.2 ----

    fn binding(token: &str, flags: &str) -> BatchableBinding {
        BatchableBinding {
            runner: String::new(),
            token: token.to_string(),
            entry: TestEntry {
                flags: Some(flags.to_string()),
                command: None,
                timeout_seconds: None,
            },
        }
    }

    fn composition(selection: &str, join: JoinStyle, reporter: &str) -> BatchComposition {
        BatchComposition {
            selection: selection.to_string(),
            join,
            reporter: reporter.to_string(),
        }
    }

    fn config_with_runner(runner: &str, composition: BatchComposition) -> Config {
        let mut config = vitest_config();
        config.runners.insert(
            runner.to_string(),
            vec!["/bin/sh".to_string(), format!("{runner}.sh")],
        );
        config.batch.insert(runner.to_string(), composition);
        config
    }

    // (C-batch-configured, regex join): the regex join with vitest's built-in
    // default composes exactly today's argv — byte-identical, including the
    // structured reporter flag and the non-capturing OR-join.
    #[test]
    fn regex_join_with_built_in_default_composes_vitest_argv_byte_identically() {
        let planned = plan(
            &vitest_config(),
            "vitest",
            &[
                binding("p_a", "--testNamePattern=p_a"),
                binding("p_b", "--testNamePattern=p_b"),
            ],
            &BatchComposition::vitest_default(),
        )
        .unwrap();

        assert_eq!(
            planned.argv,
            vec![
                "/bin/sh",
                "vitest.sh",
                "--reporter=json",
                "--testNamePattern=((?:p_a)|(?:p_b))"
            ]
        );
        assert_eq!(planned.test_type, "vitest");
    }

    // (C-batch-configured, repeat join): the selection flag appends once per
    // token and the reporter flag comes from the declared composition, not a
    // hardcoded value.
    #[test]
    fn repeat_join_appends_selection_once_per_token() {
        let composition = composition("--var=", JoinStyle::Repeat, "--out=json");
        let config = config_with_runner("clojure", composition.clone());

        let planned = plan(
            &config,
            "clojure",
            &[binding("ns_a", "--var=ns_a"), binding("ns_b", "--var=ns_b")],
            &composition,
        )
        .unwrap();

        assert_eq!(
            planned.argv,
            vec![
                "/bin/sh",
                "clojure.sh",
                "--out=json",
                "--var=ns_a",
                "--var=ns_b"
            ]
        );
        assert_eq!(planned.test_type, "clojure");
    }

    // (C-batch-configured, positional join): bare tokens append as argv
    // entries — the selection prefix is an eligibility notion only, it must
    // not leak into the composed invocation.
    #[test]
    fn positional_join_appends_bare_tokens() {
        let composition = composition("", JoinStyle::Positional, "--out=json");
        let config = config_with_runner("pytest", composition.clone());

        let planned = plan(
            &config,
            "pytest",
            &[binding("ns::a", "ns::a"), binding("ns::b", "ns::b")],
            &composition,
        )
        .unwrap();

        assert_eq!(
            planned.argv,
            vec!["/bin/sh", "pytest.sh", "--out=json", "ns::a", "ns::b"]
        );
        assert_eq!(planned.test_type, "pytest");
    }

    // A runner without a configured argv cannot compose a batched invocation.
    #[test]
    fn plan_errors_when_the_runner_is_missing() {
        let composition = composition("--var=", JoinStyle::Repeat, "--out=json");

        let result = plan(
            &vitest_config(),
            "clojure",
            &[binding("ns_a", "--var=ns_a")],
            &composition,
        );

        assert!(result.is_err());
    }
}
