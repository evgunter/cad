---
id: a-leaned-arcs-wall-over-a-boxed-lean-is-not-shown-to-hold-its-strut
kind: issue
title: An arc extruded along a vector over a box refuses to certify its strut on its wall, where the lean is not fixed
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by `lathe/oblique-arcs`, which let an arc extrude along any vector.

`extrude`'s strut runs along the vector's unit direction, and an arc's wall
is the sketch frame turned by the lean (`Surface::swept_from_circle`,
`crates/geom/src/surfaces/elliptic.rs`). Over the reals the strut is a
ruling of the wall. Over a box on which the lean is not fixed, each carries
the lean's width and no expression shows the one on the other, so the strut
refuses to certify: `ExtrudeError::Op`, `DescriptionUncertified`, under
`EnvelopeRead::MapResidual` or `ChartIncidence::Line`.

Measured at `Sym<Interval>` on a disc of two arcs, over a rise boxed to
`[0.95, 1.05]`: an in-plane part of `(0.5, 0.3)` reads the strut off the
wall by `[0, 0.44]` on `xy` and `[0, 6.3]` on a plane turned 0.4 about `x`;
one of `ε/2` by `[0, 0.11]` on `xy`. An upright vector builds over the same
box, as does a `Distance`, and every member builds at `f64`. A profile of
lines builds, since a line's wall is held through its segment.

It is the arc half of
`a-door-reading-a-world-vector-against-a-frame-cancels-only-over-the-reals`,
and it matters once a document can write a slant
(`work/lathe/a-document-cannot-extrude-along-a-tilted-direction.md`): a
parameter that moves a leaning round post's depth or slide is then such a
box. PR 10812's review measured what a user meets: a leaning round post
builds and shows, and a study over its depth or its slide refuses from a
half-width of 1e-9 m and 1e-10 m, where a square post builds at 1e-4 m.

**A slide whose nominal is zero is one of them.** An upright post that a
document may slide builds while the whole box is inside the circular form
(a slide of `0 ± ε/10`, `a_leaning_arcs_wall_across_the_choice_of_form`'s
`a_round_post_builds_over_a_slide_boxed_about_zero`), and past it the wall is
stored elliptic on a frame spun toward a lean that has no direction, which
is no frame at all over a box that holds zero. What closes this row has to
give that box a form too.

## Done when

`a_sweep_keeps_the_frame_it_is_handed`'s disc over a boxed rise builds and
its wall and struts hold every member's, on `xy` and on the turned plane.
