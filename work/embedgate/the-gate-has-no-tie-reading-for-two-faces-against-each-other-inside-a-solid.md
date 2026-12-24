---
id: the-gate-has-no-tie-reading-for-two-faces-against-each-other-inside-a-solid
kind: issue
title: The at-rest gate has no tie reading for two faces of one solid against each other, and refuses SelfContactUnread (FaceFace)
status: open
opened: 2026-12-07
priority: P1
cost: H
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate]
---



## Finding

The gate reads a confirmed record inside one solid as a tie only for two vertices and for two line edges end to end (`census::self_ties`, `crates/topo/src/census/ties.rs`, PR 8650). A face–face record inside one solid refuses `SelfContactUnread { kind: FaceFace }`. An area contact inside one shell refuses already (`TouchesItself`). A tangency along a line or at a point between two faces of one solid is what reaches this kind.

## Count

Measured on `embedgate/record-ties` (PR 8650), 2026-12-06:

- 0 tests: `topo` and `editor-core`, every `ci`-profile test, plus `topo`'s slit, pinch and one-line files with the slow set.
- 13 `sweep::all` files run whole, 126 tests (the edge–edge `touch_union` files and the keel/slit files): 0.
- Lane C's census on `embedgate/gate` saw 1 in `sweep::all` outside its sample, uncounted.

## Measured: the two landing blockers hold one (2026-12-15)

`face_face_touch::a_rod_on_a_plate_records_its_touch_and_a_bridge_lands_it` and `a_cut_reads_the_records_its_tools_solids_hold` hold one face–face record: the plate's face `y = 2` and the rod's wall, a plane and a cylinder tangent along the line `x = 0, y = 2`. Its kind is unread, hidden behind the solid's `EdgeCrossing` finding (the gate reports one finding per solid). Both bodies are valid on main. Building them needs this kind, the crossing row's point meeting and the cylinder widening (`the-question-cuts-no-circle-rim-on-a-curved-face-at-a-tied-point`).

P1: it is the third blocker of the two face_face_touch sweep bodies (a plane tangent to a cylinder along a line); orchestrator ruling 2026-12-15.

## Spec: the touch line

Two designers weighed this and agree. A face–face record inside one solid is read as a **touch line**: one shared cell along the tangent locus. It is not a topological edge. Minting one would break maximal faces, put a valence-1 vertex at tier 2 and give one edge four uses, and it would store the fact twice. Ratified C7 already sends the material-filled gap to `CuspEdgesMissing`. The empty gap is the tie.

- **Tier 3′.**
  - `confirm_face_pair` (`census.rs`) returns a typed reading of where the faces touch: a patch, a line segment, a circle or a point. It reads it with the chain it already has: `tangent_pair_at_rest`, then `rest_line_in_both_faces`, then `tangent_table_at_rest` (`boolean/mod.rs`).
  - One reader serves the door, tier 3′ and the gate, and a pin shows it is one.
  - The confirm pass keeps the tie's side fact: an empty gap and a definite sign of the relative curvature. `TangentVerdict::Touch` (`contact.rs`) carries that sign or its bound. The question reads the fact and does not decide it again.
  - Match on the typed reading, never on the record's kind.
- **The tie.**
  - `RecordTies` (`rest_facts.rs`) gains `touches: Vec<TouchTie { faces, carrier, ends: [TiePoint; 2] }>`.
  - A `TiePoint` is a vertex class or a point a record names: edge–face, edge–edge with the door's cited decision, vertex–face, vertex–edge, vertex–vertex, or a point key. It is the crossing unit's point name, made general. Design it that way in the crossing unit.
  - Every end is owed. The gate never takes an end from where the line leaves a face's trim.
- **The question.**
  - It slits each face along the segment: a rim on no loop, one use each way, under one shared class name across both faces (`clearance.rs` `PointTies` and the slit rim build).
  - It reads the four sheets across the slit from tier 3′'s side fact.
  - A slit end inside a rim edge cuts that rim at the end's `TiePoint`.
- **Scope.**
  - There is no planar unit: two planes tangent along a line are one plane. The first unit is a straight locus that is a line of both faces' charts, so a plane or a cylinder ruling.
  - Spec the cylinder widening (`the-question-cuts-no-circle-rim-on-a-curved-face-at-a-tied-point`) to cover both a circle-rim cut and a ruling slit.
- **Refusals.** These replace `UnreadTie::FaceFace`:
  - `FaceFaceEndUnrecorded`;
  - `FaceFaceNotOneTouch` (the line runs through both faces in more than one stretch, or has more than two ends);
  - `FaceFaceCurvedLocus` (a circle, torus or spline locus; a kernel limit);
  - `FaceFacePoint` (a point touch on a curved face; a kernel limit. A cylinder face is punctured at a vertex resting inside it, `census::ties::reads_inside`, but a point touch inside both faces has no vertex, and what rests there leaves the carrier at second order, not at first);
  - `FaceFaceOnTiedEdge`.
  - An area patch stays `TouchesItself`.
- **The measured bodies.** The face–face-only halves of the two `face_face_touch` tests drop the bottom cap circle's edge–face record (the `keeping` helper), so they are under-recorded and refuse `FaceFaceEndUnrecorded`. The tests carry every record to build. The geometry is valid on main; the records are not complete.
- **Pins:**
  - both bodies build with every record;
  - face–face only refuses `FaceFaceEndUnrecorded`;
  - a rod sunk 0.01 into the plate reads `Crosses`;
  - a bore tangent from inside stays `CuspEdgesMissing`;
  - a notched plate where the line leaves and comes back refuses `FaceFaceNotOneTouch`;
  - a sphere on a plate refuses `FaceFacePoint`;
  - a coaxial tangent circle refuses `FaceFaceCurvedLocus`;
  - the one-reader pin.
- **Mutants**, each red on a pin: ends taken from `line_through_both_faces`; the slit on one face only; the side fact dropped; matching on the record's kind.
- **Order:** the crossing unit (with its general `TiePoint`), then the curved edge–face point row, then the cylinder widening (rim and ruling), then this unit.
- **README.** The tie paragraph in `crates/topo/README.md` gains a sentence for the touch-line reading, landed with the code. No ratified decision changes.
- **Not verified:**
  - that `second_order_edge` and `departure` accept a two-use rim shared across two faces;
  - that `sweep_self_touch_points` reads the link where a touch line arrives.
- **To check:**
  - `keeping(&u.body, ff_only)` finishes Ok on the two-solid union `u` without either cap-circle edge–face record. If the census's search for touches between solids lets an unrecorded curved point touch through, that is a row of its own.
