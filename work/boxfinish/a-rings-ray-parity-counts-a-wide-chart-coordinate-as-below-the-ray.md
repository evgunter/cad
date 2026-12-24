---
id: a-rings-ray-parity-counts-a-wide-chart-coordinate-as-below-the-ray
kind: issue
title: A ring's ray parity reads a piece's end with width as NaN, which counts as below the ray, so over a box a crossing can be missed and a side read wrong
status: closed
opened: 2026-12-23
priority: P1
cost: M
refs: [the-interval-ring-door-reads-its-shifts-off-point-values-so-it-places-no-ring]
branch: boxfinish/a-rings-side-is-decided
closed: 2026-12-23
pr: 9878
---

Found by the boxed loft's lane, sweeping for readers that take one number out of a wide value without saying
so. Reproduced at the reader (below); no body is known whose count is wrong.

`topo`'s ring placement hands `chain_parity::ray_parity_as` its pieces' extents and ends through
`value_channel()` (`pcurves_rings.rs`, `Piece::ray`, `Piece::boxed`, `Piece::ends`), which is NaN for a value with
width. The clearance is decided at `T`, but the count is not: `v0 > cv || v1 < cv || u1 < cu` and
`parity ^= (s[1] >= cv) != (e[1] >= cv)` compare `f64`s, and a NaN compares false. So an end with width, wholly above the
ray, counts as below it.

**By hand.** Outline `(0, 0), (10, 0), (10, H), (0, 5)` with `H ∈ [6, 7]`, asked about `(3, 2)`: the top edge's right half is
clear of the query and crosses nothing the count sees, so the parity is even and the point inside reads `Out`.

`Outer::from_pieces`' reach folds the same values with `f64::min` and `max`, which drop a NaN, so it is the hull of the
point-valued ends only, and `place_ring` can try too few shifts.

**Fix, not designed.** Decide each end's side of the ray at `T`, and where one is not decided read no
side.

## Measured (2026-12-23)

**At the reader** (`Outer::side` on a plane, the hand outline, at `Interval` and at `Sym<Interval>`, for `H` in `[6, 7]` and
in `[6, 6 + 1e-12]` alike): `(3, 2)`, inside at every member, reads `Out`; `(-1, 2)`, outside at every member, reads `In`.
Each reading holds 12 decided verdicts and no escalation. `f64` reads both right at either end of the box.

**On a body** the count is not reached, by accident and not by type. The one caller in the kernel that asks at a box scalar is
the output merge's role pass on a sphere or a spindle sheet (`merge_faces.rs`, `curved_outline_ring`); the mesh asks at `f64`,
and `Body::face_lift` is public at every scalar. On a sphere the latitudes and the poles are rounded enclosures, so
`Outer::from_pieces`' reach drops them, comes out empty, and the window's arm escalates (`ring_place_arm`) first.

**What that costs a body.** Two wedges of the unit ball, `Revolution::Partial(1)` and `Partial(-1)`, each less a brick over
their shared meridian, then united: at `f64` the two sphere faces merge into one with a ring (8 faces); at `Interval`, over a
box of no width, no slot places the ring, the pair is skipped as `PeriodClosure`, and the union has 9 faces, with 24
`ring_place_arm` escalations on its log. With the reach, the periods, the ring's point and the pieces' ends all read off their
brackets, `Interval` builds the 8 faces with no ring escalation, and `f64` logs what it did. So this row and
`the-interval-ring-door-reads-its-shifts-off-point-values-so-it-places-no-ring` are one fix: the reach mended alone
would bring the count's NaNs within reach.

## Closed

Both rows, by one change (`crates/topo/src/chain_parity.rs`, `ray_parity_as`, whose doc holds the argument): a piece's box is
read by its outer ends, the query by its bracket, and each node two pieces share is one value placed once, at its bracket's
middle, inside both pieces' extents. The ring rule's reach, periods and ring point are brackets too, a spline ring is placed by
its first node's whole box, and an undecided ring leaves an escalation at every scalar. What the reading records is
`a-rings-side-logs-every-clearance-it-read-so-its-record-moves-with-how-far-it-halved`.
