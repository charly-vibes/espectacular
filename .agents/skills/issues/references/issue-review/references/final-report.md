## Final Report Template

```text
## Issue Tracker Review Final Report

System: [Beads/GitHub/Linear/Jira]
Scope: [All issues / Milestone / Label set]
Source: [Plan/spec/parent issue if known]

### Summary

Issues Reviewed: [count]

Issues Found by Severity: CRITICAL [c] · HIGH [c] · MEDIUM [c] · LOW [c]

Passes run: 0-5 · Convergence iterations: [N]

### Tracer-Bullet Assessment

- Slice quality: [Excellent|Good|Fair|Poor]
- Horizontal-ticket leakage: [None|Low|Moderate|High]
- AFK/HITL clarity: [Excellent|Good|Fair|Poor]
- Session-size fit: [Excellent|Good|Fair|Poor]

### What's Working Well

1. [ID] [Strength] — why it matters

### Top 3 Most Critical Findings

1. [ID] [Finding] - [Location]
   kind: [presence | false-statement | absence] · evidence_level: [E0|E1|E2|E3]
   confidence: [0-1] · reviewer_model: [model] independence: [context|model]
   - Impact: [Why it blocks or degrades execution]
   - Fix: [Exact command or edit]
2. ... (repeat record)
3. ... (repeat record)

Per-lens blocking evidence levels: see the review templates ("Blocking by Lens").

### Recommended Actions

- Exact tracker commands where practical; collapse horizontal tickets into tracer bullets.
- Include file paths, tests, plan/story references when missing.

### Verdict

[READY_TO_WORK | NEEDS_UPDATES | NEEDS_REPLANNING]

Rationale: [1-2 sentences]

### Issue Quality Assessment

Clarity/Scope/Dependencies/Completeness: [Excellent|Good|Fair|Poor] each
```
