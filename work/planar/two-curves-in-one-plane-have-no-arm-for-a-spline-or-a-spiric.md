---
id: two-curves-in-one-plane-have-no-arm-for-a-spline-or-a-spiric
kind: issue
title: Two curves in one plane have no arm where one is a spline or a spiric, so the plane instance refuses the pair
status: open
priority: P2
opened: 2026-12-24
---

## What

C5 (`crates/geom-brep/README.md`, "Two curves") meets two curves of one
plane by formulas of the plane, and never reads that they are coplanar.
The table has such formulas for lines, circles and ellipses.
`curve_pair::InOnePlane::on_record` (`crates/geom-brep/src/curve_pair/plane.rs`)
refuses any other carrier with `PlanePairRefusal::NoArm`: a spline, a
periodic spline or a spiric.

A plane face can hold those edges. A plane cuts a torus in a spiric, and
a profile's spline segment bounds its cap. `curve_pair::meet` hands such a
pair to the walk (`Method::Walk`), which measures the gap in space, so it
reads the height that C5 says is not read. The instance therefore does not
fall back on it.

## Whom it stops

No one yet: nothing reads the instance. Two units of this program will
meet these edges when they move onto it, and each needs an answer first:

- the at-rest check, `check-9-reads-ring-against-outer-through-the-plane-instance`;
- the census, `the-census-reads-one-plane-records-pairs-through-the-plane-instance`.

A profile of lines, arcs and ellipse arcs does not.

## What would close it

Either the clause says what meets such a pair, or the walk is entered with
both spans charted into the plane, as `plane.rs`'s `Chart` does for the
closed forms. There every height is zero in the numbers. A spline charts
by its control points. A spiric is held on its torus's frame, and has no
charted form today. This is a reading of the clause, and has not been
tried.
