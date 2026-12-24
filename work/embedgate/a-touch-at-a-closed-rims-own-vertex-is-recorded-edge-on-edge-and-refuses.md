---
id: a-touch-at-a-closed-rims-own-vertex-is-recorded-edge-on-edge-and-refuses
kind: issue
title: A union that touches a drum's closed rim leaves the rim's one vertex at the touch and records the meeting edge–edge, so the finish refuses EdgeMeetingTangent
status: open
opened: 2026-12-23
priority: P1
refs: [a-line-tangent-to-a-rim-circle-at-a-tied-point-reads-crosses-on-a-valid-body]
---

## Finding

A valid body is refused at the default ε. The pose, all through the
union's door:
- the unit drum (`test_support_fixtures::seamless_drum`, radius 1, `z ∈ [0, 1]`), its top rim one closed edge with its vertex at `(1, 0, 1)`;
- a block `x ∈ [−0.2, 0.2]`, `y ∈ [−2, −0.5]`, `z ∈ [−0.5, 0.2]`, through its lower rim and clear of the top one;
- a block `x ∈ [−0.15, 0.15]`, `y ∈ [−1.9, −1.3]`, `z ∈ [0.1, 1.7]`, clear of the drum;
- the wedge `record_ties::tangent_wedge`, whose edge `(t, −1, 1)` is tangent to the top rim at `(0, −1, 1)`.

The last union returns `ResultInvalid`, `SelfContactUnread { cells: [Edge, Edge], kind: EdgeMeetingTangent }`.

**What the body holds.** The top rim is still one closed edge, but its span
is now `(π/2, 5π/2)` in its carrier's parameter: its one vertex stands at the
touch, and not at `(1, 0, 1)` where the drum had it. The record is
edge–edge, and the census reads the meeting inside both edges, at the
rim's parameter `5π/2`, its end. So on the rim there is no way on past the
touch one way: the arm there is 0, no parting is read, and the tie refuses
(`tied_vertex::read_meeting`). The refusal is sound, and its words are
wrong: the two do part to second order.

Were it tied, the question would refuse too: `clearance::PointTies::cuts`
cuts a rim strictly inside its span alone.

**What it is not.** With the rim cut elsewhere (a block across it), its
vertices stand there, the touch is inside both edges and the same wedge
finishes: `record_ties::a_drum_and_a_wedge_tangent_to_its_rim_finish_as_one_solid`.

## What would settle it

Not traced: where the union's closing join picks which of the rim's two
vertices (the drum's own and the one the touch minted) it keeps. Either
- the record names the vertex that is there: a touch at a closed edge's
  vertex is a vertex–edge record, which the gate ties today on a rim it can
  cut (`UnreadTie`, `record_ties::a_vertex_resting_on_a_drums_rim_is_shared_and_only_there`);
  tangent there, it is then owed the parting of the rim's two ends from the
  line, as this meeting is;
- or the join keeps the vertex the operand had, so the touch is inside both.

The census reading a closed edge's own vertex as a point inside it
(`census::edges_meet`) is the other half: `[topology.records]` pairs cells
whose interiors meet, and a closed edge's interior does not hold its vertex.
