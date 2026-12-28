---
id: an-overlaps-bound-carries-the-stored-point-it-was-read-from
kind: issue
title: An overlap's bound carries the stored point it was read from: b's end at ee_bound_backed is read through a point rebuilt on a's axis
status: open
opened: 2026-12-19
priority: P2
cost: M
parent: site-rounding-charges-owed-a-re-posing
---


Found by the delta read of PR 9599 (U9, span projection):
`oneround/review-span-projection-5d6cc33c` @ d5b186222a, `review/PR-9599/delta-report.md`, finding D1.
The PR keeps main's behaviour here and pins it; this item is the fix.

## The reading

`crates/topo/src/census.rs:6302`, `bound_vertices`, which `ee_bound_backed`
(`census.rs:6343`) calls for each bound of a collinear overlap, reads the bound `s`, a
coordinate on `a`'s axis. `a`'s side reads `s` against `a`'s own far coordinate.
`b`'s side rebuilds the point `q = a.p0 + û_a·s` and reads `b`'s coordinate as
`b.line().param(q)`. Where the bound is `b`'s stored end, that end is then read twice: once
as the overlap read it on `a`'s axis, and again through `q`. The two readings part by the
rebuild's rounding. At the least band this can pass `ε` from about 2 km (`2.3·10⁻¹²` m at
worst over 400 000 pairs of 2048–3400 m, and `1.364·10⁻¹²`, under `ε`, below that), and
`CensusRead::BoundEnd` escalates. It is the class ruling (b)
removed from the span ends (one stored point read as two coordinates), at a site that the
PR's sweep missed.

`b`'s side reads `q` as `b`'s line carrier's parameter (`Line::param`, which divides by
`|û|²`) against `b`'s arc length, as main does. PR 9599 first read it against `t(b1)`, mixing
the two families of `work/oneround/a-line-carriers-parameter-and-its-projection-coordinate-part-on-the-rounded-axis.md`.
That form escalated more often, and at the least band past 2 km it also read 4 pairs in 200 000
as a definite interior point with nothing pushed: an unbacked bound, so an `UnrecordedContact`
for an overlap that may be recorded. Main's form read none in the same draws. PR 9599 keeps
main's form.

The reviewer's measurement (20 000 pairs per cell, `a` placed anywhere it fits in the box,
`b` on `a`'s line from 5–40 % to 50–95 % of it, no keys; escalations, never a silent "no
vertex"). `ε_min` in it is the floor's before PR 9580, `1.97·10⁻¹³` m; the least `ε` is now
`1.37·10⁻¹²`, so the `10⁻¹²` rows are nearest to what holds:

| ε | 100–300 m | 300–1000 m | 1–2 km | 2–3.4 km |
| --- | --- | --- | --- | --- |
| `ε_min`, `t(b1)` (PR 9599 before its third pass) | 1 | 1193 | 7900 | 12321 |
| `ε_min`, main's form (kept) | 0 | 761 | 6896 | 12017 |
| `10⁻¹²`, head | 0 | 0 | 4 | 149 |
| `10⁻¹²`, main's form | 0 | 0 | 0 | 40 |

The row `census::edge_pairs_as_segments::a_bound_at_bs_stored_end_reads_its_vertex_or_escalates`
pins what holds today: a vertex or an escalation, never a pair read apart.

## Why the value cannot be matched

`bound_vertices` receives only `s`. Asking whether `s` is `t(b0)`, `t(b1)`, `0` or `t(a1)`
would need equality of the scalar, and `Interval` deliberately has no `PartialEq`
(`crates/geom-core/src/interval.rs:152`). Matching by bit identity would be a coincidence
channel, and that channel is retired (N6, `interval.rs:197–205`). The bound has to carry
where it came from.

## Proposed shape

- `End` (`census.rs:5995`) also carries the stored point it was read from, beside `at` and
  `key`.
- `projected_overlap` (`census.rs:6086`) returns the two bound `End`s, not their bare `at`s.
- `collinear_overlap` (`census.rs:6024`) returns `Overlap { at: (T, T), points: (Point3, Point3) }`
  in place of `(T, T)`, and `Meeting::Overlap` carries it.
- `bound_vertices` takes the bound as `(s, P, whose)` and reads:
  - `a`'s coordinate as `s`;
  - `b`'s coordinate as `0` or `b.far()` where the bound is `b`'s own end, and as
    `(P − b0)·û_b` from the stored point `P` where it is `a`'s end;
  - `q = P` for `Declared::holds`, the stored point rather than a rebuilt one.

## Reach

- `Meeting::Overlap`'s five consumers: `census.rs:5198` (the collinear lane), 5244
  (`ee_meeting`), 11930 (`Run::Lines`), 12694 and 25141.
- The callers of `collinear_overlap` and `parallel_overlap` that read only `.0`:
  `collinear_overlaps` (2635), `line_holds_another_edge` (2669), 5351 and 12040.
- The rows that destructure the overlap.

## Possible verdict move

`q` enters `declared.holds` (`census.rs:6355`), the face backing of a bound. Changing it from
the rebuilt point to the stored one can move a backing that sits at the band's edge. Measure
it on the fast and slow sets before landing.
