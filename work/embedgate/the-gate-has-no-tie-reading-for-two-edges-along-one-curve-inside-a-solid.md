---
id: the-gate-has-no-tie-reading-for-two-edges-along-one-curve-inside-a-solid
kind: issue
title: The at-rest gate has no tie reading for two curved edges of one solid along one curve, and refuses SelfContactUnread (EdgeCurve)
status: open
opened: 2026-12-07
priority: P3
cost: M
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate]
---



## Finding

The gate reads an edge–edge record inside one solid as a tie only where the two are line edges end to end on one segment (`census::self_ties`, `crates/topo/src/census/ties.rs`, PR 8650). Two edges along one curve refuse `SelfContactUnread { kind: EdgeCurve }`, whether or not they run end to end.

Two arcs end to end could be named as one shared edge, as two lines are. Two conditions:

- the boundary would read the tied edge's uses on one carrier and parameter;
- their wedges' sides are read along the run, at three points, where the gate confirms the record (`census.rs` `curved_overlap_sides`).

## Count

Measured on `embedgate/record-ties` (PR 8650), 2026-12-07:

- 0 tests: `topo` and `editor-core`, every `ci`-profile test, plus `topo`'s slit, pinch and one-line files with the slow set.
- 9 `sweep::all` files run whole, 87 tests (`a_coaxial_kiss_along_a_circle`, `wedge_end_doors`, `reach_continuation`, the keel/slit files): 0.

## Measured on the gate's landing census (2026-12-15)

`closure.yml` on PR 9341 (run 49464544852) took `sweep::all` whole. There,
two rows refuse `SelfContactUnread { solid: 1v1, cells: [Edge(31v3),
Edge(42v1)], kind: EdgeCurve }`. Both are red on `embedgate/gate`
`2cbeae2f3a` and green on main `adb627477f`, run in CI's closure
configuration:

- `face_face_touch::a_rod_on_a_plate_records_its_touch_and_a_bridge_lands_it`:
  the bridge union handed the first union's face–face record
  (`crates/sweep/tests/face_face_touch.rs:277`, "∪ bridge").
- `face_face_touch::a_cut_reads_the_records_its_tools_solids_hold`, at its
  tool's bridged rod (`bridged_rod(0.0, true, true)`, the panic at
  `face_face_touch.rs:957`).

On main the body is one solid. It holds the landed plate/rod-wall record,
its volume matches the closed form to 1e-9, and tier 3′ passes with the
record (`face_face_touch.rs:259-272`). So a valid body is refused here.
The two edges' carriers were not read by kind when this was measured; read below, they are no
pair along one curve, which is why the row is P3.

## What the two landing-census bodies hold (2026-12-15)

Dumped at the refusal on `embedgate/gate` `cc4e2bca86`. Both tests refuse on the same record, in the bridge union of the rod on the plate (`face_face_touch.rs:277`, and its tool in the cut, `face_face_touch.rs:957`). That record is `EdgeEdge(31v3, 42v1)`, carried from the first union (`Cites([Carried { input: 0, record: 0 }])`).

- **`31v3` is a line**, from (−1, 2, 0.6) to (1, 2, 0.6). It is the bridge's bottom face `z = 0.6` meeting the plate's face `y = 2`, and its faces are a plate piece (`5v1`/`9v1`) and the bridge's bottom (`19v1`).
- **`42v1` is a half circle** of radius 0.5 centred at (0, 2.5, 0.6), from (0.5, 2.5, 0.6) to (−0.5, 2.5, 0.6) through (0, 2, 0.6). It is the bridge's bottom meeting the rod's wall, and its faces are a rod-wall piece (`13v5`/`16v5`) and the bridge's bottom (`19v1`).
- **They are not along one curve.** The circle touches the line, tangent, at (0, 2, 0.6), a point inside both edges and named by no vertex. That point is where the plate–rod touch line (the landed face–face record) ends under the bridge.
- **Both edges bound one face**, the bridge's bottom `19v1`: the part of `z = 0.6` outside the plate and the rod is two lobes, pinched at that point.

So the kind these bodies need is **a point meeting of two edge interiors that no vertex names**. That is the crossing row's case (`the-gate-has-no-tie-reading-for-two-edges-crossing-inside-a-solid`), here tangent and with one edge curved. They refuse `EdgeCurve` only because `end_to_end` (`census/ties.rs:511`) refuses any pair that is not two lines before it reads how they meet. Two arcs along one carrier, this row's own case, occur in no measured body.

No door mints a vertex at such a meeting. Under the ratified text, a crossing of two edge interiors has no bound, its edge–edge record backs it, and a minted vertex there is refused (`JoinableVertexAtRest`; `crates/topo/README.md`, the carry paragraph). The Boolean decides each such meeting at its door, and the landing cites that decision beside the record. So the tie point is named by the edge–edge record plus the door's cited meeting decision, never by a position the gate computes.

The carry of the face–face record into this edge–edge remnant does not cite such a decision yet. That is HELDRECORDS' fix: `work/heldrecords/a-bridge-union-carries-a-touch-line-onto-two-edges-tangent-at-a-point-no-vertex-names.md`. The gate's reading of a decided point meeting is the crossing row's unit (`the-gate-has-no-tie-reading-for-two-edges-crossing-inside-a-solid`). So the two tests' weight moves to those two rows. This row's own case, two arcs along one carrier, occurs in no measured body, hence P3.

## Spec: the refusal tells the truth

On `embedgate/edge-curve-ties`; PR into `embedgate/gate`.

- **`end_to_end` reads how a curved pair meets** before it refuses (`census/ties.rs`). It uses the census's own curved reading, `curved::interiors_meeting`, the one the confirm reads:
  - an overlap along one carrier refuses `EdgeCurve`, as now;
  - a meeting at a point inside both edges refuses `EdgeCrossing`. Its doc and message now say "a point meeting of two edge interiors whose record cites no meeting decision the gate reads", which fits two lines crossing and a line tangent to an arc alike, so no new kind is needed;
  - no meeting, or one not decided, refuses `EdgeMeetingUnread`.
- **Nothing more is read, and nothing new passes.** Every case still refuses typed. Only the kind changes.
- **Pin:** `face_face_touch::a_bridges_floor_pinched_at_the_rods_touch_refuses_as_an_unnamed_point_meeting` (sweep). It is the bridged rod on the plate, holding its face–face record, and it refuses `SelfContactUnread { kind: EdgeCrossing }` alone. The mutant that keeps the old `EdgeCurve` turns it red. The two tests this row measured stay as they are: they hold valid bodies, red until the carry cites its meeting decision and the gate reads it (the crossing row).
- **Census**, before = `cc4e2bca86`: the ci profile and the named sets with the slow set. No test moves from built to refused; each kind that moves is listed.

## Reached by eleven tests (2026-12-23, the landing census)

The slow set holds eleven `sweep` tests whose bodies tie two circles or
arcs along one circle: a slit's two lips, and a rim that divides the face
it lies in (`a_curved_keel_in_the_plane`, `a_curved_keel_on_the_floor_…`,
`a_closed_rider_lying_in_a_face`). Each holds its edge–edge record.

## Built (`embedgate/arcs-tied-end-to-end`)

- **`census::ties::arcs_end_to_end`** ties two edges the census reads
  overlapping along one curve where they run between the same two ends the
  same way round. Shared ends alone do not say so, as they do for two
  lines: two halves of a circle share both and lie apart, and two rings on
  one vertex match either way. The census's point inside both edges and
  their tangents there decide it. Any other overlap refuses `EdgeCurve`.
- **A rim's chart curve** is read on the tied edge's name where the two
  edges are stored as one carrier over one span
  (`clearance::one_parameter`); stated otherwise, the rim carries none, and
  a face that needs it refuses.
- **The order of the four sheets round the edge.** Tier 3′ reads two arcs'
  wedges at three points. Between them it is the embedding question's: it
  asks every two of the four faces, those of one edge against those of the
  other too, and none is carried from an operand's answer
  (`RecordTies::faces_read`). Faces it shows to meet only along the edge
  keep one order all along it, so one point's order is every point's.
- **Two lips tangent along the edge** refuse, though the solid is embedded
  (`work/embedgate/two-lips-that-leave-a-tied-rim-along-one-tangent-are-refused-though-embedded.md`).
  The two rims' own side reading says nothing, since a sheet along the
  other's bound is not inside it, but the link at the rim's vertex does not
  read (`BoundaryCrossesItselfUndecided`, `Curved(Unreadable)`). The question,
  asked anyway, refuses the pair by its budget. Lips 100 ε below the tangent
  are a crossing to tier 3′.
- **What only the question refuses** is a crossing between the points the
  sides are read at: a lip that comes back through the other, and a collar
  crossed part of the way round.

Ten of the eleven tests pass. The eleventh,
`a_rim_on_a_sphere_divides_its_face` with the keel turned 1.2, refuses past
the tie: the ball's seam cuts its rim in two, and its two faces share two
curved edges that meet at a vertex. PR 10278, on main, gives the question one
plane for the two, and the test passes with it; it reaches the gate with main.

Rows: `census::ties::kind_rows::two_arcs_are_one_edge_only_between_the_same_ends_one_way_round`;
`crates/sweep/tests/two_rings_on_one_rim.rs`.
