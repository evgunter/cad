---
id: a-cone-less-a-ball-or-a-torus-builds-and-its-own-step-file-refuses-at-rest
kind: issue
title: Some cones less a ball or a torus build, and refuse at rest when their own STEP file is read back
status: closed
opened: 2026-12-26
closed: 2026-12-26
priority: P1
cost: M
---


Found in the review of PR 11714; main at `04945152344` and that branch do
the same.

The Boolean builds the body and it is held at rest, `step_export` writes it,
and `import_step` refuses the assembled body with one verdict of the at-rest
gate: "two parts can be neither examined nor cleared: a corner of one is off
the other's boundary, but no test ray from it settled where it lies". In a
draw at ε 1e-6 it is 2 of the 49 cones less or met by a ball that build. It is
not rare in ε: the three bodies below refuse at 1e-9 as at 1e-6.

Each is the cone of base radius `r` at `y = 0` and apex at `y = h`, less the
other, then turned about y by `a`, about `n` by `b`, and moved by `m`.

- A ball of radius 0.6691785 at (0.2668925, 1.0506435, 0.0707765):
  r 1.3689618, h 1.7097534, a 4.0591282, n (−0.4370554, 0.6, −0.2041394),
  b 0.5519027, m (0.8069607, 0.8009803, 0.5021290).
- A ball of radius 0.5919774 at (−0.1650958, 1.1857150, −0.2263226):
  r 1.2702032, h 1.8021138, a 4.7920770, n (−0.6797015, 0.6, 0.1117119),
  b 1.2980512, m (1.5210187, −1.7533884, 1.4215921).
- A torus about y of radii 0.4916238 and 0.2683419, turned about
  (0.0955358, 0.2, −0.7060038) by 0.1396088 and moved to
  (0.4023029, 1.7718843, −0.3965085): r 0.5057866, h 2.1820301, a 1.7145025,
  n (−0.9844892, 0.6, −0.5961221), b 0.8471552,
  m (0.1161768, −0.9213941, −0.6365923).

The digits here are rounded. The exact cases are `draw ball 21 60 26`,
`draw ball 21 60 54` and `draw torus 21 40 4` of `probes.patch`, on
`importgate/review-conic-cut-cones`.

## Cause

Neither a number that import re-derives nor the order of the reading, as this
row first guessed: the two bodies are alike, and are asked different
questions. The cut leaves two solids, the cone's tip and its base. Import's
gate (`topo::finish_assembled`) runs the census between them, and the
Boolean's own (`topo::finish`) does not
(`work/reachhold/boolean-door-runs-the-census-over-its-result.md`): asked by
the census, the native body gets the same finding.

The corner is the tip's, the cone's apex. The base's wall lies on that same
cone and stops short of its apex, so every ray from there has both its roots
of the cone at its own start, and the ray's cone arm
(`crates/topo/src/solid_contain.rs`) set each ray aside for them without
asking whether the face holds the apex. It asks now. The same held of any
point query at the apex of a frustum. Two solids whose extents stand apart
were never asked, so a cone cut by a slab came back.

A cone severed by a slanted slab is still refused on import, by another
finding: a curved face of one solid is within reach of the other
(`work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`).

`a-thin-parabola-slice-builds-at-1e-6-and-its-own-step-file-refuses-at-rest`
is the same difference between the gates, with another reading behind it.

## Done when

The three come back, or the Boolean refuses them for the same reason.
