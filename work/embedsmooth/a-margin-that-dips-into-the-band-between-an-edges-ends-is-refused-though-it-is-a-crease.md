---
id: a-margin-that-dips-into-the-band-between-an-edges-ends-is-refused-though-it-is-a-crease
kind: issue
title: A margin that dips into the band between an edge's ends is refused, though the edge is a crease to within ε
status: open
opened: 2026-12-23
priority: P1
cost: M
---

**What happens.** By the rule Ev answered yes to on PR 9884, a crease's
sign is a claim about distance: the faces part past the band on its
side, and nowhere lean the other way by more than ε. An edge whose
margin falls into the band between its ends and comes back on the same
side satisfies that, and is refused as mixed
(`crates/geom-brep/src/contact.rs`; `MixedDihedral` in
`crates/topo/src/validate.rs`). The refusal asserts nothing false; it
refuses more than the rule does.

**Why it is not folded into the end reading.** An end is read one order
down from its vertex. A dip between the ends has no vertex, and a
station that reads smooth there does not tell a dip from a stretch of
real tangency. Reading it needs a bound on how far the faces lean across
the dip.

**A body that needs it** (2026-12-24, LOFTMATCH's turning-seam lane, so
P1 from P3). A square of side 2, a circle of radius 1 in four arcs and
the same square, a unit apart, lofted at v-degree 2 and matched in order.
Each of the four seams reads the dihedral's sine 0.97 at a square, 0 at
the circle, where both walls are tangent to the circle's own smooth joint,
and 0.97 at the other square, both walls' normals clear of zero and
aligned throughout. The same at radius 0.5 and 1.3. So nothing turns, no
vertex belongs there (geom-brep's C7), and the loft is refused at rest
with `MixedStations::Class { transverse: 3, smooth: 4 }` four times. Any
loft at v-degree 2 or more through a round section between two cornered
ones does this. Pinned as refused by `sweep`'s
`a_seam_that_turns_is_two_edges::a_crease_that_touches_flat_gets_no_vertex`.

**A second body, at ε 1e-6 alone** (2026-12-24, the same lane). A square
whose side is an arc of bulge `tan(π/8)`, `tan 50°` and `tan 30°` in three
sections, at v-degree 2. Two seams of the arc's wall crease one way, come
within some 3e-6 m of flat at 0.507 of their length and return. At the
default ε the loft builds. At 1e-6 each is refused
`MixedStations::Turn { sign: false }`, a crossing beside a touch
(`sweep`'s `degree1_loft_slabs::an_arc_refined_at_non_uniform_breaks_lofts_at_degree_two_with_creased_seams`).
