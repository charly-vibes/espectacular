# TypeSafe Verification Pass (conditional)

Use this procedure **only** when the `TYPESAFE_API_KEY` environment variable is set.
When it is not set, or the API call fails (see Failure Handling), mark every finding
`UNVERIFIED`, print the banner below, and fall back to self-reported validation —
do not block the review.

```
BANNER: Findings NOT verified by TypeSafe (API unavailable or key absent).
Self-reported validation in effect; treat false-positive estimates as unmeasured.
```

**DEGRADED run-marking.** When the API call fails or the key is absent, the RUN
is marked `DEGRADED` in the final report / run record — the banner above is
still printed, but the run is never silently skipped. A `DEGRADED` run counts
as **unverified**: gates that require verified evidence must treat every finding
from it as unverified and must not pass on self-reported validation alone.

## Severity question (separate from verification)

Every finding at or above `VERIFY_SEVERITIES` gets a SECOND, separate question
in the same parallel request — never merged into the verification question:

> "Is the finding's declared severity correct — is the issue at least as
> severe as declared?"

One question per finding per concern: `verify_<ID>` checks the claim,
`severity_<ID>` checks the rating. Criteria:

- `confirmed` — the severity is right, or the issue is actually understated.
- `downgrade` — the issue is real but less severe than declared; name the
  correct severity.
- `unconfirmable` — cannot tell from the artifact; keep the declared severity.

**Random 20% MEDIUM/LOW sample.** Additionally, a random 20% of MEDIUM/LOW
findings are sampled into the SAME severity question (`severity_<ID>` only —
they get no `verify_<ID>` question). The draw must be deterministic-unpredictable
and documented, e.g. SHA-256 of `finding.id + review_date`, sampled when
`sha256(finding.id + review_date) mod 100 < 20`. Purpose: catch systematic
under-rating below the `VERIFY_SEVERITIES` line.

Use this procedure as-is; consult the `typesafe-ai` skill or docs.typesafe.ai only
for SDK-language bindings beyond the HTTP call specified here. Do not re-derive
questions, thresholds, or request shape at review time.

## Constants (edit here, not inline)

| Constant | Value | Notes |
| --- | --- | --- |
| Endpoint | `https://api.typesafe.ai/v1/systemone` | `POST`, Bearer auth |
| Model | `jev-latest` | TypeSafe flagship alias |
| `CONFIDENCE_GATE` | `0.8` | Tunable starting point; calibrate per workflow. Below gate → human review |
| `VERIFY_SEVERITIES` | `CRITICAL, HIGH` | Cost cap: MEDIUM/LOW findings stay UNVERIFIED |
| Batching | one request | All verification questions in a single parallel call |

## Stage A — Mechanical pre-gate (no API)

For each finding at or above `VERIFY_SEVERITIES`, check mechanically:

1. Does the referenced location exist (file:line, section, paragraph)?
2. Does any quoted evidence match the artifact under review after whitespace
   normalisation — collapse every whitespace run (spaces, newlines, indentation)
   to a single space in both quote and artifact, then compare?

- Both pass → send to Stage B.
- Location missing or quote absent → verdict `fabricated` **without an API call**
  (this is a CRITICAL meta-finding about the reviewer, not the artifact).
- No quoted evidence to check → send to Stage B anyway; the model judges context.

## Stage B — One parallel verification request

`state` = the artifact text plus the surviving findings (id, kind, location,
claim, evidence). Each finding's `kind` (`presence` | `false-statement` |
`absence`) selects its question template below. Ask **one Choice question per
finding**, all in the same request:

```json
{
  "model": "jev-latest",
  "state": { "artifact": "...", "findings": [ { "id": "CORR-001", "kind": "presence", "location": "...", "claim": "...", "evidence": "..." } ] },
  "questions": {
    "verify_CORR-001": {
      "type": "choice",
      "instructions": {
        "finding": "`findings[0]`",
        "question": "Does the `artifact` at the location named in `finding` contain evidence that supports `finding.claim`?"
      },
      "criteria": {
        "verified": "The cited location contains evidence supporting the claim",
        "unsupported": "The location exists but says nothing about the claim",
        "contradicted": "The location's context says the opposite of the claim",
        "fabricated": "The claim misrepresents what the location says"
      }
    }
  }
}
```

Generate one `verify_<ID>` question per finding, using the template its `kind`
declares. Never ask about multiple findings in one question.

**Question templates by `finding.kind`:**

- `presence`: "Does the `artifact` at the location named in `finding` contain
  evidence that supports `finding.claim`?"
- `false-statement`: "Does the `artifact` at that location actually make the
  statement `finding.claim` says is false — and is that statement false as
  claimed?"
- `absence`: "Is the absence real — does the `artifact` at/around the named
  location genuinely lack the handling, section, or content `finding.claim`
  says is missing?"

The JSON example above shows a `presence` finding; questions for
`false-statement` and `absence` findings use their templates verbatim.

## Why typed questions

In the EGRP v0.1 review, the single untyped question sent 8/9 findings to
`REVIEW_REQUIRED`: CORRECTNESS findings were misread as "contradicted", and
absence findings as "unsupported", because the template asked about supporting
evidence regardless of what the claim asserted. Typed questions (keyed by the
finding's declared `kind`) reduced that to 5/9.

## Stage C — Verdict mapping

The finding's `kind` selects the question, so verdict semantics stay per-kind:
e.g. `unsupported` on an `absence` question means the claimed absence could not
be confirmed, not that a statement is contradicted. The verdicts themselves are
unchanged.

| Verdict | Action |
| --- | --- |
| `verified`, confidence ≥ gate | Finding stands; counts toward convergence |
| `unsupported` or `contradicted` | Drop the finding; it counts as a **measured** false positive |
| `fabricated` (Stage A or B) | Drop; file CRITICAL meta-finding `[META-<n>]` against the review pass |
| Any verdict with confidence < `CONFIDENCE_GATE` | Keep finding, mark `REVIEW_REQUIRED`, route to `ESCALATE_TO_HUMAN` |
| Findings below `VERIFY_SEVERITIES` | Mark `UNVERIFIED`; excluded from FP-rate arithmetic |
| Severity question `downgrade` (incl. sampled 20% MEDIUM/LOW) | File a **META finding** against the `reviewer_model` (and the autonomy level, if one is in play) citing the correct severity; do NOT silently edit the rating. The original finding stays with its declared severity, flagged pending re-rating. |

Convergence arithmetic (in `criteria.md`) uses these measured numbers:

```
False positive rate = dropped findings / (verified + dropped findings)
```

This replaces the self-estimated false-positive rate. Self-estimated rates are
insufficient as a sole gate but remain one input alongside other convergence criteria.
