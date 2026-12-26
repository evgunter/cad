---
id: a-margin-that-dips-into-the-band-between-an-edges-ends-is-refused-though-it-is-a-crease
kind: issue
title: A margin that dips into the band between an edge's ends is refused, though the edge is a crease to within ε
status: closed
opened: 2026-12-23
priority: P1
cost: M
branch: embedsmooth/crease-ends
closed: 2026-12-25
pr: 10403
refs: [11142]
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
the dip. An ordinary
one needs it, below.

**A square lofted to a circle and back to a square needs it** (2026-12-24,
measured on `loftmatch/turning-seam-build`). At v-degree 2, on each of the
four seams, the sine of the dihedral goes 0.97, 0 at the middle section, and
0.97 again (radius 1 between squares of side 2; the same at radius 0.5 and
1.3). Both walls' normals stay clear of zero and aligned. The walls lie flat
at one point, where the circle's own joint is smooth, and come back to the
same side. Tier 3 refuses it as `MixedDihedral`. The vertex of PR 10571 is no
cure: such a crease has not changed, and has no vertex there
(`crates/geom-brep/README.md`, C7). Any smooth loft through a section whose
joint is smooth, between sections with corners there, is of this shape.
Raised from P3 to P1 on this: it is a verb refusing the next loft that a
person tries. (LOFTMATCH orchestrator)

**A second body, at ε 1e-6 alone** (2026-12-25, LOFTMATCH's turning-seam
lane). A square whose side is an arc of bulge `tan(π/8)`, `tan 50°` and
`tan 30°` in three sections, lofted at v-degree 2. Two seams of the arc's
wall crease one way, come within some 3e-6 m of flat at 0.507 of their
length and return. At the default ε the loft builds. At 1e-6 each is
refused `MixedStations::Turn { sign: false }`, a crossing beside a touch
(`sweep`'s `degree1_loft_slabs::an_arc_refined_at_non_uniform_breaks_lofts_at_degree_two_with_creased_seams`).

## Read 2026-12-26 (nothing run)

Where is a dip told from a turn? Nowhere, but one place holds what it takes. `decide_cover`
(`crates/geom-brep/src/contact.rs`) sorts the decided pieces and returns `Contact::Mixed` at the first two
neighbours whose classes differ, with `sign: false` for a crossing beside a touch. It does not look at the
piece after the touch, so "crossing, touch, crossing of the same sign" and "crossing, then touch to the
end" give the same answer. The whole ordered list `read` is in hand there, so the shape of the dip can be
seen without another walk. What is not in hand is the lean across it: `PieceRead::Touching` carries no
bound, and the bound the rule needs (nowhere the other way by more than ε) would have to be asked of the
touching pieces.

## Closed

PR 10403: a crease is read from two lengths of the whole edge, so a dip within
the band refutes nothing (`contact::decide_cover`). The square lofted to a
circle and back passes tier 3
(`sweep::all a_loft_through_a_smooth_section_is_creased`). Where the faces are
folded, check 4 still refuses a dip, since they come together there with no
vertex between them (`contact::opens_from_ends`).
