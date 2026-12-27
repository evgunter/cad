---
id: walls-that-share-a-ruling-within-eps-read-undecided-or-apart
kind: issue
title: Two cones, or a cone and a cylinder, that hold one ruling within ε and not exactly read undecided or as holding none, and the answer can turn on their order
status: open
opened: 2026-12-24
priority: P3
cost: M
---

Found by the review of PR 10552 (`review/PR-10552/report.md` on
`importgate/review-polygon-bends`, MINOR 2 and MINOR 3).

## What

`geom_brep`'s `shared_ruling` finds every ruling that two walls hold exactly,
as our own exports' do. The review tilted one wall by at most half ε over
the edge (bend radii 0.3 to 3 m, edges 0.2 to 1 m, half-angles 0.2 to 1.3)
at ε 1e-9. Each such pair still holds a line within ε of both:

| pair | poses | answered | undecided | "no ruling" |
|---|---|---|---|---|
| cone × plane | 37,917 | 100% | 0 | 0 |
| cone × cylinder | 11,535 | 27% | 69% | 4% |
| cone × cone | 7,272 | 27% | 72% | 1.5% |

At a tenth of ε, 14% of the cone × cylinder poses and 9% of the cone ×
cone poses are undecided. Swapping two cones changes the kind of answer in
149 of the 7,272, always to or from undecided.

It costs refusals and never a wrong line: a file of another tool, printed
to its own uncertainty, can refuse at a joint that it states well enough.

## Why

The two axes and the vector that joins the walls name the meridian plane.
A tilt within ε over the edge turns that plane by the tilt times how far
the axes stand from the edge, over how far they stand from each other, and
the reading charges the turn at the edge's length. The sum bounds the
walls' gap along the line and is far above it. The first cone's own ruling
is the one compared, and the longest of three products names the plane, so
the operands' order can change the sum.

## What would close it

The same cure as a pipe's section circle had (PR 10588, `leg_circle` in
`crates/geom-brep/src/section_circle.rs`): read each
wall's own ruling at a place, and compare the two there. It does not carry
over as it stands. A section circle's place slides along both walls and
leaves it on them. A ruling's place slides across them, where only one line
is the tangent one, and two walls that hold a line within ε and cross on it
at a slight angle have to stay apart from two that touch.
`which-closed-form-curve-two-walls-share-is-read-in-five-places-in-an-order-kept-by-hand`
gave these readings one home, `geom_brep::shared_curves`, which places the
ruling and reads it apart.

Done when the poses above answer the ruling in either order, a pair that
crosses on a line within ε is not taken for tangent, and the doc of
`shared_ruling` no longer names this row.
