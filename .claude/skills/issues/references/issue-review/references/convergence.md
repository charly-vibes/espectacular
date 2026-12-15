## Convergence Check

After each pass starting with pass 2, report:

```text
Convergence Check After Pass [N]:

1. New CRITICAL issues: [count]
2. Total new issues this pass: [count]
3. Total new issues previous pass: [count]
4. Estimated false positive rate: [percentage]

Status: [CONVERGED | ITERATE | NEEDS_HUMAN]
```

Criteria:
- Convergence never skips remaining passes — all passes 0-5 always run; it only gates whether the current pass iterates (max 2 iterations).
- `CONVERGED`: no new CRITICAL issues, <10% new issues vs previous pass, <20% false positives
- `ITERATE`: continue
- `NEEDS_HUMAN`: escalate ONLY for these five; everything else becomes a ticket (tracked, do not interrupt):
    1. **R2 actions** — irreversible real-world actions (deploy, delete/purge data, spend money, external communication).
    2. **Core-spec change** — altering or removing a frozen acceptance-scenario core (needs a new signed revision).
    3. **Conflicting sources** — authoritative inputs disagree and no precedence rule resolves it.
    4. **E2/E3 disagreement** — the executable falsifier (E2) and independent reviewer agreement (E3) still disagree after re-check.
    5. **Breaker** — EGRP G8 breaker tripped: main red > 24h, or an escape on a frozen scenario.
