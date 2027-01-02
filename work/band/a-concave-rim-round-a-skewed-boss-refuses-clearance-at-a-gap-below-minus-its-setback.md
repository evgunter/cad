---
id: a-concave-rim-round-a-skewed-boss-refuses-clearance-at-a-gap-below-minus-its-setback
kind: issue
title: The face-clearance screen refuses mitres over a reflex sector at negative gaps the part does not have
status: closed
opened: 2026-11-04
priority: P0
cost: M
closed: 2026-12-26
branch: band/round-rim-corner-carve
---


Found by `band/mixed-vertex-gate` (BAND, 2026-11-04), whose gate first lets
a concave rim round a boss reach this screen: before it, every corner of
that rim refused `UnsupportedCorner { MixedConvexity }` first.

**Witness.** A 6 × 4 × 0.5 plate with a four-sided boss standing on it to
z = 2 over the quadrilateral (1, 0.5), (1.5, 0.5 + s), (1.5, 3.5),
(1, 3.5) — `band_mixed_vertex::plate_boss`'s inset boss with its front
root edge skewed by `s` — and the four root edges at z = 0.5 requested,
chamfer or fillet at size 0.1. The walls are vertical and the plate's
top horizontal, so every requested dihedral is a right angle and each
corner is an isosceles turn; the bands fit with room to spare.

- s = 0: builds, four mitres, `ΔV = +(d²/2·7 + 4·d³/3)`
  (`band_mixed_vertex::the_inset_root_rim_fills_the_mirror_wedge_at_each_corner`).
- s = 0.1: builds, four mitres, tier 3. The chamfer's `ΔV = 3.5896e-2`
  equals the mitred-offset closed form `Per·d²/2 + (d³/3)·Σ tan(θᵢ/2)`,
  θᵢ the outline's turning angles.
- s = 0.3: `FaceClearanceUncertified { face: 1v1, margin −0.1857, gap −0.0857 }`.
- s = −0.1: `FaceClearanceUncertified { face: 1v1, margin −0.5903, gap −0.4903 }`.
- s = −0.3: `FaceClearanceUncertified { face: 1v1, margin −0.9432, gap −0.8432 }`.

**It is a class** (the PR 6513 review's further witnesses, both verbs):

- the root rim of a triangular post (2, 1), (4, 1), (2.5, 2.8) standing
  on the same plate: gap −0.80, at d = 0.1 and 0.2;
- the root rim of a pentagonal post (2, 1), (3.5, 1), (4, 2), (3, 3),
  (2, 2.5): gap −0.45, at d = 0.1 and 0.2;
- an L-bar whose second leg leaves the inner corner at 60° instead of
  90°, its two convex bottom edges at that corner requested (a convex
  pair whose shared bottom face's sector there is 300°): margin −0.5.

Each is a mitre whose shared face is reflex at the turn, on either
material side. A right reflex corner (s = 0, the 90° L-bar) builds.

The gap is `margin + setback`, so it comes through
`battery::face_clearance_margin` from one of its two closed-form callers,
`reach::screened` (a support vertex's depth inside the strip its band
replaces) or `surgery::strip_clearance`; which one was not isolated. A
gap of that size is no distance these fixtures have: nothing of a
support stands inside any band's strip. Both verbs refuse alike, so the
reading is the strip's, not a verb's.

The probe that measured it was `crates/sweep/tests/zz_probe_mixgate.rs`
on that branch (not committed); the fixture above rebuilds it in a few
lines from `band_mixed_vertex`'s.

Moved from BANDREACH to BAND on 2026-11-20, by `git mv`, when BANDREACH merged into BAND: BANDREACH held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one BAND carries.

**An ordinary boss meets it** (2026-12-26, a ladder of 45 sizes from 0.02 to
1.4 on drawn outlines about 2 across). The whole foot of a square boss with one
corner clipped at 45°, or with all four, refuses at every size, for either
verb, and so does the whole mouth of a pocket of that outline: *the clearance
screen cannot certify that this face survives: the 0.3 m the blend sets back is
more than the -1.273 m to another edge*. With an arched side across from the
clip it is the same. An arrow's foot stops at 0.2 and a slotted plate's at
0.29. An octagon's and a hexagon's build. The floor of the pocket and the top
of the boss build up to where their face closes. P1 for that.

## 2026-12-26: a plain boss with one clipped corner, so P0

The foot of a boss with a corner clipped at 45°, and the mouth of such a
pocket, refuse at every size, fillet and chamfer alike.

**The cause, by reading and by one number, not yet traced in a run.**
`surgery::strip_clearance` compares an edge of the face with the strip of a
requested edge along the strip's own two directions alone. What parts two
straight things can be the other edge's direction, which is never read: the
block's right-hand edge covers the clip's strip on both, though it stands
about 2.8 away. The gap that the message names, -1.273 = -1.8/√2, is how far
those shadows overlap, and no distance.

**The cure**: read the other edge's own direction as well.

## Read 2026-12-26 (nothing run)

Which caller refuses, and against which edge: `surgery::strip_clearance`,
against the plate's own front edge (y = 0, x from 0 to 6, taking the plate's
corner as the origin). Its margin, worked by hand for the skewed front root
edge at d = 0.1, gives the witness's numbers at all three skews:

- s = 0.3: `lo_m` = 0.0857 × (5 − 6) = −0.0857, margin −0.1857;
- s = −0.1: `lo_m` = 0.4903 − 5 × 0.1961 = −0.4903, margin −0.5903;
- s = −0.3: `lo_m − across` is −2.24, and `−hi_m` = −0.9432 is the largest
  term, so it is the margin, and the gap printed is that plus 0.1.

At s = 0.1 `lo_m` is +0.294, which is why it builds. So the four root edges
are not what is read (requested edges are skipped); the plate's outer cycle
is, and the skew alone decides: an unrequested edge oblique to the strip that
runs past the requested edge's line.

The four terms are the gaps along `m` and `d` of the rectangle. For a `Line`
edge a fifth, the gap along the edge's own normal in the support's plane
(over `corners`), makes the test complete for a segment and a rectangle. A
circle, and a `boxed_reach` carrier, still read on `m` and `d` alone. The
claim's `room` is `lo_m`, so the refusal's "to another edge" length is not a
distance either wherever `lo_m` is negative.

## Closed

`surgery::strip_clearance` reads the other edge along a direction of its own
as well: square to a line, and for an arc square to its chord, toward its
centre, and whether its circle holds the whole strip. The largest separation
is the margin. Where an edge does cut the strip the refusal stands, and it
states a distance only where there is one. `reach::screened`, the other
suspect, had no part in it.

Every outline named above builds, foot and mouth, both verbs, to 0.9 of the
size at which its corners close, and moves a closed form's volume; so do the
two edges in a crook of 60° (`crates/sweep/tests/band_feet_and_mouths.rs`).
