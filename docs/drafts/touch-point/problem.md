# A rim that touches a face at one point

Read and measured on `embedgate/gate` 04990b3bc3b at ε = 1e-9. Facts only.

## The bodies

A plate, `y ≤ 2`, `z ∈ [0, 1]`. A rod of radius 1/2 stands beside it, its axis
on `x = 0, y = 2.5`, `z ∈ [0.25, 0.75]`, so that its wall touches the plate's side
face along the line `x = 0, y = 2`. A box over both tops, from `z = 0.6` up,
joins them into one solid.

```
  cut at x = 0                      seen from below, at z = 0.25
        ______________                         ___
       |     box      |                      /     \
 z=0.6 |____ ________ |  <- upper end       |  cap  |      (rod)
  plate     |  rod   |                       \ ___ /
            |        |                 ----------P----------  y = 2
 z=0.25     P________|  <- P                   plate
            |
```

The touch line runs from `z = 0.6`, under the box, down to `P = (0, 2, 0.25)`. At
`P` the rod's lower cap circle touches the plate's face. `P` is inside the
circle's arc and inside the face, and no vertex is there.

**Why it is valid.** Next to the line and to `P`, the plate's material is at `y < 2`
and the rod's at `y > 2`. The two meet on the line and nowhere else below the box.
One solid touches itself there, and no material overlaps.

Three tests in `crates/sweep/tests/face_face_touch.rs` hold it:

- `a_rod_on_a_plate_records_its_touch_and_a_bridge_lands_it`;
- `a_bridged_rods_unrecorded_tangent_line_refuses_and_its_carried_record_passes`,
  which builds it with the plate first and with the rod first;
- `a_cut_reads_the_records_its_tools_solids_hold`, where it is one of the four
  solids of a cut's tool.

The first union returns three records of the touch: the two faces, and each of the rod's
two cap circles with the plate's face. The tests hand the box's union the first
record alone. What follows was measured with all three handed on. The box covers
the upper circle's touch, so one circle's record is left.

## What is refused, in order

1. **The circle's record is no tie**: `SelfContactUnread { EdgeFaceOffPlanes }`. An
   edge–face record is read as an overlap of a line edge with a plane or a
   cylinder face (`one_overlap`, `crates/topo/src/census/ties.rs:614`; the refusal, `:622`).
2. **The faces' record is no tie**: `SelfContactUnread { FaceFaceEndUnrecorded }`.
   Each end of a touch line has to be a point that both faces hold by name
   (`touch_of`, `ties.rs:1278`). The points it can take are recorded
   meetings of two edges, and vertices (`points_on_both`, `ties.rs:1323`).
   With the line no tie, the sides at its upper end do not read either.

To see past these, the circle was split at `P` on a copy of the body, and its
record given to the new vertex. Both refusals went, and the upper end's sides
read. Then:

3. **The sides at `P`** are undecided: `BoundaryCrossesItselfUndecided {
   Curved(Unreadable) }`. They are read by `tied_point_sides` (`ties.rs:798`) and
   `held_verdict` (`crates/topo/src/census.rs:11933`).
4. **The embedding question** refuses `Uncertified { arm: Departure }`, the shared
   cell being the vertex at `P`, on two faces: the plate's side
   face and the rod's lower cap (the plane `z = 0.25`)
   (`departure_of`, `crates/topo/src/injective.rs:28543`).

Tier 3 also refuses the split copy, `JoinableVertexAtRest`: the new vertex joins
two arcs of one circle.

## What the kernel promises

- **DESIGN `[topology.records]`** (`docs/DESIGN.md:1001`): "A contact record is a pair of the
  body's cells, one from each touching shell (or two of one shell, where a piece
  touches itself), whose interiors meet, and its backing".
- **DESIGN `[topology.tiers]`** (`:917`): "Only the op that made a meeting can state it; the
  gate never infers one [...] The gate confirms each record and reads the sides at
  every tie. A tie it cannot read refuses typed, naming it."
- **DESIGN, maximal edges** (`:1048`): "A finished body is the unique complex with
  maximal faces and edges over its face partition, up to where each closed edge's
  conventional vertex and each wrap edge to a chart singularity sits."
- **README C3, record kinds** (`crates/topo/README.md:200`): "A point touch is two cells whose
  insides meet at separate points without crossing. The point is found in closed
  form, or for two edges by bisection. It is certified to be strictly inside both.
  Where a face is one of the two, `κ_rel` must also be clearly positive. Whether the
  solids cross there is read from the faces round it."
- **README C3, curve touch** (`:185`): "A record of the touch at each end bounds it, unless it
  closes. An end with none is `UnrecordedContact`."
- **README, records and sides** (`:171`): "A record licenses a coincidence, and never a side."
- **README, a vertex inside a face** (`:744`): "The face lies on its own carrier, and
  what rests on it has to leave that carrier at first order."
- **README, whose tangency** (`:922`): "Tier 3 decided that they part. The question reads how
  deep they could still cross. If tier 3 has no such fact, it refuses."
- **README, one ε** (`:912`): "The error of the shared vertex or edge itself is held within ε
  separately. Two readings hold it, or a rim's, together with the depth in one ε".

A length that bears on the last: a circle of radius 1/2 whose lowest point is ε = 1e-9
past the plane is past it over a chord of 6e-5.

## What must still be refused

- the same body with the rim sunk 1.5 ε into the plate at `P`;
- the rod turned there, so that its material is on the plate's side;
- a point whose record names the wrong edge;
- two touches 3 ε apart.

## How much it stands for

- **In the census** (`reds.tsv`, class TIE-tangent): the three tests above, of 15 rows. Nine
  others, in sweep's slow set, pass on this tip.
- **In editor-core**, three more rows of the class. One is this body, built from a
  document with every record handed on, and refuses as in 1 above:
  `a_bridges_minted_edges_meeting_is_quiet_under_its_gap`. The other two (`a_slab_across_…` in
  `union_fold_face_face_touch.rs`) refuse for another reason on this tip: tier 3's
  `RingMeetsOuter`, before any record is read.
- **Related row**: `a-face-corner-on-a-tangent-rim-has-no-second-order-reading` (P2).

**Who reads an edge–face record today:**

- the confirm, for a curved edge by `census::point::edge_face`
  (`crates/topo/src/census/point.rs:421`), which finds `P` in closed form and
  confirms this record;
- the gate's ties, `self_ties` (`ties.rs`);
- tier 3's meetings, each held to a record (`validate.rs`, `census::unbacked`);
- the boolean: it carries the record onto the pieces of a divided edge or
  face (`boolean/records.rs`, `landings`), and reads it for an edge that lies in a face
  (`boolean/slit.rs:1814`, `riders`);
- editor-core's clearance, for a contact between two selections
  (`crates/editor-core/src/clearance.rs`, `recorded_contact`).

## Open

- What stands behind refusals 3 and 4 is not known.
- Which condition of the link reading makes 3 unreadable was not traced.
