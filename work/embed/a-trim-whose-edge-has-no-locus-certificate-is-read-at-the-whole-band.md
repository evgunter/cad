---
id: a-trim-whose-edge-has-no-locus-certificate-is-read-at-the-whole-band
kind: issue
title: A trim whose edge has no locus certificate is read at the whole band, though its carrier's distance from the face can be certified
status: dispatched
branch: embed/trim-error-without-locus
opened: 2026-12-23
priority: P1
cost: M
---


`EdgeErrors::of` (`crates/topo/src/cell_region.rs`) read an edge's error
only where the edge held a locus certificate, which check 6 keeps for an
`Intersection` of two analytic surfaces alone. Every other edge's stop was
read at the band's top, K·ε, so a foot inside a face but within the band
of such an edge is placed by nothing.

With the rest ask on
(`the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band`)
valid bodies refuse for it. The measured one is a circle elbow tilted
0.3, whose strut's foot is inside the cap beside an edge the cap shares
with a spline wall (`embed/head-on-any-carrier` found it, and that unit's
half is needed too).

Brief: `briefs/unit-trim-error-without-locus.md` on `embed/w3-briefs`.

**Review tier: dual, letter M** (EMBED orchestrator, 2026-12-23, before
any draw): a mistake is a silent wrong verdict on a short argument.

## The mend

An edge with no locus certificate takes the derived arm PR 9890 built for
a moved one (`EdgeErrors::derived`: `geom_brep::edge_operand` at
`Interval` over the edge and the face as stored), which reads any carrier
against any analytic face. Pcurve rows are not read: a plane face stores
none, and the elbow's edge is on one. Spline faces stay at the band:
`a-spline-faces-trim-gives-no-error-so-its-stops-are-read-at-the-whole-band`.

**The tilted elbow still refuses.** At tilt 0.3 its first refusal (cap
`1v1` against `3v1`) is gone, and it stops at cap `1v1` against `5v1`,
`HeadFloor` at 1.1e-8, waiting on `embed/head-on-any-carrier`.

**Cost.** Over the question's rows on two bodies of chart edges (`f64`,
opt level 1, before and after): the circle elbows, 24 to 31 s either way,
216 readings in 2.5 ms, the slowest 40 µs; the pinned corner, 0.43 to
0.45 s before and 0.38 to 0.39 s after, 120 readings in 3.1 ms, the
slowest 180 µs. None of them landed in the band's gap.

**A spline carrier is the dear one.** Against a sphere or a torus one
reading of a section spline takes about 0.24 s at opt level 1, once per
lift of the face. `EdgeErrors::of` asked a periodic edge's certificate for
the span's clamped view, where the support holds the stored loop, so every
periodic section was derived again at rest: 288 readings, 61 s of the 100 s
of `cell_region_bodies::a_cell_off_a_face_a_spline_section_bounds_is_dropped`,
which takes 45 s with the stored carrier asked for. What still pays it: a
moved body's section splines, and a spline edge with no certificate on a
curved analytic face (none was met).
