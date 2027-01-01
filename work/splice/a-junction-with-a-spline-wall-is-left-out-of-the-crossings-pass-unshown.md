---
id: a-junction-with-a-spline-wall-is-left-out-of-the-crossings-pass-unshown
kind: issue
title: A junction of a spline wall on a circle is left out of the crossings pass, with nothing shown of where the two walls cross farther on
status: closed
opened: 2026-12-29
priority: P2
closed: 2026-12-29
cost: M
---

Found in the review of PR 12142, **by reading: no pose has been built.**

`Exempt::Glued` (`crates/topo/src/boolean/ops.rs`, `crossings_section_pairs`)
leaves a glued pair out of the crossings path's section pass, so a closed
crossing inside both faces, which no edge meets, is not looked for. For a
`Junction` the glue says how the two faces stand along the rim and nothing of
where their carriers go farther on. The no-crossings path asks for more: it
leaves out only a junction whose section is the rim alone
(`section_cert::lone_tangent_parallel`).

**The analytic pairs are safe, by their geometry.** Two carriers that run on
smoothly into one another round a circle are one of these:

- **Turned about one axis** (a cone or a cylinder and a torus along a parallel,
  a sphere and any of them, two tori): a line and a circle that touch, or two
  circles, touch once, so one nappe meets the other surface at the rim alone.
- **A sphere and a torus round the tube**: the sphere has the tube's radius and
  its centre on the centre circle. A point at that distance from both has the
  sphere's centre for its nearest on the circle, so it is on the rim.
- **A cylinder and a torus round the tube.** Past the rim they cross where
  `cos δ = (R − r cos φ)/(R + r cos φ)`, with `cos φ ≥ 0`. That is one arc on
  either side of the rim, and each ends at the rim's two points where
  `κ_rel` is zero.
- **Two tori round one tube.** Their centre circles lie on one sphere, so the
  distance between them rises from the joint to the far side and falls again.
  Each meridian of one met the other torus in two points or in none, over
  1,500 random pairs and 240 meridians of each, in runs that reach the rim. The
  count is measured and not proved.

So no crossing of such a pair is a closed curve clear of the rim. Whatever part
of it lies in both faces runs to an edge of one of them, and that edge meets the
other face, which the reduction reads as an event. The join then has an end that
no section leaves from, and refuses: 760 curled bends did.

**A spline wall that ends on a circle has no such argument.** It can leave the
rim smoothly and come back through the other wall in a closed curve inside both.
Such a pair is glued where its rim routes a seam, as a junction whose edges are
convex was before PR 12142, and one that shares only points of the rim since.

## Tried, and closed (2026-12-29)

**The pose.** A straight of radius 0.25, and a round tube lofted on from its end:
it leaves the rim smoothly (the station after it solved for, slopes under 1e-15),
goes up and over, and comes back down beside the straight, 13 mm into its side in
one closed patch. The wall inside the bend holds a quarter of the rim and the
patch, so the pair is one cylinder face and one spline face. At 1e-9, before the
change below, the union refuses in both orders on the wedge at the rim
(`WedgeRead::Arm`), and the common part on the pair's section
(`GermSectionUnbuilt`). One less the other was not read to its end.

**Why it was not glued.** A spline wall's rim is read as a seam only where one
circle edge of its face goes all the way round (`rim_wedge::rim_image`). A loft
cuts a round wall in four, so no wall a builder here makes is read so. What was
left is an imported wall of one face, which was not posed.

**Closed at the door**: `boolean::junction_of` glues no junction with a spline
wall. The tangency table that is read next has no curvature bound for a spline
(`geom_brep::tangent_span_bounds`), so it glues none either. The fast
sets of `topo`, `sweep` and `step-import` pass with it. No row goes red without it,
since no pose reaches it.
