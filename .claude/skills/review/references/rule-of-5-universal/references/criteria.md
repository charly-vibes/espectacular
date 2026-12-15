# Rule of 5 Convergence & Escalation Criteria

## Convergence Check
Perform this check after Stage 2, Stage 3, and Stage 4.

```
New CRITICAL issues: [count]
Total new issues: [count]
New issues vs Previous Stage: [percentage change]
New-issue rate (new_k / cumulative_{k-1}): [percentage]
Status: [CONVERGED | CONTINUE]
```

## Convergence Rules
- New-issue rate = new issues found in stage k / cumulative issues found through stage k-1 (new_k / cumulative_{k-1}).
- **CONVERGED** if:
    - No new CRITICAL issues AND
    - New issue rate < 10% vs previous stage AND
    - False positive rate < 20%
- **CONTINUE** if:
    - New issues found that need addressing and do not meet the above criteria.

## Compact pass
- Small diffs (under ~50 changed lines or complexity:s) may run as a compact single-response pass covering all five lenses; it is a compression of the stages, never a skip of any lens.

## Escalation Rules
- Escalate to the human (**ESCALATE_TO_HUMAN**) ONLY for these five conditions; everything else becomes a ticket (carry the finding forward as a tracked item, do not interrupt the human):
    1. **R2 actions** — irreversible real-world actions (deploy, delete/purge data, spend money, external communication).
    2. **Core-spec change** — altering or removing a frozen acceptance-scenario core (needs a new signed revision).
    3. **Conflicting sources** — authoritative inputs disagree and no precedence rule resolves it.
    4. **E2/E3 disagreement** — the executable falsifier (E2) and independent reviewer agreement (E3) still disagree after re-check.
    5. **Breaker** — EGRP G8 breaker tripped: main red > 24h, or an escape on a frozen scenario.
- High CRITICAL counts and false positive rate breaches are handled by the iteration rules and tickets above, never by human escalation.

## Convergence Check Output Format
```
New CRITICAL issues: [count]
Total new issues: [count]
New issues vs Previous Stage: [percentage change]
New-issue rate (new_k / cumulative_{k-1}): [percentage]
Estimated false positive rate: [percentage]
Status: [CONVERGED | CONTINUE | NEEDS_ITERATION | ESCALATE_TO_HUMAN]
```
