//! `ah check` command handler: selection input resolution (files / commit
//! range / worktree diff), execution via `check::run_check_with_selection`,
//! and the human-readable report printer.

use crate::check;
use crate::cli::{to_json_envelope_with_ok, EnvelopeKind};
use std::io::Write;
use std::path::Path;

/// Inputs of `ah check` gathered from the CLI, passed as one struct to
/// keep the handler's parameter list small.
pub struct CheckSelection {
    pub changes: Vec<String>,
    pub run_tests: bool,
    pub files: Vec<String>,
    pub all_tests: bool,
    pub base: Option<String>,
    pub head: Option<String>,
    pub json: bool,
}

impl CheckSelection {
    /// Build from the `Command::Check` destructured fields plus `--json`;
    /// keeps the `run()` match arm in main.rs within its line budget.
    pub fn new(
        (changes, run_tests, files, all_tests, base, head): (
            Vec<String>,
            bool,
            Vec<String>,
            bool,
            Option<String>,
            Option<String>,
        ),
        json: bool,
    ) -> Self {
        Self {
            changes,
            run_tests,
            files,
            all_tests,
            base,
            head,
            json,
        }
    }
}

/// Handle `ah check`.
pub fn run_check_command(sel: CheckSelection) -> anyhow::Result<()> {
    let repo_root = std::env::current_dir()?;
    // Selection input (espectacular-0k8): explicit --files wins;
    // then the --base commit range (C-range-diff); otherwise the
    // worktree git diff supplies the changed-file set. Degenerate
    // ranges fall back to the empty set, which runs everything.
    let changed_files = if !sel.files.is_empty() || !sel.run_tests || sel.all_tests {
        sel.files.clone()
    } else if let Some(base) = sel.base.as_deref() {
        let head = sel.head.as_deref().unwrap_or("HEAD");
        changed_files_from_range(&repo_root, base, head)
    } else {
        changed_files_from_git(&repo_root)?
    };
    let report = check::run_check_with_selection(
        &repo_root,
        &sel.changes,
        sel.run_tests,
        &changed_files,
        sel.all_tests,
    )?;
    emit_check_result(&report, sel.run_tests, sel.json)
}

/// Emit the verdict (JSON envelope or human report) and exit per the
/// blocking-finding count. ok must agree with the exit code: blocking
/// findings fail the gate (exit 1), so the envelope reports ok:false —
/// see to_json_envelope_with_ok (evallerina-54f).
fn emit_check_result(report: &check::CheckOutput, run_tests: bool, json: bool) -> ! {
    let has_blocking = has_blocking_findings(report);
    if json {
        println!(
            "{}",
            to_json_envelope_with_ok(EnvelopeKind::Check, report, !has_blocking)
        );
    } else {
        print_check_report(report, run_tests);
    }
    std::io::stdout().flush().unwrap_or_default();
    std::process::exit(if has_blocking { 1 } else { 0 });
}

/// Structural and execution findings fail the gate (exit 1).
fn has_blocking_findings(report: &check::CheckOutput) -> bool {
    report
        .findings
        .iter()
        .any(|f| f.category == "structural" || f.category == "execution")
}

/// Changed files across the commit range <base>..<head> (two-dot snapshot
/// diff, testaruda-jdw5 / C-range-diff), repo-relative. Delegates to
/// `genesis::git::changed_files_between` (espectacular-o77), which also
/// unquotes `core.quotePath` output. Degenerate ranges — an unresolvable
/// ref or an empty diff — yield an empty set, which the Layer-1 fallback
/// runs as a full run (C-range-safe / design D2): the gate must never
/// pass with zero executed tests because of a range it cannot
/// distinguish from "nothing changed".
fn changed_files_from_range(repo_root: &Path, base: &str, head: &str) -> Vec<String> {
    genesis::git::changed_files_between(repo_root, base, head).unwrap_or_default()
}

/// Worktree changed files (staged + unstaged vs HEAD), repo-relative.
/// Delegates to `genesis::git::changed_files` (espectacular-o77): tracked
/// changes against HEAD, untracked excluded while HEAD resolves, with the
/// documented unborn-HEAD fallback. Git failure is an explicit error —
/// the previous silent empty `Vec` degradation is gone by design.
fn changed_files_from_git(repo_root: &Path) -> anyhow::Result<Vec<String>> {
    genesis::git::changed_files(repo_root).map_err(anyhow::Error::from)
}

pub fn print_check_report(report: &check::CheckOutput, run_tests: bool) {
    let total = report.findings.len() + report.quality_findings.len();

    if total == 0 {
        print_clean_verdict(report.summary.passed, run_tests);
        return;
    }

    println!("found {total} issue(s):");
    print_findings(&report.findings);
    print_quality_findings(&report.quality_findings);
    print_summary(report);
}

fn print_clean_verdict(passed: usize, run_tests: bool) {
    if passed == 0 && !run_tests {
        println!("no issues — 0 structural, 0 execution (contract tests skipped; run `ah check --run-tests` to execute)");
    } else if passed == 0 {
        println!("no scenarios to check — 0 passed, 0 findings");
    } else {
        println!("OK — {passed} passed, 0 findings");
    }
}

fn print_findings(findings: &[check::ReportFinding]) {
    for finding in findings {
        let spec = &finding.spec;
        let scenario_id = &finding.scenario.id;
        let kind = &finding.kind;
        let category = &finding.category;
        let msg = finding.message.as_deref().unwrap_or("");
        if msg.is_empty() {
            println!("{category}: {spec}/{scenario_id} — {kind}");
        } else {
            println!("{category}: {spec}/{scenario_id} — {kind}: {msg}");
        }
        if let Some(test) = &finding.test {
            print_tails(test);
        }
    }
}

fn print_tails(test: &crate::runner::TestResult) {
    for (label, tail) in [("stdout", &test.stdout_tail), ("stderr", &test.stderr_tail)] {
        let lines: Vec<&str> = tail.lines().collect();
        for line in lines.iter().take(5) {
            println!("  {label}: {line}");
        }
        if lines.len() > 5 {
            println!("  {label}: ... ({} more lines)", lines.len() - 5);
        }
    }
}

fn print_quality_findings(quality_findings: &[crate::quality::QualityFinding]) {
    if quality_findings.is_empty() {
        return;
    }
    println!();
    for qf in quality_findings {
        println!("quality: {} — {}", qf.kind, qf.message);
        if let Some(kr) = qf.kill_rate {
            println!("  kill_rate: {:.1}%", kr * 100.0);
        }
        if let Some(th) = qf.threshold {
            println!("  threshold: {:.1}%", th * 100.0);
        }
    }
}

fn print_summary(report: &check::CheckOutput) {
    let summary = &report.summary;
    println!();
    println!(
        "summary: {} passed, {} structural, {} execution, {} quality",
        summary.passed,
        summary.structural,
        summary.execution,
        report.quality_findings.len()
    );
    for (kind, count) in &summary.counts_by_kind {
        println!("  {kind}: {count}");
    }
    if let Some(sel) = &report.selection {
        let testaruda = sel
            .testaruda
            .as_ref()
            .map(|t| format!(", {} pruned by testaruda", t.pruned))
            .unwrap_or_default();
        println!(
            "selection: {} — {} selected, {} skipped{}",
            sel.source,
            sel.selected.len(),
            sel.skipped,
            testaruda
        );
    }
}

#[cfg(test)]
mod tests {
    /// espectacular-o77: a git failure must surface as an explicit error
    /// (delegated to genesis::git::changed_files), not a silent empty set.
    #[test]
    fn changed_files_git_failure_is_explicit_error() {
        let dir = tempfile::tempdir().expect("tempdir");
        let result = super::changed_files_from_git(dir.path());
        assert!(
            result.is_err(),
            "git failure must be an explicit error, got {:?}",
            result
        );
    }
}
