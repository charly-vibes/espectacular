use assert_cmd::Command;
use serde_json::Value;
use std::fs;

use crate::data_from_envelope;
use crate::git_commit_all;
use crate::schema::assert_schema_valid;
use crate::write_executable;

// ── batched vitest bindings (batch-runner-spawns, GH#40) ─────────────────────

// Fixture: a repo with vitest-bound contracts (scenario-scoped
// `--testNamePattern=p_<id>`, the tambor shape — pattern-scoped, no file
// notion) plus a vitest shim that appends one line per invocation to
// `invocations.log` and emits the vitest JSON-reporter shape with each test's
// declared status, so per-contract attribution from structured output is
// exercisable. A status of `None` omits the test from the report entirely
// (matched-zero shape).
pub fn vitest_pattern_repo_with(statuses: &[(&str, Option<&str>)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path();
    fs::create_dir_all(repo.join("openspec/specs/ui")).unwrap();
    fs::create_dir_all(repo.join(".espectacular/ui")).unwrap();

    let mut spec = String::from("# Capability: ui\n\n");
    let mut assertions: Vec<String> = Vec::new();
    let mut declared = 0usize;
    for (id, status) in statuses.iter() {
        spec.push_str(&format!(
            "#### Scenario: {id}\n- **WHEN** vitest runs\n- **THEN** it passes\n\n"
        ));
        fs::write(
            repo.join(format!(".espectacular/ui/{id}.toml")),
            format!(
                "id = \"{id}\"\ndescription = \"\"\narchetype = \"PF\"\nstatus = \"active\"\nsuperseded_by = \"\"\nauthored_with = \"0.1.0\"\n\n[[tests.vitest]]\nflags = \"--testNamePattern=p_{id}\"\n"
            ),
        )
        .unwrap();
        if let Some(status) = status {
            declared += 1;
            assertions.push(format!(
                r#"{{"ancestorTitles": [], "fullName": "p_{id}", "status": "{status}", "title": "{id}"}}"#
            ));
        }
    }
    let assertions = assertions.join(", ");
    fs::write(repo.join("openspec/specs/ui/spec.md"), spec).unwrap();
    fs::write(
        repo.join(".espectacular/config.toml"),
        concat!(
            "tool_version = \"",
            env!("CARGO_PKG_VERSION"),
            "\"\n\n[paths]\nspecs = \"openspec/specs\"\nchanges = \"openspec/changes\"\n\n[runners]\nvitest = [\"/bin/sh\", \"vitest.sh\"]\n"
        ),
    )
    .unwrap();

    let json = format!(
        r#"{{"numTotalTests": {declared}, "numPassedTests": {declared}, "numFailedTests": 0, "success": true, "testResults": [{{"name": "src/ui.test.ts", "status": "passed", "assertionResults": [{assertions}]}}]}}"#
    );
    write_executable(
        &repo.join("vitest.sh"),
        &format!("printf '%s\\n' \"$*\" >> invocations.log\ncat <<'JSON'\n{json}\nJSON\n"),
    );
    git_commit_all(repo);

    dir
}

pub fn vitest_pattern_repo(n: usize) -> tempfile::TempDir {
    let statuses: Vec<(String, Option<&str>)> = (1..=n)
        .map(|i| (format!("spawn-{i}"), Some("passed")))
        .collect();
    let statuses: Vec<(&str, Option<&str>)> =
        statuses.iter().map(|(id, s)| (id.as_str(), *s)).collect();
    vitest_pattern_repo_with(&statuses)
}

// batch-runner-spawns task 1.1 (GH#40): above the batching threshold, all
// pattern-scoped vitest bindings share ONE runner invocation instead of one
// spawn per contract; per-contract verdicts still come from the structured
// output, so the summary and findings are unchanged.

#[test]
fn ah_check_batched_vitest_bindings_spawn_one_invocation_above_threshold() {
    let repo = vitest_pattern_repo(9);
    let assert = Command::cargo_bin("ah")
        .unwrap()
        .current_dir(repo.path())
        .args(["check", "--run-tests", "--json"])
        .assert()
        .success();

    let output: Value = serde_json::from_slice(&assert.get_output().stdout).unwrap();
    let data = data_from_envelope(&output);
    assert_schema_valid(&output);
    assert_eq!(
        data["findings"],
        Value::Array(vec![]),
        "batched run must attribute per-contract verdicts from structured output"
    );
    assert_eq!(data["summary"]["passed"], 9);

    let log = fs::read_to_string(repo.path().join("invocations.log")).unwrap();
    let invocations = log.lines().filter(|l| !l.trim().is_empty()).count();
    assert_eq!(
        invocations, 1,
        "9 above-threshold vitest bindings must share 1 runner invocation; log:\n{log}"
    );
}

// batch-runner-spawns task 1.4: a JS-only-regex binding (lookahead — Rust
// regex cannot compile it) is excluded from batching at eligibility time and
// keeps its own per-binding spawn: 10 bindings → 1 batched invocation (9
// patterns, no lookahead) + 1 per-binding invocation carrying the lookahead.

#[test]
fn ah_check_js_only_pattern_binding_runs_per_binding_alongside_batch() {
    let repo = vitest_pattern_repo(10);
    fs::write(
        repo.path().join(".espectacular/ui/spawn-1.toml"),
        concat!(
            "id = \"spawn-1\"\ndescription = \"\"\narchetype = \"PF\"\nstatus = \"active\"\n",
            "superseded_by = \"\"\nauthored_with = \"0.1.0\"\n\n[[tests.vitest]]\n",
            "flags = \"--testNamePattern=p_spawn-(?=1)\"\n"
        ),
    )
    .unwrap();

    let assert = Command::cargo_bin("ah")
        .unwrap()
        .current_dir(repo.path())
        .args(["check", "--run-tests", "--json"])
        .assert()
        .success();

    let output: Value = serde_json::from_slice(&assert.get_output().stdout).unwrap();
    let data = data_from_envelope(&output);
    assert_schema_valid(&output);
    assert_eq!(data["findings"], Value::Array(vec![]));
    assert_eq!(data["summary"]["passed"], 10);

    let log = fs::read_to_string(repo.path().join("invocations.log")).unwrap();
    let lines: Vec<&str> = log.lines().filter(|l| !l.trim().is_empty()).collect();
    assert_eq!(
        lines.len(),
        2,
        "1 batched + 1 per-binding spawn expected; log:\n{log}"
    );
    let per_binding = lines.iter().filter(|l| l.contains("(?=")).count();
    assert_eq!(
        per_binding, 1,
        "exactly one per-binding invocation must carry the lookahead; log:\n{log}"
    );
}

// Fixture: a repo with a configured non-vitest runner (`clojure`, the
// generalize-runner-batched-execution task 4.1 shape). The top-level
// `[batch.clojure]` section opts the runner into batching: `--var=` selection
// prefix, `repeat` join, `--out=json` structured reporter. The shim appends
// one line per invocation to `invocations.log` and emits the jest-compatible
// JSON-reporter shape with each test's declared status (fullName = the test
// name `ns_p_<id>`). A status of `None` omits the test from the report
// entirely (matched-zero shape); the special status `"garbage"` makes the
// shim emit non-JSON output instead (unparseable-report shape).
pub fn non_vitest_batch_repo_with(statuses: &[(&str, Option<&str>)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path();
    fs::create_dir_all(repo.join("openspec/specs/ui")).unwrap();
    fs::create_dir_all(repo.join(".espectacular/ui")).unwrap();

    let mut spec = String::from("# Capability: ui\n\n");
    let mut assertions: Vec<String> = Vec::new();
    let mut declared = 0usize;
    for (id, status) in statuses.iter() {
        spec.push_str(&format!(
            "#### Scenario: {id}\n- **WHEN** clojure runs\n- **THEN** it passes\n\n"
        ));
        fs::write(
            repo.join(format!(".espectacular/ui/{id}.toml")),
            format!(
                "id = \"{id}\"\ndescription = \"\"\narchetype = \"PF\"\nstatus = \"active\"\nsuperseded_by = \"\"\nauthored_with = \"0.1.0\"\n\n[[tests.clojure]]\nflags = \"--var=ns_p_{id}\"\n"
            ),
        )
        .unwrap();
        if let Some(status) = status {
            if *status != "garbage" {
                declared += 1;
                assertions.push(format!(
                    r#"{{"ancestorTitles": [], "fullName": "ns_p_{id}", "status": "{status}", "title": "{id}"}}"#
                ));
            }
        }
    }
    let assertions = assertions.join(", ");
    fs::write(repo.join("openspec/specs/ui/spec.md"), spec).unwrap();
    fs::write(
        repo.join(".espectacular/config.toml"),
        concat!(
            "tool_version = \"",
            env!("CARGO_PKG_VERSION"),
            "\"\n\n[paths]\nspecs = \"openspec/specs\"\nchanges = \"openspec/changes\"\n\n[runners]\nclojure = [\"/bin/sh\", \"clojure.sh\"]\n\n[batch.clojure]\nselection = \"--var=\"\njoin = \"repeat\"\nreporter = \"--out=json\"\n"
        ),
    )
    .unwrap();

    let json = format!(
        r#"{{"numTotalTests": {declared}, "numPassedTests": {declared}, "numFailedTests": 0, "success": true, "testResults": [{{"name": "src/ui.clj", "status": "passed", "assertionResults": [{assertions}]}}]}}"#
    );
    write_executable(
        &repo.join("clojure.sh"),
        &format!("printf '%s\\n' \"$*\" >> invocations.log\ncat <<'JSON'\n{json}\nJSON\n"),
    );
    git_commit_all(repo);

    dir
}

// Fixture: a repo with vitest-bound contracts whose binding flags are
// `--grep=p_<id>` — the generalize-runner-batched-execution task 4.4 shape
// where an explicit `[batch.vitest]` section overrides the built-in default
// (`--testNamePattern=` selection, `regex` join, `--reporter=json` reporter)
// with `--grep=` selection, `repeat` join, `--out=json` reporter. The shim
// logs one line per invocation and emits the jest-compatible JSON shape with
// each test's declared status.
pub fn vitest_grep_override_repo(statuses: &[(&str, Option<&str>)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path();
    fs::create_dir_all(repo.join("openspec/specs/ui")).unwrap();
    fs::create_dir_all(repo.join(".espectacular/ui")).unwrap();

    let mut spec = String::from("# Capability: ui\n\n");
    let mut assertions: Vec<String> = Vec::new();
    let mut declared = 0usize;
    for (id, status) in statuses.iter() {
        spec.push_str(&format!(
            "#### Scenario: {id}\n- **WHEN** vitest runs\n- **THEN** it passes\n\n"
        ));
        fs::write(
            repo.join(format!(".espectacular/ui/{id}.toml")),
            format!(
                "id = \"{id}\"\ndescription = \"\"\narchetype = \"PF\"\nstatus = \"active\"\nsuperseded_by = \"\"\nauthored_with = \"0.1.0\"\n\n[[tests.vitest]]\nflags = \"--grep=p_{id}\"\n"
            ),
        )
        .unwrap();
        if let Some(status) = status {
            declared += 1;
            assertions.push(format!(
                r#"{{"ancestorTitles": [], "fullName": "p_{id}", "status": "{status}", "title": "{id}"}}"#
            ));
        }
    }
    let assertions = assertions.join(", ");
    fs::write(repo.join("openspec/specs/ui/spec.md"), spec).unwrap();
    fs::write(
        repo.join(".espectacular/config.toml"),
        concat!(
            "tool_version = \"",
            env!("CARGO_PKG_VERSION"),
            "\"\n\n[paths]\nspecs = \"openspec/specs\"\nchanges = \"openspec/changes\"\n\n[runners]\nvitest = [\"/bin/sh\", \"vitest.sh\"]\n\n[batch.vitest]\nselection = \"--grep=\"\njoin = \"repeat\"\nreporter = \"--out=json\"\n"
        ),
    )
    .unwrap();

    let json = format!(
        r#"{{"numTotalTests": {declared}, "numPassedTests": {declared}, "numFailedTests": 0, "success": true, "testResults": [{{"name": "src/ui.test.ts", "status": "passed", "assertionResults": [{assertions}]}}]}}"#
    );
    write_executable(
        &repo.join("vitest.sh"),
        &format!("printf '%s\\n' \"$*\" >> invocations.log\ncat <<'JSON'\n{json}\nJSON\n"),
    );
    git_commit_all(repo);

    dir
}

// generalize-runner-batched-execution task 4.1 (C-batch-configured, e2e): a
// runner with an explicit `[batch.<runner>]` section and more than 8
// single-selection-token bindings composes ONE invocation, joined per the
// configured `repeat` selection/join/reporter triple — not vitest's
// built-in `--testNamePattern=`/`--reporter=json` shape.
#[test]
fn ah_check_configured_non_vitest_runner_batches_into_one_invocation() {
    let statuses: Vec<(String, Option<&str>)> = (1..=9)
        .map(|i| (format!("spawn-{i}"), Some("passed")))
        .collect();
    let statuses: Vec<(&str, Option<&str>)> =
        statuses.iter().map(|(id, s)| (id.as_str(), *s)).collect();
    let repo = non_vitest_batch_repo_with(&statuses);

    let assert = Command::cargo_bin("ah")
        .unwrap()
        .current_dir(repo.path())
        .args(["check", "--run-tests", "--json"])
        .assert()
        .success();

    let output: Value = serde_json::from_slice(&assert.get_output().stdout).unwrap();
    let data = data_from_envelope(&output);
    assert_schema_valid(&output);
    assert_eq!(
        data["findings"],
        Value::Array(vec![]),
        "batched run must attribute per-contract verdicts from structured output"
    );
    assert_eq!(data["summary"]["passed"], 9);

    let log = fs::read_to_string(repo.path().join("invocations.log")).unwrap();
    let lines: Vec<&str> = log.lines().filter(|l| !l.trim().is_empty()).collect();
    assert_eq!(
        lines.len(),
        1,
        "9 configured clojure bindings must share 1 runner invocation; log:\n{log}"
    );
    let batched = lines[0];
    assert!(
        batched.contains("--out=json"),
        "configured reporter flag must be present on the batched invocation; log:\n{log}"
    );
    assert!(
        batched.contains("--var=ns_p_spawn-1") && batched.contains("--var=ns_p_spawn-9"),
        "repeat join must repeat the selection prefix per token; log:\n{log}"
    );
    assert!(
        !batched.contains("--reporter=json") && !batched.contains("--testNamePattern="),
        "non-vitest runner must not inherit vitest's built-in batch shape; log:\n{log}"
    );
}

// generalize-runner-batched-execution task 4.1 (C-batch-attribution, e2e): in
// a configured non-vitest batched run, a failed test fails ONLY its own
// contract — per-contract verdicts come from the jest-compatible JSON
// report, and the batched invocation still runs exactly once with no
// fallback re-runs.
#[test]
fn ah_check_configured_non_vitest_batch_attributes_failed_contract() {
    let statuses: Vec<(String, Option<&str>)> = (1..=9)
        .map(|i| {
            let id = format!("spawn-{i}");
            let status = if i == 3 { "failed" } else { "passed" };
            (id, Some(status))
        })
        .collect();
    let statuses: Vec<(&str, Option<&str>)> =
        statuses.iter().map(|(id, s)| (id.as_str(), *s)).collect();
    let repo = non_vitest_batch_repo_with(&statuses);

    let assert = Command::cargo_bin("ah")
        .unwrap()
        .current_dir(repo.path())
        .args(["check", "--run-tests", "--json"])
        .assert()
        .failure();

    let output: Value = serde_json::from_slice(&assert.get_output().stdout).unwrap();
    let data = data_from_envelope(&output);
    assert_schema_valid(&output);

    let findings = data["findings"].as_array().unwrap();
    let failing: Vec<_> = findings
        .iter()
        .filter(|f| f["kind"] == "test-failing")
        .collect();
    assert_eq!(failing.len(), 1, "only the failed test's contract fails");
    assert_eq!(failing[0]["scenario"]["id"], "spawn-3");
    assert_eq!(failing[0]["test"]["type"], "clojure");
    assert_eq!(data["summary"]["passed"], 8);

    let log = fs::read_to_string(repo.path().join("invocations.log")).unwrap();
    let invocations = log.lines().filter(|l| !l.trim().is_empty()).count();
    assert_eq!(
        invocations, 1,
        "attribution must come from the structured report, no fallback re-runs; log:\n{log}"
    );
}

// generalize-runner-batched-execution task 4.1 (C-batch-matched-zero, e2e):
// in a configured non-vitest batched run, a binding whose test is absent
// from the structured report emits no-tests-ran even though the batched
// invocation exited zero — the batch exit code never covers a contract.
#[test]
fn ah_check_configured_non_vitest_batch_matched_zero_emits_no_tests_ran() {
    let statuses: Vec<(String, Option<&str>)> = (1..=9)
        .map(|i| {
            let id = format!("spawn-{i}");
            // spawn-7's test is absent from the report entirely.
            let status = if i == 7 { None } else { Some("passed") };
            (id, status)
        })
        .collect();
    let statuses: Vec<(&str, Option<&str>)> =
        statuses.iter().map(|(id, s)| (id.as_str(), *s)).collect();
    let repo = non_vitest_batch_repo_with(&statuses);

    let assert = Command::cargo_bin("ah")
        .unwrap()
        .current_dir(repo.path())
        .args(["check", "--run-tests", "--json"])
        .assert()
        .failure();

    let output: Value = serde_json::from_slice(&assert.get_output().stdout).unwrap();
    let data = data_from_envelope(&output);
    assert_schema_valid(&output);

    let findings = data["findings"].as_array().unwrap();
    let no_tests: Vec<_> = findings
        .iter()
        .filter(|f| f["kind"] == "no-tests-ran")
        .collect();
    assert_eq!(no_tests.len(), 1, "matched-zero contract must be flagged");
    assert_eq!(no_tests[0]["scenario"]["id"], "spawn-7");
    assert_eq!(data["summary"]["passed"], 8);
    assert_eq!(data["summary"]["counts_by_kind"]["no-tests-ran"], 1);

    let log = fs::read_to_string(repo.path().join("invocations.log")).unwrap();
    let invocations = log.lines().filter(|l| !l.trim().is_empty()).count();
    assert_eq!(
        invocations, 1,
        "matched-zero must not trigger per-binding re-runs; log:\n{log}"
    );
}

// generalize-runner-batched-execution task 4.1 (C-batch-fallback, e2e): a
// configured non-vitest batched invocation whose structured output is
// unparseable emits a warning-severity batch-fallback finding per affected
// scenario and re-runs every binding per-contract with exit-code verdicts.
#[test]
fn ah_check_configured_non_vitest_batch_unparseable_output_falls_back_per_binding() {
    let statuses: Vec<(String, Option<&str>)> = (1..=9)
        .map(|i| (format!("spawn-{i}"), Some("garbage")))
        .collect();
    let statuses: Vec<(&str, Option<&str>)> =
        statuses.iter().map(|(id, s)| (id.as_str(), *s)).collect();
    let repo = non_vitest_batch_repo_with(&statuses);
    // The batched invocation (only it carries --out=json) emits garbage;
    // per-binding invocations exit zero silently.
    write_executable(
        &repo.path().join("clojure.sh"),
        concat!(
            "#!/bin/sh\n",
            "printf '%s\\n' \"$*\" >> invocations.log\n",
            "case \"$*\" in *--out=json*) printf 'not json\\n' ;; *) exit 0 ;; esac\n"
        ),
    );

    let assert = Command::cargo_bin("ah")
        .unwrap()
        .current_dir(repo.path())
        .args(["check", "--run-tests", "--json"])
        .assert()
        .success();

    let output: Value = serde_json::from_slice(&assert.get_output().stdout).unwrap();
    let data = data_from_envelope(&output);
    assert_schema_valid(&output);

    // Per-binding re-runs are authoritative: all 9 pass via exit-code verdicts.
    assert_eq!(data["summary"]["passed"], 9);
    assert_eq!(data["summary"]["counts_by_kind"].get("test-failing"), None);

    // Named, non-gating signal: one warning-severity batch-fallback finding
    // per affected scenario, message carrying the reason.
    let findings = data["findings"].as_array().unwrap();
    let fallbacks: Vec<_> = findings
        .iter()
        .filter(|f| f["kind"] == "batch-fallback")
        .collect();
    assert_eq!(fallbacks.len(), 9, "one signal per affected binding");
    for f in &fallbacks {
        assert_eq!(f["severity"], "warning");
        assert_eq!(f["category"], "warning");
        let message = f["message"].as_str().unwrap();
        assert!(
            message.contains("unparseable"),
            "signal must name the reason: {message}"
        );
    }
    let ids: std::collections::BTreeSet<&str> = fallbacks
        .iter()
        .map(|f| f["scenario"]["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids.len(), 9, "every scenario is covered by a signal");

    // 1 batched invocation + 9 per-binding re-runs.
    let log = fs::read_to_string(repo.path().join("invocations.log")).unwrap();
    let invocations = log.lines().filter(|l| !l.trim().is_empty()).count();
    assert_eq!(invocations, 10, "batch + 9 re-runs; log:\n{log}");
}

// generalize-runner-batched-execution task 4.4 (C-batch-override, e2e): an
// explicit `[batch.vitest]` section overrides vitest's built-in default —
// the batched invocation is composed with the configured selection/join/
// reporter (`--grep=` repeated, `--out=json`), never the built-in
// `--testNamePattern=`/`--reporter=json` shape.
#[test]
fn ah_check_explicit_vitest_batch_config_overrides_built_in_default() {
    let statuses: Vec<(String, Option<&str>)> = (1..=9)
        .map(|i| (format!("spawn-{i}"), Some("passed")))
        .collect();
    let statuses: Vec<(&str, Option<&str>)> =
        statuses.iter().map(|(id, s)| (id.as_str(), *s)).collect();
    let repo = vitest_grep_override_repo(&statuses);

    let assert = Command::cargo_bin("ah")
        .unwrap()
        .current_dir(repo.path())
        .args(["check", "--run-tests", "--json"])
        .assert()
        .success();

    let output: Value = serde_json::from_slice(&assert.get_output().stdout).unwrap();
    let data = data_from_envelope(&output);
    assert_schema_valid(&output);
    assert_eq!(
        data["findings"],
        Value::Array(vec![]),
        "batched run must attribute per-contract verdicts from structured output"
    );
    assert_eq!(data["summary"]["passed"], 9);

    let log = fs::read_to_string(repo.path().join("invocations.log")).unwrap();
    let lines: Vec<&str> = log.lines().filter(|l| !l.trim().is_empty()).collect();
    assert_eq!(
        lines.len(),
        1,
        "9 vitest bindings must share 1 overridden-config invocation; log:\n{log}"
    );
    let batched = lines[0];
    assert!(
        batched.contains("--out=json"),
        "configured reporter flag must replace the built-in --reporter=json; log:\n{log}"
    );
    assert!(
        batched.contains("--grep=p_spawn-1") && batched.contains("--grep=p_spawn-9"),
        "repeat join must repeat the configured selection prefix per token; log:\n{log}"
    );
    assert!(
        !batched.contains("--reporter=json") && !batched.contains("--testNamePattern="),
        "the override must replace the built-in vitest batch shape entirely; log:\n{log}"
    );
}

// batch-runner-spawns task 2.1 (C-batch-attribution, e2e): in a batched run,
// a failed test matched by one binding's pattern fails ONLY that contract —
// the batched exit code never leaks into other bindings' verdicts.
#[test]
fn ah_check_below_threshold_vitest_bindings_keep_per_binding_spawns() {
    let repo = vitest_pattern_repo(3);
    let assert = Command::cargo_bin("ah")
        .unwrap()
        .current_dir(repo.path())
        .args(["check", "--run-tests", "--json"])
        .assert()
        .success();

    let output: Value = serde_json::from_slice(&assert.get_output().stdout).unwrap();
    let data = data_from_envelope(&output);
    assert_schema_valid(&output);
    assert_eq!(data["findings"], Value::Array(vec![]));
    assert_eq!(data["summary"]["passed"], 3);

    let log = fs::read_to_string(repo.path().join("invocations.log")).unwrap();
    let invocations = log.lines().filter(|l| !l.trim().is_empty()).count();
    assert_eq!(
        invocations, 3,
        "below-threshold bindings keep one spawn per contract; log:\n{log}"
    );
}
