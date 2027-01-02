---
id: a-bodys-edge-ending-at-its-own-walls-corner-refuses-the-ops-behind-its-touch
kind: issue
title: A body's edge that ends at a corner of its own wall refuses some ops at the carry, in one operand order
status: closed
opened: 2026-12-26
closed: 2027-01-02
priority: P1
cost: M
branch: cleavetail/edge-at-own-wall-corner
---

Found while closing
`an-op-where-a-body-touches-its-own-wall-along-an-edge-ends-in-a-classification-invariant`,
whose refusal hid it. At ε 1e-9, `f64`.

`CarryRefused { row: Carried(A), refusal: Unread { record: 0, cells: [Edge, Face] } }`:
the carry cannot read the images of a record that the body *brought* to the op
(its edge lying in its own wall), so the op refuses.

**The body.** By unions: the box `[-2, 2]²`, `z` 0 to 1; on it the slab
`[-1, 1] × [0, 1]`, `z` 1 to 1.2; and on it, standing against the slab's wall by
an edge, the prism over (0, 0), (l, -1), (r, -1), `z` 1 to 1.4, with `l` in
(-1.2, -0.1) and `r` in (0.1, 1.2). The post's edge meets the wall's corner at
one end, `z = 1`, and leaves the wall at its rim, `z = 1.2`.

**The tools.** A prism over a triangle with a corner at the origin and two sides
of 0.7 m, its top at `z = 1.2`, that straddles the wall's plane or lies flush
with it. For one, the sides at 129.2 and 219.2 degrees from `+x`, `z` 1 to 1.2.

**What is seen.** 16 of 1,100 random ops of this family, every one a union with
the body first or, flush, in both orders. Where the tool straddles, `tool ∪ body`
builds at its closed-form volume from the same two solids. Not traced: which image
goes unread, and why the order decides it.

Two more refusals show in the family, both typed and both known.
`EdgeInFace { gap: DividedEndTouched }` and `Unplaced`, for a tool cut from inside
the slab, are `work/parting/the-boolean-parting-refuses-its-rarer-configurations.md`.
`Join(Euler(NotSameFace))`, for a tool flush with the wall, refuses on main too, in
the other order and in the cut and the meet
(`work/tang/a-slab-on-a-bores-rulings-from-inside-refuses-at-the-join-in-every-op.md`
has the same error on a bore; whether it is one fault is not known).

## Closed, 2027-01-02

**What went unread.** The record is of two *edges*: the post's edge crosses the
rim of the slab's wall, which has no vertex there. The tool's top and the slab's
become one face, which takes in the stretch of rim between them, so one image of
the rim is that face, and the carry asks whether the post's edge lies in it. The
edge is whole, `z` 1 to 1.4, and runs upright past the face's corner. The answer
is no.

`run_in_plane_face` (`crates/topo/src/census.rs`) asked first whether the edge
*goes into the face's material* (`dives_in`), by the middle of the edge's first few
zero bands off the plane. That point is 5.5 ε from the corner, in band of it, so the pair was
refused. The question can only take back a run found in the face, and here there
is none.

**Why the order decided it** (the images printed, both orders). With the body
first, the stretch of rim is merged into the face, and the lineage names the face
as its image. With a straddling tool first, that stretch is dropped and has no
image, so no pair with the face is read. Where the tool is flush with the wall, both
orders name the face, and both refused.

**Main fixed it first, at the same place.** `topo: an edge rests in a planar face only
from cut to cut, on the plane at both` (`79672fa0e75`) and `topo: an edge that rests
on one part of a face and dives into another rests on none of it` (`ae2fe5fbd6e`)
have `rests_in_planar_face` find a run first and ask about the dive after. This row
traced the fault apart from them and came to the same change, which is dropped for
theirs. Theirs also answers the edges that this row's version left in band, those
that rise at a slope over the face.

Two rows pin this row's own scenes, which main's rows do not draw: in both orders, a
tool flush with the slab that a post stands against
(`crates/sweep/tests/a_bodys_own_wall_is_read_at_both_ends_of_a_touch.rs`), and the
reading at every slope and bearing (`planar_lane_rows.rs`). Both are red where the dive
is asked first, and so are three of main's.
