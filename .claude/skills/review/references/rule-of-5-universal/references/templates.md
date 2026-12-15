# Rule of 5 Output Templates

All stages report findings as this record:

```
[ID-NNN] [CRITICAL|HIGH|MEDIUM|LOW] - [Location]
kind: [presence | false-statement | absence]
evidence_level: [E0 | E1 | E2 | E3]
Evidence: [E1 verbatim quote · E2 falsifier + result · E0 why still report]
confidence: [0-1]
reviewer_model: [model] independence: [context | model]
```

Evidence levels: E0 assertion, never blocks; E1 verbatim quote at location; E2 executable falsifier (fails at HEAD, passes after fix, committed); E3 two independent reviewers agree.

Blocking by lens:

| Lens | Code blocks with | Prose/plans block with |
|---|---|---|
| Correctness/Edge | E2 | E1+E3 |
| Draft/shape | E1+E3 | E1+E3 |

## Stage 1: DRAFT
`STAGE 1: DRAFT` · Assessment: [1-2 sentences on overall shape] · Major Issues: finding records ([DRAFT-001] ...), fields: Description · Shape Quality: [EXCELLENT|GOOD|FAIR|POOR]

## Stage 2: CORRECTNESS
`STAGE 2: CORRECTNESS` · Issues Found: finding records ([CORR-001] ...), fields: Description, Evidence, Recommendation · Correctness Quality: [EXCELLENT|GOOD|FAIR|POOR]

## Stage 3: CLARITY
`STAGE 3: CLARITY` · Issues Found: finding records ([CLAR-001] ...), fields: Description, Impact: [Why this matters] · Clarity Quality: [EXCELLENT|GOOD|FAIR|POOR]

## Stage 4: EDGE CASES
`STAGE 4: EDGE CASES` · Issues Found: finding records ([EDGE-001] ...), fields: Description, Scenario: [When this could happen], Impact: [What goes wrong] · Edge Case Coverage: [EXCELLENT|GOOD|FAIR|POOR]

## Stage 5: EXCELLENCE
`STAGE 5: EXCELLENCE` · Final Polish Issues: finding records ([EXCL-001] ...), fields: Description, Recommendation · Excellence Assessment: Structure/Correctness/Clarity/Edge Cases/Overall: [EXCELLENT|GOOD|FAIR|POOR] · Production Ready: [YES|NO|WITH_NOTES]

## Final Report
```
# Rule of 5 Review - Final Report

**Work Reviewed:** [type] - [path/identifier]
**Convergence:** Stage [N]

## Summary

Total Issues by Severity:
- CRITICAL: [count] - Must fix before proceeding
- HIGH: [count] - Should fix before proceeding
- MEDIUM: [count] - Consider addressing
- LOW: [count] - Nice to have

## What's Working Well

1. [Strength] - [Location] - why it matters

Authoring note: finding bar = tiers MUST/SHOULD/CONSIDER, each with contrast:
BAD: "Tighten the intro."
GOOD: "[ID] [HIGH] §2 promises three contributions, body delivers two - add it or drop the promise."

## Top 3 Critical Findings

1. [ID] [Description] - [Location] (full finding record)
   Impact: [Why this matters]
   Fix: [What to do]

2. ... (repeat finding record)
3. ... (repeat finding record)

## Stage-by-Stage Quality

- Stage 1 (Draft): [Quality assessment]
- Stage 2 (Correctness): [Quality assessment]
- Stage 3 (Clarity): [Quality assessment]
- Stage 4 (Edge Cases): [Quality assessment]
- Stage 5 (Excellence): [Quality assessment]

## Recommended Actions

1. [Action 1 - specific and actionable]
2. [Action 2 - specific and actionable]
3. [Action 3 - specific and actionable]

## Verdict

[READY | NEEDS_REVISION | NEEDS_REWORK | NOT_READY]

**Rationale:** [1-2 sentences explaining the verdict]
```
