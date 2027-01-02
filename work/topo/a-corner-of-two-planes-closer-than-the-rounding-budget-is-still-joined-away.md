---
id: a-corner-of-two-planes-closer-than-the-rounding-budget-is-still-joined-away
kind: issue
title: At the least tolerances, a corner between two planes that part there by less than rounding can move a stored vertex is still joined away, and tier 3 passes the body
status: open
opened: 2026-12-26
priority: P2
cost: M
design: true
refs: [a-join-of-two-edges-on-two-near-parallel-planes-takes-back-a-real-corner, 11488]
---

What PR 11488 leaves of the first row in `refs`. The body is the same: the right solid to within eps, with a corner of two faces' outline gone, tier 3 green.

## The bound

The join takes two edges that store one pair of planes for one line, unless a vertex is shown to stand off the line that the planes meet in (`geom_brep::off_the_planes_line`). A vertex that two shallow planes cut is off that line by its rounding over their sine `s`, so the reading must not call that a corner. And a stored vertex does not say how it rounded: one cut out of an edge 1800 long rounds at that length, though it stands near every origin, and the edge may be gone. So the length is the session box's diagonal, `D`.

Let `o` be how far apart the vertex's feet on the two planes are, and `R` the run's rounding reach. It stands `o / s` off their line, and the reading is `o / max(s, D / R)`. It shows a corner past `K·eps`. By `R`'s definition `eps·D / R` is `ADMISSION_FLOOR / (K - 1)`, so where `s` is under `D / R`:

- **a corner is kept where `o` is over `K / (K - 1) · ADMISSION_FLOOR`**, which is 1.37e-11 m at any eps. `o` is at most about eps between two planes that such an edge certifies on;
- **so a corner that stands `f·eps` between the planes is kept from eps = 1.37e-11 / f on.** At 1e-9 that is every corner over 0.014 eps, and at 1e-6 every one over 1.4e-5 eps. At 1.37e-12, about the least eps that a run admits, it is none;
- **a vertex that is joined away can stand up to 1.37e-11 m / s off the planes' line.** That is `K·eps·(D / R) / s`.

## Why no better threshold cures it

At the least eps the numbers stored are the same in both cases: a vertex a little off two planes that are nearly one. A stray of rounding that is kept is a cut that main joins, and a corner that is lost is this row. Two shorter lengths were tried in PR 11488:

- the lengths that the reading itself reads. Rightly joined edges stay apart where the body is wide: a top 1800 long whose crossing passes near the origin (`one_line_of_two_shallow_planes_is_one_edge::a_wide_shallow_top_planed_in_two_halves_is_the_top_planed_at_once`). And by the review's count that length still lost the corner in 18 of 25 poses at 1.37e-12;
- the body's own extent. The same cut is lost once the body has been trimmed.

## The way out

The corner would have to say where it came from: that something other than the two planes placed it, or that they did. Nothing stored says so today. Ev decided on 2026-12-28 (PR 11426, question 2) that a line between two planes is stated by its image in each plane, and `an-edge-between-near-parallel-records-stores-the-intersection-of-a-pair-whose-line-runs-elsewhere` builds that. The join would then compare two stated lines and not two names of one pair. Whether that parts a corner from a stray of rounding is not worked out: both are two lines that differ.

**The rows that pin the corners stand down** where the reading cannot show them (`test_utils::vacuity::stood_down`), decided from the reach.

P2: it needs a run within about 50 times the least tolerance, and two faces nearer to each other than 1.4e-11 m.
