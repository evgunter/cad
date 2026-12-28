---
id: a-loop-of-arcs-on-a-torus-is-read-for-a-side
kind: issue
title: A loop of arcs on a torus is read as the side of its disc, so a donut with a notch is refused and measures wrong
status: closed
closed: 2026-12-25
opened: 2026-12-25
priority: P1
cost: M
pr: 11230
refs: [the-region-door-reads-the-rest-of-a-torus-as-its-hole, 11092]
---

A torus is closed both ways and has no singular point, so a loop that winds
neither channel bounds a patch and the rest, and a face may be either
(`crates/geom-brep/README.md`, C12). A loop of arcs is read as the patch all the
same, in two places of `crates/geom-brep/src/props/curved.rs`:

- `boundary_material_sign_holding` answers a side for it
  (`torus_material_sign`), and check 6 holds the face's bit against that;
- `torus_face`, the closed form of the area and the flux, measures the patch
  whatever the bit says.

A spiric loop has no closed form, so its faces are read right: check 6 takes no
side from them, and the lane measures by the bit.

**A sound body that it gets wrong**: the donut (1.5, 0.5) with a notch one
radian long cut in its outer side to `x = 1.7`. Its torus face is the rest round
four arcs. Tier 3 refuses it as `CurvedSenseInverted`, and the measurement
answers -0.3614 m³ for a body of 7.0408 (`c7_notched_donut_of_arcs`,
`scalar/review-the-torus-is-claimed-once` @ `98dde3f2556`). PR 11058's reviewer
saw the same refusal in 120 of 120 random four-sided holes and 60 of 60 L-shaped
ones.

## What the fix is

- No loop of a torus's face answers a side, in the closed form's own answer, so
  that every asker hears it.
- The closed form reads the area and the flux by the bit, up to whole tori, as
  the lane does.
- The census (`geom_brep::props::quad::region_cover_by_area`) is then all that
  reads such a face's bit, so where it refuses, that refusal has to be reported.
  Today `census_finding` and check 6 drop it, and the closed form speaks for
  those faces.

Such a face then reaches the chart-region door, which refuses it by name
(`RestOfSurface`, PR 11121) and does not read it as its hole.

## Closed by PR 11230

All three. The measure of the notched donut is the closed form's, and a refused
census is reported by check 7 where nothing else is wrong. The donut itself is
still refused, by a name of its own and as a limit: with its loops saying no
side, a fillet with its bit wrong is the same statement, and nothing yet sees
that one's face cross the body
(`a-torus-face-outside-its-loops-is-refused-until-the-at-rest-gate`).

One loop does say a side: one that runs a seam, an edge used both ways at images
a whole period apart, has the torus inside it on both sides of that edge. A
band or a whole torus with its bit turned stays `CurvedSenseInverted` by it.
