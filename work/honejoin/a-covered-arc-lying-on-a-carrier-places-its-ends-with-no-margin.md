---
id: a-covered-arc-lying-on-a-carrier-places-its-ends-with-no-margin
kind: issue
title: A covered arc lying on a partner's carrier places its ends with no margin, so a surviving record of one would refuse
status: open
opened: 2026-10-10
priority: P3
cost: M
---


## What

The reduction's curved edge-face lane has a covered arm for an arc
that lies on the partner face's carrier (`crates/topo/src/boolean/reduce.rs`,
the `covered && !on_carrier` block that asks `wall_crossing` for
`SpanVerdict::LiesOn` and `parents_distinct_from`). It hands the arc's
two ends to `lying_on` as `ends: [(u, pu, None), (v, pv, None)]`, so an
end placed `In` the curved face is pushed through
`vertex_on_curved_face_at` with no margin.

The arc was decided on the carrier: `CircleRoots::OnSurface` is a Zero
of `constant_residual_roots` (`circle_roots.rs`) or of the torus
meridian deviation (`circle_torus.rs`). So each end is on the carrier
by that decision. Since stage 4 B2 (`contact-records-cite-their-decision`), a
surviving record whose decisions all carry no margin refuses
`ClassificationInvariant` in `ops::cite_rows` ("a contact record
surviving into the result cites no decision"). A record minted on this
lane that survives would therefore refuse where the op built before B2.

The uncovered `(Zero, Zero)` arm of the same lane hands the ends' own
`bool_vertex_face_side` margins (`m1`, `m2`), so it is not affected.

## Reach

Not reached. The B2 dual review (R1) looked for a surviving case and
found none: a peg-in-hole rim collapses as an incidence, and a
cylinder's rim kissing a tilted block refused `CurvedRestUnrecorded`.
That error is retired (CONTACTHOLD's at-rest record, PR 4604, records
the edge–face pair instead), so the rim kiss was re-measured on
2026-10-11: a two-arc drum (`sweep::test_support::disc_of_arcs`) under a
block tilted 0.3 to touch its top rim at one point, at an arc's
interior, at an arc's vertex and between, unioned. All three refuse
before the carry: the arc-interior kiss with "an edge of the second
operand touches or crosses a curved face of the other operand away from
that face's edges", the other two with an unclosed section join. None
reaches `cite_rows`, so the `ClassificationInvariant` is still not
reached. No corpus, test, tour or Python scene reaches it.

## A planar sibling

The planar edge-face lane has the same shape. A conic that
`geom_brep::curve_face::cross` reads lying in a plane face
(`Pose::Lies`, in `reduce.rs`'s conic arm beside the line lane) hands
both its ends to `vertex_on_face` with `on_plane: None`, so an end placed
`In` the face is pushed with no margin. Here the margin is already in
hand: `Pose::Lies` carries the
`MarginDiag` its within-band reader decided the whole span on, so each
end is on the plane by it. Not reached either: a cylinder standing on a
block, its rim in the block's top, unions to one solid with no surviving
record (measured on `sectarms/apex-contact-cites`, 2026-12-15).

A spline face's end placement was a third instance of this shape, and
was reached: `work/sectarms/a-pyramid-apex-touching-a-spline-wall-unions-to-a-contact-record-citing-no-decision.md`.
That one is closed by citing the spline placement's in-trim foot
(`spline_region::Foot`). The foot does not reach the two lanes here,
because their faces are analytic or planar.

One lane does hold the foot and drops it: the lying-arc lane's call to
`vertex_on_curved_face_at` with `on_carrier: None`
(`crates/topo/src/boolean/reduce.rs:7186-7190`) receives `Some(foot)`
on a spline face and still pushes `None`. Whether `lying_on` can reach
a spline face is not established. If it can, cite `foot.margin` there
too, the way `reduce.rs:4472` does (PR 9416 review, 2026-12-15).

## The fix

Carry the `OnSurface` decision's margin out of the circle root doors
(`CircleRoots::OnSurface` and the line door's `Constant`), and hand it
to `lying_on` as each end's margin. That margin is the decision that put
the arc, and so its ends, on the carrier. About 36 sites name
`OnSurface`.

Moved from FLUSH to HONEJOIN on 2026-11-20, by `git mv`, when FLUSH merged into HONEJOIN: FLUSH held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONEJOIN carries.
