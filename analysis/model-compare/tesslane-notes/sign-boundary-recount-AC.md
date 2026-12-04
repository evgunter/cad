Shell-sign lane, RECOUNT parts A and C (read as signed). Tree 520672fe92 + scratch, uncommitted, default ε, debug.
The prototype of the signed read: (1) edge balance by coordinate over every triangle, a collapsed one cancelling itself; (2)/(3): every pair with overlapping boxes is classified EXACTLY (`geom_core::exact::triple_product` under an f64 filter) as PIERCE (an edge strictly through the other's interior), COPLANAR overlap of positive area (same winding: part 2; opposite: part 3), or a touch (edge on edge, corner on triangle, collinear). Where only touches are found, the winding number (f64 solid angles) is sampled 1e-4 of the shortest side behind and in front of each touching triangle at 10 interior points; where nothing pierces, each piece's exact volume sign against its nesting depth is part 3. A pierce is taken as failing part 2 without sampling. That is a prototype's reading of "winds 0 or 1", not the decided one.

A. EVERY AT-REST MESH THE FIRST PROTOTYPE REFUSED
| mesh | f32 | f64 | what it is |
| thin-walled rod δ 1e9, 0.3, 0.1 | fails 2 | fails 2 | 76 pierces each, depth 9.2e-3 to 6.6e-2, coordinates ~1 |
| thin-walled rod δ 0.03 | fails 2 | fails 2 | 156 pierces, depth 1.1e-3 to 1.5e-2 |
| `crossing_rods_keep_no_side...` δ 0.5 (280 tris) | fails 2 | fails 2 | 6 pierces, Cylinder × Cylinder, depth 1.9e-4 to 8.9e-4, coordinates ~1. A true crossing of interiors |
| `round_inputs_never_refuse` δ 2.5e-4, 5e-4, 1e-3 (308 tris) | PASSES | passes | a TOUCH. One pair, edge on edge, 0 pierces; 20 winding samples all 1 behind, 0 in front |
| cone through its apex δ 2e-4 (19,528 tris) ×2 | PASSES | passes | collapsed triangles cancel; 0 unbalanced edges, 0 pierces |
| slab with two tangent rods, 8 δ | passes | passes | one edge of four triangles, balanced; no meeting off a shared edge |
| block less two tangent bores, 8 δ | passes | passes | the same |
| rod less a bore tangent inside, 5 δ (it meshes from 0.03 down) | passes | passes | the same |
So under the read as signed the at-rest refusals are the thin-walled rod (4 δ) and the crossing rods (1 δ): true crossings, on f32 and f64 alike, both cured by a finer δ. All three cusp bodies pass at every δ.
What the narrowing did in the five f32-only ones:
- `round_inputs` ×3: triangles [0,2,5] and [5,10,11] of two Plane faces. Every corner but one narrows to x = −z bit for bit (coordinates 0.03 to 0.2); corner 0 keeps x = 6.1e-18 (1.2e-17 at the larger scale), z = 0. An edge then meets the neighbour's plane exactly on its edge: a touch of depth 0 at a point, no interiors crossed. In f64 the same corners are off that plane by rounding and nothing is exactly incident.
- the cone ×2: the body sits about 916 from the origin, where one f32 step is 6.1e-5; at δ 2e-4 neighbouring points near the apex are 5.5e-6 apart, so 94 (89) ids land on one f32 coordinate and 186 (178) triangles lose a corner. Their edges cancel; nothing moves through anything. The first wording's "3 edges not used twice" in one of the two is those cancelling edges.
A NEW f64 FACT from the same row: the cone through its apex at δ 2e-6, 0.02 and 0.06 (19,528 triangles, at rest) FAILS part 2 on f64 and passes on f32: 1, 4 and 2 pierces between fan triangles sharing the apex-side corner, depth 3.2e-21 at coordinates 0.01, 2.6e-18 to 1.1e-15 at coordinates 102, 9.7e-16 to 1.7e-15 at coordinates 307: one hundredth to one tenth of an f64 step of the coordinates. That is part B's class, and I expect most of the 137 to be it; B will count them.

C. THE FOUR-TRIANGLE LINE, IN THE BODY
| body | the line | faces at it | records the op's result holds |
| `short_arcs_at_a_crescents_tip` and `..._turned_tip_at_the_finest_band`: 24 meshes (δ 5e-3, 132 tris), all at rest | TWO edges between ONE vertex pair, opposite ways, both Line carriers on one line (x ≈ 0.3), one chord each | 4, all Plane (two per edge) | not read: the rows do not print them and I did not instrument the Boolean there |
| a rod less a bore tangent inside | two Line edges between one vertex pair | 4 Cylinder | 1: `Contact { Edge, Edge }` (cites two decided) |
| a block less two tangent bores | two Line edges between one vertex pair | 4 Cylinder | 1: `Contact { Edge, Edge }` |
| a slab with two tangent rods | two Line edges sharing ONE vertex; their other ends are two vertices at one point | 4 Cylinder | 2: `Contact { Vertex, Vertex }` and `Contact { Edge, Edge }` |
- Every one of these 24 + 21 meshes: one mesh edge of count 4, balanced; the read as signed passes it on f32 and f64; the first wording refused it; sign check Ok. The other 30 meshes of the two sweep rows have no such edge.
- THE GATE: `topo::finish(topo::Built::of(body.clone()), tol)`, a clone carrying NO records, finishes all five bodies: the at-rest gate admits the line with no record handed to it. The reader of a collinear overlap is `topo::census::ee_collinear_lane` (then `ee_overlap_sides`); its doc says two straight edges sharing a point key at BOTH bounds "are one segment by structure, which owes no record (D1)", which is the sweep rows' shape and two of mine. I READ that function; I did not trace that it is the path taken, and it does not explain the slab with two rods, whose edges share one bound only and which also finishes with no record. `docs/DESIGN.md` tier 3 says the gate reads a coincidence's wedges "backed by a record and nothing else".
Not done yet: B, D, E. Tell me if C wants the trace before B.
