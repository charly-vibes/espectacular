//! Purpose: the version-matched agent guide served by `ah agents-doc`.
//!
//! Responsibilities:
//! - hold the guide text: a leading `trigger:` line, the command-list body,
//!   and exactly one `<!-- always -->` section carrying the spec-test
//!   correspondence rule;
//! - stay static: ddl captures the guide per ah version, so it must not
//!   depend on repository state.
//!
//! Rationale: contract from docs/standardization.md — print markdown to
//! stdout and exit 0; ddl uses the trigger line as the guide index entry
//! and copies the always section verbatim into the root agent block.

/// The full guide printed by `ah agents-doc`.
pub const GUIDE: &str = "\
trigger: when writing or validating behavioral scenarios and change bindings

# ah guide

ah is espectacular's behavioral verification layer enforcing spec-test
correspondence between deployed specs and contract tests.

## Commands

- `ah check` — validate spec-test correspondence (structural analysis by default)
- `ah init` — set up or refresh espectacular project files
- `ah doctor` — diagnose setup issues, or enable a capability adapter with `--enable <adapter>`
- `ah explain <topic>` — playbook guidance for finding kinds and suggested actions
- `ah signals` — emit dont drift signals as JSON

<!-- always -->
- Run `ah check` to verify spec-test correspondence before committing.
<!-- /always -->
";
