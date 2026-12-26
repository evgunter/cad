---
id: an-edge-that-starts-in-a-sliver-of-a-knot-span-refuses-floor
kind: issue
title: A box whose face stands at a loft's knot refuses the loft: an edge that starts in a sliver of a knot span is not read against a plane
status: closed
opened: 2026-12-24
priority: P0
cost: M
closed: 2026-12-24
---

The loft is a square barrel: half-widths 1, 1.4, 1.4, 1 at z = 0, 1, 2, 3,
v-degree 2 (`sweep::loft_body`). Four stations at degree 2 put its one
inner knot at the middle, z = 1.5. Intersected with a box
whose top or bottom face is z = 1.5, at ε 1e-6, it refuses
`SplineCrossingUnsettled { operand: A, face_of: B, why: Floor }`, either
side. `topo::split` by the same plane builds, and so does the boolean 1e-3
from it.

**Trace.** The corner edge's crossing is bracketed on two adjacent `f64`s,
0.4999999999999999 and 0.5, and is stored at the lower. The child edge past
it starts with a Bézier piece one ulp wide that ends at the knot. The
boolean reads that child against the plane again
(`geom_brep::curve_face::composite::walk::read`). The first piece is within
the band at both its ends, so the walk cuts it, and `cut` refuses at the
floor. The rule for a span end within the band (`near_end`) reads the one
piece that holds the end, and needs that piece's other end past the band.

**The way.** A span end's run may pass a knot: where the pieces at the end
are within the band whole, and they and the first piece past them are
monotone one way, they hold one meeting, the end's. Its run and its arc go
over all of them. Storing the crossing at the knot is no cure, since a
plane a little under ε from the knot leaves a sliver as well.

Rows owed: planes at the knot, and at ±0.3 ε, ±3 ε and ±30 ε from it, both
sides, at three ε, with volumes. Past the knot this waits on [the sliver
span's length](a-cut-a-few-eps-from-a-lofts-knot-refuses-on-the-sliver-span.md) too.

**Closed.** The composite walk joins the pieces that lie within the band
whole to the run at the span's end, or at the knot, that they carry on the
same way (`curve_face/composite/walk.rs`, `EndRun`). Rows:
`composite::knot_run_rows`, `a_barrel_cut_beside_its_knot_is_two_halves`.
