---
id: curves-lean-decides-a-sectors-angle-by-sine-times-chord
kind: issue
title: curves_lean decides which sector two curves bound at a vertex by their sine times the shorter chord, an angle read as a length against SELF_INTERSECTION_CORNER
status: open
opened: 2026-12-22
priority: P3
cost: E
---

## Finding

`injective::curves_lean` (`crates/topo/src/injective.rs:16263`) reads the
lean of two curves at their common vertex as the sine of the angle between
their tangents times the shorter of the two edges' chords
(`:16168`), and `SELF_INTERSECTION_CORNER` decides that against the
linear band: `curves_corner` whether the corner is read at all,
`present_curves_corner` which sector is the face, and `reading` whether a
curve beside a curve has a first-order corner.

The chord is the face's, not the walk's, so the product is the same at
every depth. But it is an angle decided as a distance at a length scale
the edges happen to have: two curves at a decided angle beside a short
edge read zero (a 1e-6 m edge puts every sine under about 1e-3 in the
band at ε = 1e-9), and the same angle beside a long edge reads decided.
A sector's orientation is a fact of the tangents at the vertex, not of
the edges' lengths.

Raised by the designers on the oblique trihedron's fork
(`work/embedgate/the-oblique-trihedron-fillet-at-the-dual-scalar-is-refused-departure-on-the-merge.md`);
not traced to a refusal.

## Fix

Decide the sector on the tangents' own sine, at an angular band, or
state why the chord is the right length (the distance a sector's wall
stands off the other's within the edge's reach) where `curves_lean`
is documented.
