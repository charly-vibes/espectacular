//! Batch eligibility: which bindings may join one batched invocation.
//!
//! Purpose: admit only scenario-scoped bindings whose flags are exactly one
//! selection token under their runner's declared batch composition
//! (`[batch.<name>]`, with vitest's built-in default for unconfigured
//! corpora), so attribution never has to give up on a binding that the
//! batched run itself accepted.
//!
//! Responsibilities: recognize `selection + token` flags for all three join
//! styles, reject empty tokens and multi-flag strings on literal joins, and
//! reject regex-join patterns carrying constructs the Rust engine cannot
//! compile.
//!
//! Rationale: correctness never depends on the guard — a false admit
//! surfaces as an attribution fallback and a false reject as a per-binding
//! spawn; every guard error only costs an extra per-binding run.

use crate::config::{BatchComposition, JoinStyle};
use crate::contracts::TestEntry;

/// A binding eligible for batching: one runner-type binding whose flags are
/// exactly a scenario-scoped selection token under its runner's declared
/// batch composition. `runner` names the runner type (the `tests.<type>`
/// contract key) the binding groups under.
#[derive(Debug, Clone)]
pub(crate) struct BatchableBinding {
    pub runner: String,
    pub token: String,
    pub entry: TestEntry,
}

/// One runner's binding is batchable when its flags are exactly
/// `selection + token` with a non-empty token under the runner's declared
/// batch composition, and — for `join = "regex"` only — the pattern carries
/// no JS-only regex constructs (generalize-runner-batched-execution task
/// 2.2, design D4): the Rust regex engine re-matches regex-join patterns
/// against the structured output and cannot compile lookaround or
/// backreferences, while non-regex joins re-match regex-escaped tokens.
/// For literal joins (repeat, positional) the token is one argv value, so a
/// token containing whitespace — a second flag or a malformed selector — is
/// not a single selection token; for regex joins a whitespace is just part
/// of the pattern and stays batchable, as before this change. Correctness
/// never depends on the guard: a false admit surfaces as an attribution
/// fallback, a false reject as a per-binding spawn.
pub(crate) fn batchable(entry: &TestEntry, composition: &BatchComposition) -> Option<String> {
    let flags = entry.flags.as_deref()?;
    let token = if composition.selection.is_empty() {
        flags
    } else {
        flags.strip_prefix(&composition.selection)?
    };
    if token.is_empty() {
        return None;
    }
    let token_is_literal = matches!(composition.join, JoinStyle::Repeat | JoinStyle::Positional);
    if token_is_literal && token.chars().any(char::is_whitespace) {
        return None;
    }
    match composition.join {
        JoinStyle::Regex if has_js_only_constructs(token) => None,
        _ => Some(token.to_string()),
    }
}

/// Detect regex constructs the Rust regex engine cannot compile: lookaround
/// (`(?=` `(?!` `(?<=` `(?<!`) and backreferences (`\1`–`\9`, `\k<name>`).
/// Escape-aware: `\(?=` is a literal paren, not a lookahead; `\n` is a
/// newline escape, not a backreference; `(?<name>` is a named group, not a
/// lookbehind. Conservative in the safe direction — a false positive costs
/// only a per-binding spawn, a false negative would break attribution.
fn has_js_only_constructs(pattern: &str) -> bool {
    let bytes = pattern.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => {
                if i + 1 < bytes.len() {
                    let next = bytes[i + 1];
                    // Backreference: \1–\9 (not \0, the NUL escape) and
                    // named backreference \k.
                    if (next.is_ascii_digit() && next != b'0') || next == b'k' {
                        return true;
                    }
                }
                i += 2; // skip the escaped character
            }
            b'(' if i + 2 < bytes.len() && bytes[i + 1] == b'?' => {
                let lookaround = match bytes[i + 2] {
                    b'=' | b'!' => true, // (?= / (?! lookaheads
                    b'<' => i + 3 < bytes.len() && (bytes[i + 3] == b'=' || bytes[i + 3] == b'!'), // (?<= / (?<! lookbehinds; (?<name> is a named group
                    _ => false, // (?P<name>, (?:, (?flags — dual-engine
                };
                if lookaround {
                    return true;
                }
                i += 1;
            }
            _ => i += 1,
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::batchable;
    use crate::config::{BatchComposition, JoinStyle};
    use crate::contracts::TestEntry;

    fn composition(selection: &str, join: JoinStyle) -> BatchComposition {
        BatchComposition {
            selection: selection.to_string(),
            join,
            reporter: "--reporter=json".to_string(),
        }
    }

    fn entry(flags: Option<&str>) -> TestEntry {
        TestEntry {
            flags: flags.map(str::to_string),
            command: None,
            timeout_seconds: None,
        }
    }

    // Eligibility under vitest's built-in default composition (design D2):
    // only exact `--testNamePattern=<regex>` flags batch.
    #[test]
    fn batchable_built_in_default_recognizes_only_pattern_scoped_flags() {
        let vitest = composition("--testNamePattern=", JoinStyle::Regex);
        assert_eq!(
            batchable(&entry(Some("--testNamePattern=p_a")), &vitest).unwrap(),
            "p_a"
        );
        assert!(batchable(&entry(Some("src/ui.test.ts")), &vitest).is_none());
        assert!(batchable(&entry(Some("--testNamePattern=")), &vitest).is_none());
        assert!(batchable(&entry(None), &vitest).is_none());
    }

    // batch-runner-spawns task 1.4: JS-only regex constructs (lookaround,
    // backreferences) cannot compile under the Rust regex engine ah uses for
    // attribution — such bindings are excluded from regex-join batching at
    // eligibility time and keep per-binding spawns instead of paying a
    // batched run plus an attribution fallback re-run.
    #[test]
    fn batchable_built_in_default_rejects_js_only_regex_constructs() {
        let vitest = composition("--testNamePattern=", JoinStyle::Regex);
        let js_only = [
            "p_(?=b)",     // lookahead
            "p_(?!b)",     // negative lookahead
            "(?<=b)p",     // lookbehind
            "(?<!b)p",     // negative lookbehind
            "(p_a)\\1",    // backreference
            "(p_a)\\k<g>", // named backreference
            "p_\\9",       // high backreference
        ];
        for pattern in js_only {
            assert!(
                batchable(
                    &entry(Some(&format!("--testNamePattern={pattern}"))),
                    &vitest
                )
                .is_none(),
                "JS-only pattern must not batch: {pattern}"
            );
        }
    }

    // Constructs that LOOK JS-only but are legal in both engines (or escaped
    // literals) must stay batchable — the guard is conservative but not
    // overbroad.
    #[test]
    fn batchable_built_in_default_keeps_dual_engine_constructs() {
        let vitest = composition("--testNamePattern=", JoinStyle::Regex);
        let dual_engine = [
            "p_a|p_b",       // alternation
            "p_\\d+",        // digit class
            "p_\\n",         // escaped letter (not a backref)
            "p_\\0",         // NUL escape, not backreference \0
            "(p_a)(p_b)",    // capturing groups
            "(?P<name>p_a)", // Rust named group
            "(?<name>p_a)",  // named group (not lookbehind)
            "\\(\\?=",       // escaped parens + equals: literal text
        ];
        for pattern in dual_engine {
            assert!(
                batchable(
                    &entry(Some(&format!("--testNamePattern={pattern}"))),
                    &vitest
                )
                .is_some(),
                "dual-engine pattern must stay batchable: {pattern}"
            );
        }
    }

    // ---- generalize-runner-batched-execution task 2.1 ----
    // Eligibility generalizes to batchable(entry, composition) (design D4):
    // single selection token per declared prefix for all three join styles.

    // (C-batch-threshold, eligibility clause): bindings whose flags are
    // exactly `selection + token` with a non-empty token admit a token under
    // every join style; positional joins may declare an empty selection and
    // carry bare tokens.
    #[test]
    fn batchable_admits_single_selection_token_per_join_style() {
        let regex = composition("--testNamePattern=", JoinStyle::Regex);
        let repeat = composition("--var=", JoinStyle::Repeat);
        let positional_prefixed = composition("src/", JoinStyle::Positional);
        let positional_bare = composition("", JoinStyle::Positional);

        assert_eq!(
            batchable(&entry(Some("--testNamePattern=p_a")), &regex).unwrap(),
            "p_a"
        );
        assert_eq!(
            batchable(&entry(Some("--var=ns_a")), &repeat).unwrap(),
            "ns_a"
        );
        assert_eq!(
            batchable(&entry(Some("src/ui.rs")), &positional_prefixed).unwrap(),
            "ui.rs"
        );
        assert_eq!(
            batchable(&entry(Some("ns::a")), &positional_bare).unwrap(),
            "ns::a"
        );
    }

    // (C-unbatched-unchanged, eligibility clause): flags that are not exactly
    // one selection token under the runner's rule keep per-binding spawns —
    // two tokens under a repeat join, a foreign flag under a regex join, and
    // flags missing the declared prefix.
    #[test]
    fn batchable_rejects_non_token_flags_for_every_join_style() {
        let regex = composition("--testNamePattern=", JoinStyle::Regex);
        let repeat = composition("--var=", JoinStyle::Repeat);
        let positional = composition("src/", JoinStyle::Positional);

        assert!(batchable(&entry(Some("src/ui.test.ts")), &regex).is_none());
        assert!(batchable(&entry(Some("--var=ns_a --var=ns_b")), &repeat).is_none());
        assert!(batchable(&entry(Some("--other=ns_a")), &repeat).is_none());
        assert!(batchable(&entry(Some("ui.rs")), &positional).is_none());
    }

    // A repeat/positional token is one argv value: whitespace means a second
    // flag or a malformed selector, not a single selection token. Regex
    // tokens are patterns instead, where a whitespace is legitimately part
    // of the matched test name — admitting it keeps vitest byte-identical
    // (C-unbatched-unchanged).
    #[test]
    fn batchable_rejects_whitespace_tokens_for_literal_joins_only() {
        let repeat = composition("--var ", JoinStyle::Repeat);
        let positional = composition("", JoinStyle::Positional);
        let regex = composition("--testNamePattern=", JoinStyle::Regex);

        assert!(batchable(&entry(Some("--var ns_a --var ns_b")), &repeat).is_none());
        assert!(batchable(&entry(Some("a b")), &positional).is_none());
        assert_eq!(
            batchable(&entry(Some("--testNamePattern=foo bar")), &regex).unwrap(),
            "foo bar"
        );
    }

    // eo0 ro5u LOW-5: the whitespace rule covers unicode whitespace and
    // trailing whitespace too; a single space-delimited token stays
    // batchable; multi-byte UTF-8 strips safely on char boundaries.
    #[test]
    fn batchable_literal_token_edges() {
        let repeat_space = composition("--var ", JoinStyle::Repeat);
        let repeat_nbsp = composition("--var\u{a0}", JoinStyle::Repeat);
        let regex = composition("--testNamePattern=", JoinStyle::Regex);

        assert_eq!(
            batchable(&entry(Some("--var ns_a")), &repeat_space).unwrap(),
            "ns_a"
        );
        assert!(batchable(&entry(Some("--var\u{a0}ns_a ")), &repeat_nbsp).is_none());
        assert_eq!(
            batchable(&entry(Some("--testNamePattern=p_é")), &regex).unwrap(),
            "p_é"
        );
    }

    // An empty token admits nothing under any join style (a prefix-only flag
    // would match every test in the structured output and falsify nothing).
    #[test]
    fn batchable_rejects_empty_tokens_for_every_join_style() {
        for composition in [
            composition("--testNamePattern=", JoinStyle::Regex),
            composition("--var=", JoinStyle::Repeat),
            composition("", JoinStyle::Positional),
        ] {
            assert!(batchable(&entry(Some("")), &composition).is_none());
            assert!(batchable(&entry(None), &composition).is_none());
        }
        assert!(batchable(
            &entry(Some("--var=")),
            &composition("--var=", JoinStyle::Repeat)
        )
        .is_none());
    }

    // The JS-only regex guard exists because regex-join attribution re-matches
    // patterns with the Rust regex engine; repeat and positional joins
    // re-match regex-escaped tokens instead, so lookarounds and
    // backreferences are legal there.
    #[test]
    fn js_only_regex_guard_applies_only_to_regex_join() {
        let pattern = "--testNamePattern=p_(?=b)";
        assert!(batchable(
            &entry(Some(pattern)),
            &composition("--testNamePattern=", JoinStyle::Regex)
        )
        .is_none());
        assert_eq!(
            batchable(
                &entry(Some(pattern)),
                &composition("--testNamePattern=", JoinStyle::Repeat)
            )
            .unwrap(),
            "p_(?=b)"
        );
        assert_eq!(
            batchable(
                &entry(Some(pattern)),
                &composition("--testNamePattern=", JoinStyle::Positional)
            )
            .unwrap(),
            "p_(?=b)"
        );
    }
}
