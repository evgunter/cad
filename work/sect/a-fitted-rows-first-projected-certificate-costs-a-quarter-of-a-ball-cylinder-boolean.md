---
id: a-fitted-rows-first-projected-certificate-costs-a-quarter-of-a-ball-cylinder-boolean
kind: issue
title: A fitted chord's first projected pcurve certificate (check 4 at the mint) costs about a quarter of a ball × cylinder boolean, and no row owns its cost
status: closed
branch: sect/projected-certificate-cost
opened: 2026-11-21
priority: P1
cost: H
pr: 10138
closed: 2026-12-23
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

## 2026-12-23: the certificate at two fifths of its cost

Main-thread instructions (callgrind, opt-level 3, default ε, one process
an operation), 8 certificates each. "9707 in" is main with PR 9707 merged.

| | ball ∪ rod | ball ∪ rod, 9707 in | ball ∖ stub | ball ∖ stub, 9707 in |
|---|---|---|---|---|
| the 8 certificates before (10⁶) | 3 716 | 4 085 | 2 062 | 2 272 |
| after | 1 491 | 1 864 | 838 | 1 048 |
| the whole operation before (10⁹) | 78.10 | 36.80 | 58.02 | 27.42 |
| after | 70.98 | 30.47 | 53.58 | 23.50 |

Nothing takes these counts again. The rows that count restrictions
(`a_part_is_restricted_once_for_all_that_reads_it`,
`the_swept_box_is_every_parts_hull_from_a_few_of_them`) guard the
mechanism, and not the two fifths.

The operation gains more than the certificate because limb 2 reads its
nets through the same `spans_of`: 34 calls, 7 089 → 2 763 on ball ∪ rod.

What was dear was cutting the net, not reading it. Every span of these
chords reads in one part, and that part was restricted three times: for
the by-turn schedule, for the composite (its four channels one at a time,
each forming the same ratios), and for the floors. It is restricted once
now (`ComposedCurve`), the ratios are formed once for the channels
(`LevelRatios`), and a span no cut falls in keeps its
composite when others are cut. The swept box of check 2 read every piece
in sixteen parts (1 157) and reads in parts only the pieces whose own box
reaches past the hull (97).

**No bound moved** in the composite, the floors or the schedule: the same
bits. The swept box is a hull of some of the parts it read before, so no
side is wider, and it holds every piece.

**Left, and not built.** Check 4 and limb 2 read the same carrier against
the same surface and never share a reading: check 4 frames the net on the
chart's `u_ref` in the working scalar and limb 2 on a reference taken from
the axis at `Interval`, so the span memo's keys differ. One frame for both
would save at most check 4's own 8 of the 34 readings, about 650 on
ball ∪ rod (2 % with 9707 in). It moves bits, since the box floors depend
on the frame's turn, and so may loosen a stated envelope on some rows. It
is a choice of whose frame stands, not a cost fix.
