//! Per-section validation helpers for `Config::validate`.
//!
//! Each helper owns one config section's checks so `validate` itself stays a
//! flat sequence of calls. Message text, field names, and emission order match
//! the pre-split single-function validator exactly.

use genesis::config::ConfigValidation;

use super::{BatchComposition, JoinStyle};

/// Push an error when a `[batch.<name>]` composition's selection prefix
/// cannot delimit a token (generalize-runner-batched-execution ro5u HIGH-1):
/// the eligibility rule admits flags exactly `selection + token`, so a
/// selection that is empty for a flag join, or that ends inside a longer
/// flag name (e.g. selection `--var` also matching `--variable=x`), would
/// mis-parse tokens and let an unanchored literal rematch inherit another
/// test's verdict — a direction misconfiguration must never take.
pub(super) fn batch_composition(
    name: &str,
    composition: &BatchComposition,
    results: &mut Vec<ConfigValidation>,
) {
    let field = format!("batch.{name}.selection");
    if composition.selection.is_empty() {
        require_positional_for_empty_selection(composition, field, results);
    } else {
        require_token_delimiter(composition, field, results);
    }
    // An empty reporter flag would compose a batched invocation without the
    // structured output the attribution contract needs — every run would
    // burn a batched attempt plus per-binding re-runs for a typo detectable
    // at load (eo0 ro5u cycle-3 MED-3).
    if composition.reporter.is_empty() {
        results.push(ConfigValidation::error(
            format!("batch.{name}.reporter"),
            "reporter must be non-empty: the structured reporter flag enables per-contract attribution"
                .to_string(),
        ));
    }
}

/// An empty selection composes bare tokens; only positional joins do that.
fn require_positional_for_empty_selection(
    composition: &BatchComposition,
    field: String,
    results: &mut Vec<ConfigValidation>,
) {
    if composition.join != JoinStyle::Positional {
        results.push(ConfigValidation::error(
            field,
            "only positional joins take an empty selection; this join needs a selection-flag prefix"
                .to_string(),
        ));
    }
}

/// The selection prefix must end at a token boundary: a prefix ending inside
/// a longer flag name (e.g. `--var` also matching `--variable=x`) mis-parses
/// tokens and lets an unanchored literal rematch inherit another test's
/// verdict — a direction misconfiguration must never take.
fn require_token_delimiter(
    composition: &BatchComposition,
    field: String,
    results: &mut Vec<ConfigValidation>,
) {
    if composition
        .selection
        .chars()
        .last()
        .is_some_and(char::is_alphanumeric)
    {
        results.push(ConfigValidation::error(
            field,
            format!(
                "selection must end with a token delimiter (e.g. '=' or ' '), not inside a longer flag name: {}",
                composition.selection
            ),
        ));
    }
}

/// Push an error when a `[paths]` field is empty or escapes the repo root.
pub(super) fn path_field(field: &str, value: &str, results: &mut Vec<ConfigValidation>) {
    if value.is_empty() {
        results.push(ConfigValidation::error(
            field,
            format!("{field} must be non-empty"),
        ));
    } else if value.starts_with('/') || value.contains("..") {
        results.push(ConfigValidation::error(
            field,
            format!("{field} must not be absolute or contain '..': {value}"),
        ));
    }
}

/// Push an error when a runner has no argv entry or an empty one.
pub(super) fn runner(name: &str, argv: &[String], results: &mut Vec<ConfigValidation>) {
    if argv.is_empty() {
        results.push(ConfigValidation::error(
            format!("runners.{name}"),
            format!("runner {name} must have at least one argv entry"),
        ));
        return;
    }
    if argv.iter().any(|arg| arg.is_empty()) {
        results.push(ConfigValidation::error(
            format!("runners.{name}"),
            format!("runner {name} has an empty argv entry"),
        ));
    }
}
