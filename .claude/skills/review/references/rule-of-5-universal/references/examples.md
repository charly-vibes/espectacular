# Rule of 5 Domain-Specific Examples

## Example 1: Code Review

**Input:**
```python
def process_users(users):
    results = []
    for user in users:
        if user.age > 18:
            results.append(user.name.upper())
    return results
```

**Output (abbreviated):**

```
STAGE 1: DRAFT
Shape Quality: GOOD - Simple function, clear structure

STAGE 2: CORRECTNESS
[CORR-001] HIGH - Line 4
Description: Missing "name" key raises KeyError before the None/attribute case can even matter
kind: presence (the KeyError path exists in the code)
evidence_level: E1 (verbatim quote at the location; E2 — a committed failing test that reproduces the KeyError — would be needed for this finding to block)
Evidence: `results.append(user.name.upper())` — with input `users=[{"age": 20}]` (entry lacking the "name" key), the function raises `KeyError: 'name'` at line 4 instead of returning results; with `users=[{"name": None, "age": 20}]` it raises `AttributeError: 'NoneType' object has no attribute 'upper'`
confidence: 0.9
reviewer_model: [claude-opus-4.6] independence: context
Recommendation: Skip entries without a usable name: `if user.age > 18 and user.name:` (guard against both missing key and None), or validate input shape at the boundary

STAGE 3: CLARITY
[CLAR-001] MEDIUM - Function name
Description: "process_users" is vague
Recommendation: Rename to "get_adult_user_names_uppercase"

STAGE 4: EDGE CASES
[EDGE-001] MEDIUM - Line 3
Description: Boundary excludes 18-year-olds — likely unintended, but intent is a spec question
Evidence: `if user.age > 18:` — with input `users=[{"name": "a", "age": 18}]` the function returns `[]`, silently dropping an 18-year-old from an adult-users result
Recommendation: Confirm the intended boundary with the spec owner (reviewer cannot decide whether 18 counts as adult — hence MEDIUM, not HIGH), then use `>=` or document the exclusion

STAGE 5: EXCELLENCE
Production Ready: WITH_NOTES - Fix CORR-001 and EDGE-001 first
```

## Example 2: Plan Review

**Input:** Plan for implementing user authentication

**Output (abbreviated):**

```
STAGE 1: DRAFT
Shape Quality: FAIR - Missing rollback phase and testing phase

STAGE 2: CORRECTNESS
[CORR-001] HIGH - Phase 3
Description: Plan has no phase for JWT error handling, so invalid/expired tokens may reach protected routes
Evidence: The plan's phase list contains no error-handling or failure-path phase — Phase 3 is the last step and covers only "JWT integration"; with the plan as written, a deployment following it verbatim ships routes that accept requests before any expired-token or invalid-signature rejection path exists or is tested
Recommendation: Add an explicit error-handling step to Phase 3 (verify signature and expiry, reject with 401) and a test phase covering invalid and expired tokens

STAGE 3: CLARITY
[CLAR-001] HIGH - Phase 2
Description: "Integrate with auth system" is vague
Recommendation: Specify files: "Update api/middleware/auth.ts and api/routes/protected.ts"

STAGE 4: EDGE CASES
[EDGE-001] HIGH - Overall
Description: No plan for token expiration or refresh
Recommendation: Add Phase 4 for token refresh mechanism or mark as out of scope

STAGE 5: EXCELLENCE
Production Ready: NO - Fix CORR-001 and add missing phases
```
