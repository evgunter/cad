---
id: a-plane-face-whose-every-vertex-lies-in-one-cell-is-read-by-no-presentation
kind: issue
title: A plane face a few hundred epsilon across, every vertex in one cell at the depth floor, is read by no presentation: a needle's sliver face in its difference refuses at depth 40
status: open
opened: 2026-12-06
priority: P2
cost: M
---


## Finding

Traced by EMBEDCHART's lane `embedchart/departure-planar-edge`
(2026-12-06), on `embedgate/gate-measure` with main `155ff74153` merged
and the measure-only reading of
`an-acute-two-line-plane-corner-reads-its-ray-and-its-pieces-through-a-cancelling-bisector`
switched on (`TMP_RAY`, `TMP_QUAD`), so it is the refusal behind that
row's on its witness. Ground: `present_plane` (EMBEDCORNER's) and the
walk's depth floor (EMBEDWALK's `clearance.rs`).

**Witness.** `topo::all
contact9_side_codes::a_pierce_reads_a_dipping_edge_at_its_far_vertex`,
`1 mm edges`, its − (the slab less the needle): plane `1v1` (the slab's
top, notched by the needle's sliver) against plane `8v5` (a needle face
cut by the slab top) across edge `17v1`, near vertex `14v1`, at the
needle's far end (`x = 10`), where the sliver's short side is `5e-7` m
(500ε). At `Budget(Depth 40)`: `1v1`'s cell is `3.8e-5` m square and
holds three line edges `[4, 5, 6]` at `14v1`; `8v5`'s cell
(`7.1e-7 × 3.5e-7` in its chart) holds the whole face, three edges and
all three vertices `11v3`, `12v1`, `14v1`. Both are `Local`: the
three-edge arm reads a strip's end only where the cell holds the
corner's vertex and its cap's, never a third.

A cell holding every vertex of a face is presented by no reading at any
depth, but it is typed `Local`, so the walk spends the depth budget
first. The face's features are below the depth floor's cell on the
partner's chart (the slab's 40 m chart reaches `3.8e-5` m at depth 40),
so the pair cannot be split apart either. Whether that is a reading
owed (a whole small convex face is its own presentation: the triangle
as a convex polygon, enclosed by a parallelogram on its shared edge) or
a refusal with its own name is the unit's question.

## Measured on the gate's landing census (2026-12-15): the closest owner, unconfirmed

The EMBEDGATE landing census traced one red of PR 9341's closure run
(run 49464544852) to this row's family; that it belongs here is not
confirmed. The test is valid on main `adb627477f` and refused on
`embedgate/gate` `9c2e89f274`, so it is a **gate-landing blocker**. The
probe was measurement only, in CI's closure config: a print at each
`Uncertified { Departure }` refusal and at `first_order`'s `Split`
returns.

`sweep::all` `join_pierce_runs_sweep::the_outer_lane_prefers_a_clean_arc_at_an_exact_tie`
(`crates/sweep/tests/join_pierce_runs_sweep.rs:1981`, "ba U") is
refused `Uncertified { 13v11, 20v1, Vertex(41v1), Departure }`, plane
against plane. Before that, in the same run, the pair `9v1`/`11v5` at
`8v1` reaches the floor too.
- Both are at depth 76, at a vertex each pair shares alone
  (`Near { edges: [], vertices: [v] }`).
- `CellBudget::Depth` turns the Departure split into the refusal
  (`crates/topo/src/clearance.rs:2731`).
- Every split on the way is `first_order`'s unpresented return
  (`crates/topo/src/injective.rs:18292`), with one plane face
  `Unpresented::Local(None)` at every depth: the cell holds more
  boundary than a presentation reads, and no axis is named.

What extra boundary those cells hold was not read. So whether it is
this row's whole small face, or another plane presentation that is
`Local` at a vertex, is open.


## The unit's question answered for convex line faces (2026-12-17, `embedcorner/thin-face-cap`, PR 9513)

PR 9513 makes it a reading: a cell holding every edge of a one-loop
plane face of three or more line edges, convex by sign, reads the face
whole, in the frame of a corner on what the pair shares. The three-edge
arm falls back to it where neither corner of an end reads, so a
needle's sliver triangle held whole is read. A face with a curved
edge, a ring or a reflex corner held whole is still `Local`.

Measured on `embedcorner/thin-face-cap-measure` (the gate merge with
this reading): the census red
`join_pierce_runs_sweep::the_outer_lane_prefers_a_clean_arc_at_an_exact_tie`
still refuses `Uncertified` on `13v…` ("ba U", probe run 50006153275),
so it is not this row's whole face, or not only.
This row's own witness,
`contact9_side_codes::a_pierce_reads_a_dipping_edge_at_its_far_vertex`,
passes on the same gate merge with the reading (probe run 50018722495).
It was not run there without the reading, and its trace above needed
the measure-only readings `TMP_RAY`/`TMP_QUAD`, so this does not show
that the reading moved it.

Narrowed on PR 9513: the reading is read only where the face is no
wider than twice the band across one of its edges (a body's wide faces
read whole in its first cell moved two pinned refusals; noted on the
strip-middle row). Measured on the gate merge with the narrowed reading
(probe run 50042650231): this row's witness
`contact9_side_codes::a_pierce_reads_a_dipping_edge_at_its_far_vertex`
refuses again ("1 mm edges: −", `Uncertified`, Departure arm), so the
face it needs read whole is wider than twice the band across every
edge, and the unguarded reading was what passed it. The census red
`the_outer_lane_prefers_a_clean_arc_at_an_exact_tie` still refuses
`Uncertified` on `13v…`. This row stays open: a wide face held whole
needs a reading that does not certify a body in its first cell.

**The factor 2 is the open design question** (PR 9513's fix pass). It
is measured, not derived: at the band itself the slab's `1.002·Kε` end
is decided wide yet keeps every edge in every cell walked. It is
guarded from below by the slow-set body row
`a_thin_slabs_end_faces_are_read_whole_in_every_pose` (red with no
halving) and pinned from above by the unit row
`a_whole_face_not_convex_or_shared_off_its_frame_is_local` (a face two
and a half bands across is `Local`; red at a factor of 3). The guard
decides only whether the arm answers, so a larger factor certifies
nothing wrongly; it reads more faces whole in early cells, which is
what moved the two pinned refusals. A derived bound would read the far
side as `Local::of` does in the cells actually walked: the cell's reach
plus rounding.

## Not needed on one shared edge between two flat faces (2026-12-24, `embedgate/flat-wall-by-its-vertices`)

Two plane faces that share one edge and no vertex past its ends are now read
without being presented (`injective.rs`, `flat_walls_part`): one bounded by
lines alone is signed off the other's plane at its edges' ends, at any width,
convex or not. This row's
witness and its twin `a_vertex_pair_reads_a_dipping_chord_at_its_far_vertex`
pass with it on a trial merge of the gate, and are refused there without it.

**What stays open here:** a face held whole that shares two edges or a vertex
alone, or whose partner is curved
(`a-small-flat-wall-against-a-curved-partner-is-read-only-under-twice-the-band`),
is still read whole only under twice the band (`whole`). The factor's question
stands for those.

**The two pins that kept the factor** now ask other bodies, since their pairs
across one edge are certified whole. That is not so of every polyhedron: a pair
that shares two collinear edges, or another vertex, is still read in cells.
`self_intersection_ends_at_its_first_refusal` asks a pipe, and the comb it asked
holds and has a row of its own.
`a_budget_refusal_names_its_two_faces_and_ends_the_ask` asks a rod for the
departure leg, and the plate still refuses, for its depth.
