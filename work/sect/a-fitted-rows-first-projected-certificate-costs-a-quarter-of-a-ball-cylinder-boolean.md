---
id: a-fitted-rows-first-projected-certificate-costs-a-quarter-of-a-ball-cylinder-boolean
kind: issue
title: A fitted chord's first projected pcurve certificate (check 4 at the mint) costs about a quarter of a ball × cylinder boolean, and no row owns its cost
status: review
branch: sect/projected-certificate-cost
opened: 2026-11-21
priority: P1
cost: H
pr: 10138
---


Filed by SECT's orchestrator, 2026-11-21, from the re-profile on
`a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build`
(its 2026-11-21 section, PR 7285): ball ∪ rod at the default ε, opt-level
2, main `afa8184d`. After PR 7193 each kept row's projected certificate is
derived once, at `pcurves::mint_pcurves` → `pcurve_cache::certify_projected`
→ `run_projected_checks`: 8 calls, 0.48–0.53 s, 23 % of the op. Most of it
is check 4 on a fitted row. Banded P1 as a blocker of that P1 row (its
~0.5 s target is not reachable without this or another unowned stage).

What closing it takes: measure check 4's own split (hull terms, the
fitted lane's per-turn reading, `twin_span_hulls`), then make a fitted
row's first certificate cheaper without weakening it — the same kind of
work PR 7173 did for the section's tube. Measure first.

## 2026-12-23: re-measured, the count holds and the share does not

Still 8 projected certificates per ball ∪ rod, each derived once, for
about the instructions of 11-21 (3.87 → 4.07 × 10⁹). They are 2–4 % of
main, and 9 % (0.55 s) once PRs 9957 and 9707 are in, not a quarter. The
split this row asks for: check 4 is 0.33 s, nearly all `projected_hull`,
0.21 s of it `twin_span_hulls`; the by-turn reading passes on all eight.
The swept box is 0.11–0.15 s and the parameter rate 0.05 s. Numbers and
method: the 2026-12-23 section of
`a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build`.

## 2026-12-23: dispatched

Letter H, tier single FULL: a certificate is made cheaper and may not
become weaker, which takes more than reading to believe, and nothing
about it is hard to change later. `work/nurbs/a-curve-cloned-before-its-speed-meters-first-read-computes-them-again.md` rides with it.
