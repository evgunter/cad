---
id: a-coarse-files-march-refuses-or-not-by-where-its-seed-stands
kind: issue
title: import: at a coarse file's uncertainty a march's step lands in the band or not by where its seed stands, so a readable edge refuses by chance
status: closed
opened: 2026-12-27
closed: 2026-12-27
pr: 11562
priority: P2
cost: M
---

Found by the survey of round trips for PR 11562 (2026-12-27).

A file that states 1e-5 or 1e-6 m has its sections marched at that band first
(`read_section`, `crates/step-import/src/build.rs`), from the middle of the
edge. On some lofted walls a step of that march comes out inside the band, and
import refuses:

> whether the march's step clears the tolerance band is undecided: margin
> 8.38e-5 lies inside the ambiguity band (1e-5, 1e-4)

The sentence is true of that march and not of the section. The seed is import's
choice, and the same edge can be read from another middle. PR 11562 moved the
middles, since it reads an edge as the part of its curve between its vertices.
Of some 9,900 readings at each ε (two seeds, a loft cut by posts and slots),
this refused:

| ε | before | after |
|---|---|---|
| 1e-6 | 1 | 2 |
| 1e-9 | 5 | 6 |

They are not the same edges. Read before and refused after are `wall-1` 49 (seed
1) and `wall-2` 58 (seed 2) at a stated 1e-5, at both ε, and `wall-2` 9 (seed 2) at
a stated 1e-6 and ε 1e-9. In `wall-2` 58 the refusal is the same over all four
balls that import asks, so a wider or narrower one does not help.

## Done when

An edge is not refused for where its seed stands: import asks from another place
on the edge, or the march takes a step that the band decides. Held by a file that
refuses today.

## Closed

A spline wall's section is asked from four places on its edge in turn
(`geom_brep::section_domain::seed_shares`), the next where a step of the march
lands in the band. The three files named above come back. Held by
`crates/step-import/tests/a_marched_edge_reads_back.rs`
`a_square_hole_into_a_lofted_wall_reads_back` at ε 1e-6.
