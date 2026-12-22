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
  - `FaceFacePoint` (a point touch on a curved face, until curved punctures exist; a kernel limit);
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

## What is on the gate already, and what is left (2026-12-22, at `9053a00a6d`)

| The spec's part | State |
|---|---|
| The crossing unit's point name | Built, but not general: `rest_facts::TiePoint` has `Vertex` and `Meeting` alone. The touch line's cap-circle end needs a third, which the curved edge–face point row adds |
| The cylinder widening: a circle rim cut | Built (PR 9562): `PointTies::cuts` on a plane or a cylinder |
| The cylinder widening: a ruling slit | **Not built.** `boundary_of` reads a slit on a plane alone |
| `confirm_face_pair` returning a typed reading | Not built: it returns findings only |
| The side fact in `TangentVerdict::Touch` | Not built: it carries a margin and no sign |
| `RecordTies::touches`, the two-face slit, the five refusals | Not built |
| The end at the tangent point (0, 2, 0.6) | Its tie waits on the tangent-meeting row |

**The order holds**: the curved edge–face point, then this unit. Without the point tied, the pair of the plate's face and the rod's wall also refuses `Sliver`, naming the cap circle: its distance to the plate is asked as a part that meets nothing the two share.

**Against main's DESIGN**, re-read 2026-12-22. I found nothing in the spec it contradicts. Three sentences written since 2026-12-15 bear on it:
- "at the gate tier 3′ confirms each record and reads the sides at every tie … and the verdict keeps where the tie lies and how the sheets leave it": the side fact's home, as the spec has it.
- "Where tier 3 has not read a tangency of the body, the question refuses": the two faces leave the line tangent along its whole length, so the tie is granted only with its side fact decided.
- A certified pair's proof is gated by no length: the relative curvature's size is decided once, in the side fact, and the question reads signs and depths.

**The spec's two "Not verified" items:**
- *Whether `second_order_edge` and `departure` accept a two-use rim shared across two faces*: **they do not**, measured below.
- *Whether the sides reading reads the link where a touch line arrives*: it does not. At (0, 2, 0.6) the link refuses `Curved(Unreadable)`, with the floor read as horns or not. The two faces' sectors lie on each other along the line, so they have to be cut at it.

## The two-use rim, probed (2026-12-22, default ε; `probes/line-and-arc/touch-line-rim.patch`, throwaway)

The unit drum against a box face `y = −1`, touching along `(0, −1, z)` for `z ∈ [0, 1]`. Both ends are named points, and the touch line is lifted by hand as one rim on each face. That one pair was asked alone, on 3,000 cell pairs, with a run of 0.4 supplied:

| The line | Answer | Why |
|---|---|---|
| not tied | `Crosses` | as expected |
| a rim used twice by each face, no class | pair budget | at a cell on the line the box face is unread for good (`Structural(Edge)`), and the drum's wall is presented with no zero on it |
| the same, classed an end | `Uncertified { SecondOrder }` at once | the same two presentations, now refused by the end's own exit |
| used once by each | pair budget | cells beside the line certify at second order, from either face; the cells across it do not |

- **`second_order_edge` reads the parting.** Where a face is presented with its side on the line, the arm certifies the pair.
- **What is missing is the presentation.** `present_plane` takes a rim of two uses as no wall and refuses it. The chart readers take it for a seam, which bounds nothing. So neither face is presented with its zero on the line.
- **One face is enough**, since the arm needs only one face presented off the other's carrier.

**A reading that would close it (not tried).** Off the box face's plane the drum's wall is zero along the line and curves to one side everywhere. One sign of that second derivative over a whole cell, the line inside it, puts every point off the line on one side, both ways at once. So a chart face needs a zero that is a coordinate line **inside** its rectangle, read by `curving` at second order alone. The cell would not have to be cut at the line. A plane face would not need the reading: it is the separator.

This is a new presentation, which the agreed spec does not have: it expected the existing readings to take the rim.
