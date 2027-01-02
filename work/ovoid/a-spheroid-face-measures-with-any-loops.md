---
id: a-spheroid-face-measures-with-any-loops
kind: unit
title: A spheroid face measures with any loops: holes, notches and edges aslant
status: closed
opened: 2026-12-26
priority: P1
cost: H
parent: an-ovoid-cannot-be-authored
branch: ovoid/spheroid-measure
closed: 2026-12-27
pr: 11774
---

`crates/geom-brep/src/props/curved/spheroid.rs` measures an iso
rectangle of the chart and refuses any other face by its kind
(`KindUnbuilt { Spheroid }`). So a zone with a notch cut in it is
`VolumeUncomputable` at the final check where the sphere's passes, and
what a plane cuts from a spheroid has no measure.

## What is true when it is done

- **Volume.** A face bounded by any plane sections, holes among them,
  reads `c/a` times its sphere face's shape term, by the pull-back.
- **Area.** The same faces' area, in closed form where every edge is a
  parallel or a meridian. An edge aslant is read by a certified
  quadrature: the remainder is enclosed, or the face refuses typed.
- At equal radii both are the sphere's. Both hold for prolate and
  oblate spheroids to 100:1, judged against an independent quadrature
  at 30 digits.
- Whole bodies: zones notched along parallels and meridians, at rest.
- Review: **dual**. Difficulty **H**.

## The area's form

On the unit sphere, with `s` the sine of the latitude, `κ = c/a`,
`w(s) = √(κ² + (1 − κ²)s²)`, `W(s) = ∫₀ˢ w` and `M = W(1)`, the
spheroid's area element is `w·dφ∧ds`. `W(s) − M·s` is zero at both
poles, so `ω = (W(s) − M·s) dφ` is smooth on the whole sphere, and

    area = a²·( M·(the unit sphere face's area) − Σ over the edges of ∫ω )

- The sum runs over every loop, a hole's as the outer's. No pole and
  no winding is a case, and which side a face is on is the sphere's.
- `ω` is zero along a meridian, and `(W − M·s)·Δφ` along a parallel. So
  a notched zone is closed form, off `mean_stretch`.
- At equal radii `W = s` and `M = 1`: `ω` is exactly nothing.
- Along an edge aslant, `ω = G(s)·(x dy − y dx)` with `G = (W −
  M·s)/(1 − s²)`. For `s ≥ 0`, `G = (M − m(s, 1))/(1 + s)`, `m` the mean
  of `w` between two latitudes, which `mean_stretch` reads by roots and
  rational steps; `G` is odd. So it is read without dividing by `1 − s²`.
- It reads the edge's carrier, pulled back to a circle, and never its
  image on the chart. So it does not wait for the image that
  `a-plane-cuts-a-spheroid-by-pulling-the-plane-back-through-the-stretch`
  owes.

Checked on caps cut by a tilted plane against the double integral of
`w`, at ratios 1.5, 0.5, 2 and 1 (mpmath): they agree to 1e-18.

## The quadrature

`crates/geom-brep/src/props/quad/series.rs` already integrates by
seventeen-coefficient Taylor jets, its last enclosed over the whole
panel, halving a panel until that is of the integrand's rounding. The
edge integral is the same rule on another integrand
(`crates/geom-brep/src/props/quad/spheroid_rim.rs`). `w` branches at
`s² = κ²/(κ² − 1)`, about `5e-5` past the pole at 100:1, so panels crowd
there. Measured on whole circles, ratios 1.5, 10 and 100 both ways: from 27
panels to some 340 (a circle through the neighbourhood of a pole at
100:1), enclosures at most `7e-14` wide
over the greater of 1 and `c/a`, each holding an independent quadrature
of the textbook's closed forms of `W`. `series.rs`'s own cap of 128 panels
would not do.
It reads brackets, so a scalar without a quadrature lane (a dual)
refuses an edge aslant, typed, as it does every quadrature face.

- 2026-12-26 — Built, for faces of any loops whose edges are plane sections. Parallels and meridians in closed form; any other through the certified lane (`crates/geom-brep/src/props/curved/spheroid/aslant.rs`), where one rule reads every edge, a meridian's integral enclosing zero. References are `scripts/oracles/spheroid_section_area_mpmath.py`, two readings that agree past 25 digits.
- 2026-12-26 — What an edge off its spheroid adds is stated by both methods, and an enclosure widens by it. An `f64` closed form, which states no bound, does not.
- 2026-12-26 — A dual reads faces of parallels and meridians and refuses an edge aslant, typed: `a-spheroid-face-with-an-edge-aslant-is-not-measured-at-a-dual`.
- 2026-12-26 — Not yet: a notched zone through the final check, which waits for `a-spheroid-face-is-read-by-every-reader-at-rest`.
- 2026-12-26 — Closed form or quadrature is a choice of method and not of meaning (OVOID's orchestrator). An edge not decided a parallel or a meridian goes to the quadrature, which is right for every plane section, and none refuses for standing in the band. A row holds one edge just either side of the seam.
- 2026-12-26 — From the plane cut's lane: a section whose semi-axes read as one length is a `Circle` with a tilted normal, so aslant is read off the normal and not the carrier's kind; and at 100:1 the pull-back magnifies the rounding of the normal by `(a/c)²`, cured there by reading the centre as the plane's foot and its part in the plane.
- 2026-12-27 — After the two reviews. (1) An edge is read as a circle that lies on the sphere, so that Gauss–Bonnet and the fan read one real of it, and what the image stands off that circle is bounded as the README's strip: the area inside the feet of the boundary, the flux closed to the boundary as stored. The area's rate is `max(1, κ)`, and sharp: with `w` across the edge and `w′` along the radius, `w² + w′² = (κ⁴cos² + sin²)/w²`. It stands in for the strip's reading, which along a meridian is `∫w·h dt`, elliptic, and so no closed form's.
- 2026-12-27 — (2) The joins that close a loop are read in the area as the sphere reads them. (3) The edge sum's odd term is read in two forms that are each smooth through the equator, so a dual's rate is right there. (4) The closed form asks the iso circle that the spheroid decided on, and every other face goes to the quadrature.
- 2026-12-27 — **The measure asks that no edge of the face meets another but at a vertex** (`crates/geom-brep/src/props/curved/spheroid/apart.rs`). With the readers at rest of PR 11690 merged in, a notch 12 to 90 ε past its zone's rim passed tier 3 on radii 1 by 0.01 at ε = 1e-6, since the point reader leaves the notch's upper vertices unread there and only the missing volume had refused it. The vertex that it does read and this one together say that a hole is in its outline. With both, each such body is refused at 1e-6 and at 1e-9, and each sound one from 12 ε short passes.
- 2026-12-27 — After the second review. (1) An edge is read as a circle on the sphere about its image's own axis, by both methods, where each had chosen a frame of its own: a wedge of a cap whose parallel leans within the band is read (44 of 216 were refused), and so is a small rim that leans about its own middle. (2) The sphere's own curvature had a sign times an even form too, so a dual's rate was wrong at a parallel on the equator, on a sphere as on a spheroid, on main as here; it is now two smooth forms. The solid angle's `1 − d` had the same shape, but its slope there is times nothing, so no rate was wrong for it. (3) Two edges that share a vertex are asked whether they meet again. A crossing that is shown refuses as one, and an escalation is left to what is in the band.
- 2026-12-27 — **The area's two readings were met before either was widened by its strip**, so an iso rectangle whose edges stood off the spheroid could have two enclosures that do not meet. Both are widened first.
- 2026-12-27 — **A row's width bound was raised**, from 4e3 to 7e3 ulps in `an_interval_reading_holds_the_closed_form`. Reading an edge about its own axis costs one input, a thin strip on a 10:1 spheroid tilted and far from the origin, 3,500 ulps to 6,084. With the plane's normal alone the old bound holds, and 139 of 168 small leaning faces are refused, where none is now.
- 2026-12-27 — After the third review. (1) Two edges that go on nearly straight through their vertex were refused as within the band of each other, where only their planes are (38 of 504 sectors of nearly half a turn). They are asked by their pieces: the first quarter turn of each meets the other's at the vertex alone, and what is left is asked as any pair is. That covers two arcs along one circle too, which had a rule of their own. (2) The reading about the plane's normal is met with the one about the image's axis where the sphere answers it, so the width's bound is 4e3 ulps again and none of the leaning faces is refused. (3) The flux's arm is held by a row, to within half of itself. (4) The closed form holds no budget, so its question whether edges meet is charged to none.
