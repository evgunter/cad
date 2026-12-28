---
id: the-gate-has-no-tie-reading-for-an-edge-on-a-face-inside-a-solid
kind: issue
title: The at-rest gate has no tie reading for an edge lying on a face of its own solid, and refuses SelfContactUnread (EdgeFace)
status: open
opened: 2026-12-07
priority: P2
cost: H
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate]
---



## Finding

The gate reads a confirmed record inside one solid as a tie only for two vertices and for two line edges end to end (`census::self_ties`, `crates/topo/src/census/ties.rs`, PR 8650). An edge–face record (an edge whose interior meets a face's) refuses `SelfContactUnread { kind: EdgeFace }`. The Boolean parts a line lying in a face into two coincident edges (`boolean/slit.rs` `part_riders`), so its own results hold none at rest. A door that leaves one would refuse here.

## Count

Measured on `embedgate/record-ties` (PR 8650), 2026-12-06:

- 0 tests: `topo` and `editor-core`, every `ci`-profile test, plus `topo`'s slit, pinch and one-line files with the slow set.
- 13 `sweep::all` files run whole, 126 tests (the edge–edge `touch_union` files and the keel/slit files): 1: `reach_continuation::a_covered_touch_no_vertex_splits_answers_in_both_orders` (the comb, A ∪ B).
- Lane C's census on `embedgate/gate` did not list the kind.

## Measured after the vertex ties (2026-12-07)

Measured on `embedgate/vertex-face-ties` (PR 8737, now in the gate), locally, in CI's build configuration:

- `topo` + `editor-core`, every `ci`-profile test: 2 refuse EdgeFace: `a_face_inside_an_edges_wedge_refuses_at_tier_3_prime::a_ridge_resting_on_its_own_solids_floor_passes_tier_3_prime` and `three_solids_on_one_line::the_plate_joins_an_edge_lying_in_a_face_as_one_body`.
- Named groups with the slow set: 5 refuse EdgeFace: `three_solids_on_one_line` ×4 and `a_ridge_resting…`. Each moved there from VertexFace.
- The orchestrator's figure of about 9 counts further groups outside this set.

## Spec

Branch `embedgate/edge-face-ties`, stacked on `embedgate/edge-span-ties` (PR 8750); PR into `embedgate/gate`. The rule is ratified (PR 8574): a confirmed record is a tie, tier 3′ reads its sides, and the question reads it as a shared cell and examines the rest. The gate infers no tie, reads only confirmed records, refuses typed what it cannot read, and never reads Ok on anything unread. Planes and lines only: both the edge and the face, and the edge's own faces, are planar; anything else refuses typed.

**What the record states.** A confirmed edge–face record of line edge `e` and planar face `f` states that part of `e` lies in `f`'s interior. The confirm reads this as overlap cells: `e` cut at `f`'s boundary vertices on it and at `f`'s boundary crossings, each cell whose middle `f` holds `In` (`confirm_edge_face`, `ef_overlap_cells`). It does not state where the overlap ends; the end records do.

**The reading: 8737's puncture, extended to a slit.** The part of `e` in `f` is one shared edge between `e`'s faces and `f`. Inside the question only:
1. **`e` is pieced** as in PR 8729 and PR 8750: cut at each named end of the overlap that lies inside `e`.
2. **`f` gains a rimless edge**, a slit. Its lifted boundary holds the overlap piece of `e` as a rim, under that piece's name (`piece_key` of `e`'s piece), with two uses: one each way, one for each side of `f` along it, as a seam does. Its ends are the overlap's two end names, each a vertex of `f`'s lifted boundary.
   - An end inside `f` is a puncture, as in 8737.
   - An end on `f`'s rim is a vertex of `f`'s rim. Where it lies inside a rim edge, that edge is cut there (8729).
   - `Shared::of` then reads the piece as an edge `f` shares with `e`'s two faces, and both ends as shared vertices.
3. **Runs.** `f` keeps a run from the piece: tier 3's run of `f` from `e` stands in for the piece, as the edge run does for a cut piece. `f` also keeps a run from each end, as at a vertex tie. Tier 3′ keeps these in the verdict (`keep_record_ties`).

**Ends: each named by a record or a key, never by where it lies** (the same rule as `EdgeSpanEndUnrecorded`). Each end of the overlap is one of:
- **`e`'s own vertex inside `f`**: a confirmed vertex–face record of that vertex on `f`.
  - Caveat: the census's `Declared::index` lets an edge–face record back the vertex-on-face event at `e`'s conventional vertices. A door may therefore have folded that vertex–face record into the edge–face one. That is the doors' gap, and the census below counts it.
- **a vertex of `f`'s rim inside `e`**: a confirmed vertex–edge record of that vertex on `e` (8729's cut).
- **an end of `e` at a vertex of `f`'s rim**: one vertex, one point key or a vertex–vertex record.
- **an end of `e` inside an edge of `f`'s rim**: a confirmed vertex–edge record of that end on that edge (`a-face-parted-after-a-substitution-does-not-union-on-the-gate`, 2026-12-23).
- **`e` crossing an edge of `f`'s rim at a point inside both**: a confirmed edge–edge record of the two, a point tie the gate reads and places itself. It ends the slit only where the overlap crosses that rim edge, at that point (2026-12-23). With no such record it refuses `EdgeFaceAcrossRim`.

The names are candidates: the overlap's two bounds each take the one that lies there, and a name at neither is no end (PR 10236). A bound with no name refuses: `EdgeFaceAcrossRim` where the edge crosses the rim there, `EdgeFaceEndUnrecorded` where a vertex is. Two names at one bound that no record or key joins refuse `EdgeFace`.

**Cases.**
- **Partly over the face**: one end inside `f` (a vertex–face end) and one on its rim (a vertex–edge or common end). `e` is pieced at both; only the piece between them is the slit.
- **Ending on the rim**: the slit's end is a vertex of `f`'s rim, cut into a rim edge where it lies inside one.
- **Wholly inside**: both ends are vertex–face punctures.
- **Across the face from rim to rim**: the slit divides nothing (the body keeps `f` whole). Both ends are rim vertices.
- **Several overlap cells of one record** (`e` leaving and re-entering a non-convex `f`): each cell is a slit with its own two named ends. All must be named.

**Sides.** Not read at the gate today. The census's own reading exists: `edge_in_own_face` judges the edge's wedge against the face's two sheets at a cell's middle. It runs in pass 4 (`ef_overlap_lane`), the discovery direction, which the gate does not run. The confirm only computes the cells. This unit wires it in at the gate: for each edge–face tie, at each overlap cell's middle, as `tied_point_sides` wires `sweep_self_touch_points`. A crossing or unread verdict refuses with the census's own typed finding. The slit's ends are tied points, read through 8737's and 8729's sides.

**Classes.** A slit piece of `e` that is also a span piece (8750) or a cut piece in another class refuses `EdgeFaceOnTiedEdge`. Only one tie reading per piece. A slit and a span on different pieces of one edge are both read (`a-slit-on-an-edge-another-tie-reads-as-pieces-refuses`, 2026-12-23), and no body measured has a piece in both.

**Refused, typed:**
- `EdgeFaceOffPlanes` (a curve, a curved `f`, or a curved face of `e`);
- `EdgeFaceEndUnrecorded`;
- `EdgeFaceAcrossRim`;
- `EdgeFaceOnTiedEdge`;
- `EdgeFaceUnrecordedPair` (an edge tied to `e` over a piece of the slit, with no record of its own on `f`);
- `EdgeFace` for two names at one end that are not one point, and for more or fewer than one overlap.

**Pins.**
- At the gate, Boolean-built where a Boolean builds the shape:
  - the census's `a_ridge_resting_on_its_own_solids_floor_passes_tier_3_prime` and `the_plate_joins_an_edge_lying_in_a_face_as_one_body`, if no other kind holds them;
  - otherwise a ridge's edge on a floor joined into one solid: certifies;
  - with the edge–face record dropped: refuses `BoundaryMeetsItself`;
  - with an end record dropped: refuses `EdgeFaceEndUnrecorded`.
- At the question by graft (cube plus parts), ties set directly: partly over, ending on the rim, wholly inside, rim to rim (each Embedded).
- **Tie plus a crossing**: a block through `f` elsewhere gives `Crosses`, and so does a block through `e` past the overlap.
- **Wrong-sided**: the edge's wedge reaching into `f`'s material refuses at the gate's sides reading, pinned at `self_ties`.
- `kind_rows`: EdgeFace moves to read, and a row for each new kind.

**Mutants** (each red on a named pin): no slit; the slit with one use; no run; sides not read (the `edge_in_own_face` wiring dropped); an end inferred from position; the across-rim case allowed.

**Census to report:** EdgeFace before and after:
- every `ci`-profile test of `topo` + `editor-core`;
- the named groups with the slow set;
- the editor-core groups that hide their kind, read by a local, uncommitted `eprintln!`;
- `sweep::all`'s comb test (`reach_continuation::a_covered_touch_no_vertex_splits_answers_in_both_orders`).

The PR also gives `EdgeFaceEndUnrecorded` and `EdgeFaceAcrossRim` by door, with a `work/heldrecords/` row for each door missing an end record.

Review tier: dual Opus.

## An edge along a cylinder's ruling

Read since 2026-12-24, as a slit of the wall, where the edge's own faces are planes and its
own record is held. The reading is the plane's: each end named by a record, the sides at
the overlap's middle, the wall's part of a cell either side of the slit, and the loops' one
visit cut in two where the slit ends on the rim (`injective::Boundary::visits_of`). The slit has no
row on the wall, so its ruling is read off its two ends (`clearance::slit_on_a_cylinder`).

It freed `sweep::all a_pierce_held_in_a_curved_face`'s
`a_cylinder_wall_holding_the_pierce_builds_in_every_op_and_order`,
`a_ringed_wall_holding_the_pierce_builds_either_operand_first_and_pocketed_last`, and
`a_wall_the_ruling_pierces_twice_builds_in_every_op_and_order` with PR 10301, which reads the
sides where a line crosses the wall's rim. Each holds a square prism's edge on a rod's wall.

`EdgeFaceOffPlanes` still refuses an edge on any other curved face, a curved edge, and an
edge with a curved face of its own. An edge on a cylinder for only a
stretch of its length is `an-edge-on-a-cylinder-for-only-a-stretch-is-no-slit`.
