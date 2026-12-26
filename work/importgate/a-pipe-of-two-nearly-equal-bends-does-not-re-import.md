---
id: a-pipe-of-two-nearly-equal-bends-does-not-re-import
kind: issue
title: A pipe whose two bends have nearly equal rings finishes and exports, and refuses to re-import: the section circle's place is read from the line of two nearly equal centres, and its lean at the larger ring
status: closed
opened: 2026-12-24
closed: 2026-12-24
pr: 10588
branch: importgate/equal-bends
priority: P2
cost: M
---

Found by the review of PR 10467
(`review/PR-10467/report.md` on `importgate/review-pipe-bends`, MINOR 1
and MINOR 3), and run again on that PR's branch merged with main. Both
halves are how `geom_brep::shared_section_circle`
(`crates/geom-brep/src/section_circle.rs`) reads two tori. Every one of
these files refused before that function existed.

## A pipe of our own that does not come back

`path_sweep` of a tube of 0.25 m: a quarter turn on a ring of 1 m, then
0.5 rad on a ring of 1 m + d to the same side, exported and read back at
the tolerance it was built at.

| ε | d that finishes natively and refuses on import | the miss import reads |
|---|---|---|
| 1e-9 | 1e-7 m | 1.39e-9 m |
| 1e-12 | 1e-9, 1e-7, 1e-6, 1e-5 and 1e-4 m | 1.39e-7 down to 1.39e-12 m |
| 1e-6 | none tried | |

d was 1e-9, 1e-8, … 1e-3 m. The others at those two ε come back or are
refused by the sweep itself.

`[tolerance.boundary]` promises that such a file imports
(`docs/DESIGN.md`, whose *Not yet* list links this row). The refusal is
also untrue: it says that the file's statements miss each other and to
re-export it, and the file is sound. `[tolerance.recourse]` calls that a
kernel bug.

**Why.** The miss times d is 1.388e-16 m² in every row: one rounding of a
centre, divided by the distance between the two centres and carried out
to the ring. The circle's place along the spines is read from the line
through the two tori's centres. Where those nearly coincide, a rounding
turns the line, and the circle slides along both walls. It is still on
both, and no longer where the edge is. `[simple.conditioned]` asks for a
reading that is well posed there.

## Two walls whose circles agree within ε are read apart

The circles' reading adds how far each torus leans out of the common
plane, levered at that torus's ring. The direction the lean is read
along is square to one torus's axis, so where that is the small ring's,
its tilt is charged at the large ring. The sum bounds the true miss, and
is far above it. A bend of 0.3 m ring whose axis is tipped by a fraction
of ε over that ring, at ε 1e-9:

| the other ring | tip | answer |
|---|---|---|
| 5 m | 0.1 ε | undecided, 1.67e-9 m |
| 5 m | 0.9 ε | refused: no circle |
| 20 m | 0.1 ε | undecided, 6.67e-9 m |
| 20 m | 0.3 ε | refused: no circle |

The review's search over both walls' own circles found pairs read apart
at a true miss of 0.40 ε. The products the plane is named by are nearly
equal in such a pose, so a rounding picks between them, and the order of
the two walls can change the answer.

## What would close it

A reading that is well posed for both, in either order of the walls.
Two properties to keep together:

- **Placed where the walls say it is, or where the edge says.** The
  importer holds an edge that states a place. The circle near a stated
  point (the foot on each spine gives a place and a direction, and the
  two are compared) needs neither the line of the centres nor a choice
  of products.
- **No drift from one round trip to the next.** Where the pair is well
  posed, a circle built from the two surfaces alone does not follow the
  printed edge.

Done when the first table's bodies re-import with their volumes at the ε
they were built at, the second table's files join, both orders of the
walls answer alike, and the link in `docs/DESIGN.md` is gone.
