---
id: the-gate-has-no-tie-reading-for-two-edges-along-part-of-one-carrier-inside-a-solid
kind: issue
title: The at-rest gate has no tie reading for two line edges of one solid along part of one line, and refuses SelfContactUnread (EdgeSpan)
status: open
opened: 2026-12-07
priority: P2
cost: H
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate]
---



## Finding

The gate reads an edge–edge record inside one solid as a tie only where the two are line edges whose ends are one vertex, one point key or tied, at both ends (`census::self_ties`, `crates/topo/src/census/ties.rs`, PR 8650). Two line edges along part of one line refuse `SelfContactUnread { kind: EdgeSpan }`: the shared span ends inside an edge, at a point no boundary names. Two curved edges refuse `EdgeCurve` (`the-gate-has-no-tie-reading-for-two-edges-along-one-curve-inside-a-solid`).

## Count

Measured on `embedgate/record-ties` (PR 8650), 2026-12-06:

- 0 tests: `topo` and `editor-core`, every `ci`-profile test, plus `topo`'s slit, pinch and one-line files with the slow set.
- 13 `sweep::all` files run whole, 126 tests (the edge–edge `touch_union` files and the keel/slit files): 0.
- Lane C's edge–edge count (about 23 workspace-wide, mostly `sweep::all`) does not split by kind.

## Measured after the vertex ties (2026-12-07)

Measured on `embedgate/vertex-face-ties` (PR 8737, now in the gate), locally, in CI's build configuration:

- `topo` + `editor-core`, every `ci`-profile test: 2 refuse EdgeSpan (`union_pinch_member_order::{the_plate_against_the_joined_blocks_builds_in_every_op, two_edges_of_one_member_at_the_pinch_are_one_crossing}`).
- Named groups with the slow set: 26 refuse EdgeSpan. These are topo's slit, keel, pinch and one-line files, `census::self_touch`, `record_ties`, `a_vertex_read_by_two_sector_passes` and `a_face_inside_an_edges_wedge…`, plus editor-core's `union_pinch_member_order`, `name_invariance`, `union_member_orders_decide_alike`, `emit_*` and `split_pinch_keeps`.
  - Groups: `three_solids_on_one_line` ×13, `union_pinch_member_order` ×11, `a_keel_on_the_floor_subtracts_as_a_slit` ×2.
- `name_invariance`, `union_member_orders_decide_alike` and `split_pinch_keeps` print no kind, so they are outside the 26. An `eprintln!` of every unread kind shows each of their 13 reds holding EdgeSpan alone: `[EdgeSpan]` ×176, `[EdgeSpan ×2]` ×60, `[EdgeSpan ×3]` ×6.
- Before the vertex ties, every one of those solids held a vertex–edge record beside each edge-span record (`[VertexEdge, EdgeSpan]`, `[VertexEdge ×2, EdgeSpan ×2]`, …). That is the shape the spec below reads.

## Spec

Branch `embedgate/edge-span-ties` off `embedgate/gate` (48a8b1672); PR into `embedgate/gate`. The rule is ratified (PR 8574): a confirmed record is a tie, tier 3′ reads its sides, and the question reads it as a shared cell and examines the rest. The gate infers no tie, reads only confirmed records, refuses typed what it cannot read, and never reads Ok on anything unread. This unit gives the edge-span kind its reading on lines between planes. Anything else refuses typed.

**The reading: cut each edge where the other ends inside it, then tie the pieces over the shared span** (PR 8729's cut, applied twice). Take a confirmed edge–edge record of line edges `a` and `b` on one line, sharing a span `[p, q]` of positive length. Each end of the span is an end of `a` or of `b`, or of both.

1. **Every end of the span is named by a record or a key, never by where it lies.**
   - *An end of one edge strictly inside the other* (`a`'s end inside `b`): it must be a confirmed vertex–edge record of that vertex on the other edge. Then 8729 already cuts the other edge there, under the vertex's class name. That cut is one of the span's two ends. Where no such record states it, the solid refuses `SelfContactUnread { kind: EdgeSpanEndUnrecorded }`, naming the edge record. The edge–edge record states that the edges overlap; it does not state which vertex of one rests where in the other. The census above shows the Boolean writes that vertex–edge record beside every span. The census on this branch will report how often it is missing.
   - *An end common to both edges* (one end of `a` and one of `b` at `p`): it must be one vertex, one point key or a vertex–vertex record, as for end-to-end edges (`end_to_end`'s `one`). Otherwise the solid refuses `EdgeSpanEndUnrecorded`.
2. **The tie.** After the cuts, `a`'s pieces and `b`'s pieces between `p` and `q` run between the same two class names. The overlap piece of `a` (one piece, or all of `a` where `a` has no cut inside the span) and the overlap piece of `b` are one shared edge to the question. That is the end-to-end edge tie (PR 8650's edge classes), here between pieces.
   - `boundary_of` names both pieces by one key: the piece of the lesser edge, with each use's sense turned against that piece's carrier. `Named::edges` owns that key under both own edges, so tier 3's class and runs serve it. `class_of` reads no class across the tie, as for whole tied edges: the faces of `a` and of `b` are not two sides of one wedge.
   - The pieces outside the span stay each edge's own.
3. **The one-sided case.** Where the span reaches an end of one edge but not the other, only the other edge is cut, so `[p, q]` is all of `a` and one piece of `b`. For example, with `a`'s end and `b`'s end one vertex at `p`, and `a`'s other end inside `b` at `q`, `b` is cut at `q` alone. `a` whole and `b`'s piece `[p, q]` are then tied. Where the span is all of both, it is the end-to-end tie, read as now. Where one edge lies strictly inside the other, the outer edge is cut twice and the inner edge whole is tied to its middle piece. All of these are one reading: the overlap piece of each edge is the piece between its cuts (or its ends) at `p` and `q`.
4. **Sides.** The confirm already reads the two material wedges of a confirmed overlap at the middle of the span, at the gate (`confirm_edge_edge` with `Reading::Sides`, `ee_overlap_sides`), and refuses where they overlap or do not read. The two ends of the span are tied points: a vertex–edge cut reads its sides there through 8729 (`tied_point_sides`), and a common end reads its sides as a tied vertex does. Nothing new is read; the unit only confirms that both readings run on every span it ties.
5. **Classes and pairs.** Several edges along one line (three wedges on one line, cut by a fourth) make pieces that are tied pairwise. As with whole edges, a class names its pieces as one only where every pair of edges whose pieces it holds is a confirmed edge–edge record of its own. Otherwise it refuses `EdgeUnrecordedPair`. Classes of pieces and classes of whole edges are one spelling (`edge_classes`), read on pieces.
6. **Refused, typed.** Each of these refuses with its own kind:
   - an edge of the pair that is no line between two planar faces: `EdgeCurve` for a curve, and a new `EdgeSpanOffPlanes` for a line bounding a curved face;
   - an edge whose span tie would join a whole-edge class it is already in;
   - a span end the lifted line places outside either span, or two cuts not certified apart: 8729's `Unsupported`, naming the cut.

   The unit lists the final set of kinds in its PR.

**Pins.**
- `record_ties` at the gate (slow set, as 8729's):
  - two line edges overlapping along part of one line, inside one solid built by the Boolean, with both records: they certify `Embedded`;
  - one sided: certifies `Embedded`;
  - one inside the other: certifies `Embedded`;
  - with the edge–edge record dropped, it refuses `BoundaryMeetsItself` on the span;
  - with a vertex–edge end record dropped, it refuses `EdgeSpanEndUnrecorded`.
- At the question, built by graft like 8729's `cube_and_parts`, with the ties set directly:
  - partial overlap, one-sided, one inside the other, and three edges on one line pairwise: `Embedded`;
  - **a tie plus a real crossing**: a block through one of the span's faces, or through either edge outside the span: `Crosses`;
  - the pieces listed out of the line's order: still `Embedded` (the cut order).
- Sides: a span whose two wedges overlap refuses at the confirm, pinned at `self_ties` (the wrong-sided span).
- `kind_rows`: the cube's `EdgeSpan` row moves to read. A span end with no record refuses `EdgeSpanEndUnrecorded`, and a curved pair refuses `EdgeCurve`.
- One of the census's `three_solids_on_one_line` or `union_pinch_member_order` bodies certifies, if no other kind holds it. Where one does, the PR says which.

**Mutants** (each red on a named pin):
- no tie of the pieces (only cut): the span refuses as a meeting no tie states;
- the tie made without the cut (whole edges tied): red, the spans differ;
- a piece's sense not turned;
- the end-record check skipped (the end inferred from position);
- the pairwise check skipped.

**Census to report:** EdgeSpan before and after:
- every `ci`-profile test of `topo` + `editor-core`;
- the named groups with the slow set;
- the editor-core groups that hide their kind, read by a local, uncommitted `eprintln!`.

The PR states, per test that moves, which kind it moves to, and confirms none moves from built to refused. It also gives how many spans lack a vertex–edge end record (`EdgeSpanEndUnrecorded`).

Review tier: dual Opus.
