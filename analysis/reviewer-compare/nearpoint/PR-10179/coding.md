# Blind coding of PR 10179 (A/B)

- A/B byte: **161** (`/dev/urandom`, drawn 2026-12-23T23:38:51Z). The mapping of A/B to R1/R2 is kept apart from the coder and is written in the row.
- Coder: a Fable subagent, which was shown `A.md` and `B.md` only, against `docs/DUAL-REVIEW-PROTOCOL.md` rules 6–7.
- Both reports were condensed equally from the reviewers' full reports by the orchestrator, keeping every finding, severity, mark and figure.

## Headline (the coder's)

- **Tally: 0.** Neither review raised a MAJOR, so rule 6(a) admits nothing.
- **Bilateral: 7 firm, 1 probable, 3 possible.** Three of the firm ones are MINOR in both:
  - the quadrature certificate, which no test pins;
  - the avoidable interval area widening;
  - `cone_foot`'s f64 claim near π/2.
- **Unilateral MINORs:**
  - A-only, 1: the `ellipse_near` `/sin α` exception, unscheduled (by inspection, doc/claim).
  - B-only, 1 whole finding plus 5 sub-parts:
    - the whole finding: the two ellipse readings enclose different reals, and the oracle fails 4 of 780 faces (demonstrated, code and test-gap);
    - the sub-parts are doc/claim-only: the body's explanation of the widening, and three or four stale-text items.
- **Severity divergence:** the stale spec text (`GERM-CONE-SECTOR-SPEC.md:302-304`) is a NOTE in A and a MINOR in B. The area widening is BY-INSPECTION in A and DEMONSTRATED in B.
- **Fair pair:** each review stopped one long battery of its own, and the coder judges neither a truncation under 6(e). B reports one other process's command line seen and not used.

The coder's full table follows.

## 1. Findings
(see the coder's report as kept in the orchestrator's notes, PR-10179-coding-full.md)
