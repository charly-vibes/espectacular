# Tracer-Bullet Issue Review (Rule of 5)

Review an issue set in six passes (0-5); are tickets true tracer-bullet vertical slices?

**Scope boundary:** advisory — reports findings; never creates or edits tracker issues.
**DO-NOT-PROCEED:** only when issues cannot be collected at all (Pass 0).
Per-ticket Pass-0 failures quarantine that ticket (exclude + flag), never the review.
Remediation: fix per setup.md, rerun.

## Setup

Read `references/setup.md` for tracker-specific collection commands before reviewing.

## Procedure

1. Gather the issue set plus the source plan/spec/parent issue when available.
2. For Beads trackers, run PASS 0 pre-flight checks first: `references/pass-0-preflight.md`
3. Run passes 1-5 in order: `references/pass-1-clarity.md`, `pass-2-scope.md`, `pass-3-dependencies.md`, `pass-4-alignment.md`, `pass-5-executability.md` (same dir).
4. After each pass from pass 2 on, evaluate convergence: `references/convergence.md`.
5. All passes 0-5 always run; convergence never skips a pass — it only gates a 2nd iteration of the current pass (max 2). Pass 5 (executability) is never skipped for AFK tickets.
6. Produce the final report: `references/final-report.md`.

## Review Lens

Treat the best issue sets as:
- thin vertical slices: independently verifiable, minimal dependency graphs, never backend/schema/UI/refactor-only horizontal tickets
- explicit about lane (AFK/DESIGN/HITL/REVIEW) and complexity (S/M/L/XL)
- traceable back to stories, plans, or specs
- self-describing: files tickets create carry the file-header criterion (`file-headers`)
- machine-verifiable: quantified Must gate, runnable Meter, anti-goals, `base_commit` anchor
- sized to one session: `estimate` (bd `estimated_minutes`) within one ~150K-token context budget (≈26 min afk / ≈93 min interactive); oversized tickets split, never scaled up

## Rules

- Reference issue IDs precisely.
- Verify issue content before flagging.
- Prioritize blockers over cosmetics.
- Suggest exact tracker edits or commands when practical.
