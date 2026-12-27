---
id: main-red-a-cut-by-two-balls-twenty-eps-apart-is-decided-by-the-census
kind: issue
title: Main red: two balls twenty eps apart are decided apart by the census, and the row that cuts by them expects it not to
status: open
opened: 2026-12-27
priority: P1
---

`sweep::all a_boolean_of_overlapping_drums::a_cut_by_round_pieces_near_each_other_leaves_a_cavity_each_unless_they_kiss`
fails on main at ε 1e-9 (`c6438114eef`, and `5fc09e2546b`):

> two balls, 2e-8 apart: the census decides it

(`crates/sweep/tests/a_boolean_of_overlapping_drums.rs:174`). The row cuts a
block by two round pieces twenty ε apart, and asserts first that the census
leaves the pair undecided, so that the cut is asked with nothing settled for it.
The census decides two balls at that gap now, so the assertion is what fails and
the cut is not reached. The later pairs of the row (a ball and a rod, two rods
across) are not reached either.

Read, not bisected: PRs 11797 and 11878 (2026-12-27) hold solids apart by their
own faces' error, and the row was written the same day against the reading
before.

**Done when** the row asks a gap that the census does leave undecided, or cuts by
the pair whichever way the census reads it.
