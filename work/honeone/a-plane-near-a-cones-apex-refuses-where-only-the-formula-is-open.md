---
id: a-plane-near-a-cones-apex-refuses-where-only-the-formula-is-open
kind: issue
title: A plane near a cone's apex, or nearly parallel to its side, refuses in the band where only the curve's formula is open
status: open
opened: 2026-12-29
priority: P2
cost: H
---

C5 discloses this (`crates/geom-brep/README.md`, Dispatch): a reading that
decides only which formula stands for a curve is a lane choice, and in the
band it keeps the general form, the exact curve. Ev approved the rule on
PR 10986.

**What is wrong.** `plane_cone_section_read`
(`crates/geom-brep/src/intersect.rs`) keeps the exact curve in the band at one
of its readings, whether the plane is square to the axis
(`SectionPoseRead::PlaneConeNormal`, through `closed_form_shown`). It refuses
in the band at the rest:

| reading | what it chooses between |
|---|---|
| `PlaneConeApex`, `PlaneConeApexSection` | the lines through the apex, and the conic beside it |
| `PlaneConeApexPair`, `PlaneConeApexTangent`, `PlaneConeApexPoint` (`SectionError::ApexStandOff`) | whether those lines stand in for the conic within ε |
| `PlaneConeType` | an ellipse, a parabola or a hyperbola |

**Which of them are lane choices.** It turns on the region, and is the first
thing to settle:

- **The region stands clear of the apex.** Then the plane's distance from the
  apex decides no cell: the lines and the conic are two formulas for the same
  open curves, and the conic is right either way. This is a frustum cut by a
  plane near where its tip would be.
- **The region holds the apex.** Then the answer decides whether there is a
  node there, and the band escalates. That stays.
- **`PlaneConeApexSection` near a tangent plane** decides whether there are
  two curves, one or none. That stays too.
- **`PlaneConeType`** is a lane choice wherever the section only passes
  through the region: one quadratic holds the arc whatever the sign. An
  ellipse that closes inside the region is another shape, but its type is not
  in the band there.

**What to build.** The conic's arc, in the band, where the choice is a lane
choice. The arc exists: `intersect/conic_arc.rs` anchors it at the vertex and
carries the true quadratic whichever sign the tilt has.

- Files: `crates/geom-brep/src/intersect.rs`,
  `crates/geom-brep/src/intersect/conic_arc.rs`,
  `crates/geom-brep/src/pair_section/plane_cone.rs`. Every reader of
  `PlaneConeSection` meets the new answer, so the first check is that each
  carries an open conic.
- Waits on nothing in the Boolean and the split, which carry the arc. The
  offset doors refuse an open conic until SHELL's draft PR 12078 lands, so
  until then they refuse these poses as they do now, in other words.
- CURVE's `a-plane-a-hair-steeper-than-a-cones-generator-escalates-its-section`
  is beside it: there the type is decided, an ellipse, and it is the ellipse
  with no digits that refuses. Its cure is the same arc. Whoever takes one
  should take both.

P2, and not the P1 that a disclosed gap is by default (`work/README.md`,
Priority): it refuses, and never gives two answers, and nobody is known to need
the poses, which stand within a few ε of the apex or of parallel.

**Done** when a frustum cut by a plane at each distance from its missing tip,
through the band, builds or refuses for a reason other than the formula, the
same for the tilt, and C5's *Not yet* is gone.
