---
id: a-box-cut-of-a-slightly-leaned-post-refuses-its-own-result-at-the-least-tolerance
kind: issue
title: At eps 1.37e-12, a box cut of a post leaned by about a thousandth refuses on the kernel's own section, with ResultInvalid or DescriptionUncertified
status: closed
opened: 2026-12-27
closed: 2026-12-27
priority: P1
refs: [a-leaned-arc-of-a-hundred-metres-refuses-at-the-least-tolerance-where-an-upright-one-builds]
---

Found by the review of PR 11884, and reproduced at the PR's head. The reading is
PR 10910's and PR 10976's, and no part of the fold that joined them to main.

A post whose profile holds arcs, slid or leaned by a few thousandths of its
depth and combined with an upright box across its wall, refuses at ε 1.37e-12.
The same poses build at 1e-9, slid and leaned alike. No body comes out wrong,
but the refusal is of the kernel's own work: the author moved nothing near
anything. Three findings, one cause by the look of them, which is not traced:

| what refuses | profile, depth, slide | the reading in band |
|---|---|---|
| `ResultInvalid`, `VolumeUncomputable` | a moon, 4.515, (0, 0.00969); a ring, 1, (0, 0.00275) | `ChartIncidence::EllipticCylinder`, from 0 to 1.4e-12 through 1.9e-12: a boundary edge may not lie on its wall |
| `ResultInvalid`, `Pcurve` | a bored plate, 3.819, (0.0120, 0.0091) | `EnvelopeRead::Envelope`, 1.3e-13 to 1.8e-12 at sample 0 |
| `DescriptionUncertified` | the same plate turned the other way; an obround, 0.789, (0.0032, -0.0015) | `AnalyticRung3(NoOffsetBound)`: the elliptic cylinder's implicit form has no certified bound along the section |

The bounds are 1.0 to 1.4 of ε, so what is short is the width of the bound, and
not the edge's place. At this lean the section's semi-axes differ by a part in
a hundred thousand or less.

To repeat: `review-11884/review_11884_slide.rs` on `lathe/review-10976`, copied
to `crates/sweep/examples/` with its `slide` in a `Some`, with
`CAD_TOLERANCE_EPS=1.37e-12` and `POSE=` one of 11000013, 12000324, 12000357 and
12000171, in the order of the table. With `COUNT=800` in place of
`POSE`, seeds 11 and 12 meet it in 11 of 948 box cuts, all of them among the
171 at a lean between 1e-6 and 1e-2.

**One more ends as a kernel defect**, at a lean of 2.7e-10: an obround of depth
0.2445 slid (-6.2e-11, 2.5e-11), `POSE=12000527`, refuses all three operations
with `JoinDesync`, "a site lies on no component of its section". It builds at
1e-9, where the wall is stored round. Its cause may be another.

## Done when

The four poses of the table build at ε 1.37e-12, in all three operations and in
both spellings, at the volumes they have at 1e-9, and a row holds one of each
finding. The fifth is refused by the reading that refuses a tilted round post, and
is `a-plane-that-leans-a-few-bands-off-a-long-walls-rulings-is-refused`'s.

This asked for all five until the fifth was traced (below).

## The causes

Two, and neither was a bound:

- **The section was stored off its place.** `plane_elliptic_classified`
  (`crates/geom-brep/src/elliptic_wall.rs`) made the section's first principal
  direction from the conjugate pair. Where that was the shorter one it was a
  small difference of two vectors as long as the section, here 100 to 1,900 m,
  and lost as many of its figures: the stored ellipse stood up to 2.4e-11 off
  the plane beside the body. Every `EnvelopeRead::Envelope` and
  `NoOffsetBound` came of it. It is now read square to the longer one, and
  stands within 2e-15.
- **The volume certified the edge over the whole ellipse.** `props::elliptic`
  read an edge's chart image over the section's whole turn, where the enclosure
  is as wide as rounding at its far side. `ChartIncidence::EllipticCylinder` came
  of it. It now shows that the edge follows the wall's section over the edge's own
  span, and measures that (`section_arc`, `crates/geom-brep/src/pcurve_cache.rs`).

With both, the 948 box cuts of seeds 11 and 12 leave no refusal of the kernel's
own result. Rows:
`an_elliptic_cylinder_wall::a_section_stands_on_its_surfaces_to_rounding_at_any_lean`
and `an_elliptic_cylinder_face::a_short_edge_of_a_long_section_measures`
(geom-brep), and `a_box_cuts_a_slightly_leaned_post` (sweep).

**The fifth pose** refused as `JoinDesync` for the first cause, and is now
undecided: `CarrierRead::Gap`, 0 to 6e-7. Its lean of 2.7e-10 makes the section
4e9 m long, and the foot of a vertex on so long an ellipse
(`CarriedComponent::witness`, `crates/geom-brep/src/pair_section.rs`) rounds to
its last place, half a micron.
