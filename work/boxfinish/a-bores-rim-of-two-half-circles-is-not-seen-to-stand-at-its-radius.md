---
id: a-bores-rim-of-two-half-circles-is-not-seen-to-stand-at-its-radius
kind: issue
title: A bore's rim of two half circles is not seen to stand from its axis at its radius over a box: each half's crest is asked where the axis has no azimuth
status: closed
opened: 2026-12-26
priority: P2
cost: E
closed: 2026-12-27
---

Every point of a circle stands from the circle's own axis at its radius. Where the rim is one closed edge, as a revolve
leaves it, `geom`'s cover reads that: `ArcWindow::at_crest` (`crates/geom/src/curves/boxes.rs`) answers the whole turn's
value without a question. Where the rim is two half circles, as the extrude of a circle leaves it, each half asks whether
its span holds the crest nearest the site, by a `select` on `min(π − h, A·cos h − (p·cos m + q·sin m))`. A site on the axis
has no azimuth, so `p = q = A = 0` and the question is an exact tie. Both answers are the radius there, and the tier keeps
the `select` as an unknown: it takes an arm on a certified sign alone (`SymOp::Select` in `crates/geom-core/src/sym.rs`,
which says that it does not fold equal arms).

**Measured** (2026-12-26), a ring of outer radius 0.75 extruded by 0.2, its bore's radius boxed at 0.25 ± 2.5e-4,
`topo::face_nearest` of a cap from the axis, less the radius: the distance's early form is a tree of `min` and `max` over
`select(min(…), 3/4, 3/4)` and `|r|`, and the difference is undecided over the box, on [-7.5e-4, 5e-4]. The same ring
revolved from its rectangle stands at `|r|` by identity
(`crates/sweep/tests/a_flat_ring_stands_from_its_axis_by_its_bores_radius.rs`).

**What it costs**: no document is known to turn on it. A plate with an extruded hole and a pin of the same radius was the
candidate, and it is held open by another question
(a ray from the pin's own seam along the bore's, which a PR of its own takes); no depth gap of it is open.

**Ways**, neither tried. First: a circle's own axis stands at the radius from every arc of it, and how the rim was built
says that the line is its axis, so an arc's distance from it is the whole circle's, with nothing measured. Second, and more
general: a `select` whose two arms have one form is that form. That drops a decision that may have no value at some member,
so it needs the argument for why no member's own answer is lost.

**Done when** the extruded ring of that test stands at its bore's radius by identity as the revolved one does.

## What was done

**A decision's enclosure enters a function atom that is a constant** (`enclose_indet` in
`crates/geom-core/src/sym/signed.rs`). Neither way above was taken. The question kept here was
`select(min(π − 2·|atan 1|, 0), r, r)`: a circle's half turn is written `4·atan 1`, and no enclosure entered an `atan`,
so the `min` stayed open and the `select` with it. An argument that reaches a parameter still declines, so no sign of a
function comes off the box. Both rings now stand at their bore's radius by identity, at 2.5e-4 and at 1e-6
(`an_extruded_rings_least_from_its_axis_is_its_bores_radius_over_a_box`).

**What it costs**: a drive of a document with extruded bores takes 8 to 15% longer (a pin in a ring under a union 2.9 to
3.3 s, a press fit's refused drive 121 to 134 s). By a count of instructions on the first, three quarters of the rise is
the reduction of the forms that the taken arms carry into their parents, and a tenth is the enclosing. Keeping each
constant's enclosure for the leaf saved no time, so none is kept. The plate, the annulus, the link, the bracket and the
rounded pad take what they took. No document is known to certify on it that did not.
