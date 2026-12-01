# Project Context

## Purpose

espectacular is the behavioral verification layer (`ah`) of the charly-vibes
ecosystem: behavioral specs in Markdown, a TOML sidecar contract pairing each
scenario with the tests that cover it, and `ah check` in CI to catch drift
before it merges. Spec-test correspondence is the tool's reason to exist.

**espectacular** will enable **maintainers of AI-assisted Rust CLI projects** to
**ship AI-written behavior changes with spec-test correspondence intact** by
**reducing drift escapes — merged PRs that leave a deployed scenario without a
passing, contracted test — to zero per quarter** within **6 months (by
2027-05-27)**, as measured by **post-merge `ah check` failures on unchanged
specs**, compared to **the pre-espectacular baseline, where drift surfaces only
through manual review or user-reported bugs**.

**Kill criteria (owner: charly vibes):** if by 2027-05-27 any quarter still
records a drift escape — a post-merge `ah check` failure on an unchanged spec —
the value proposition is falsified and the tool direction must be revisited.
