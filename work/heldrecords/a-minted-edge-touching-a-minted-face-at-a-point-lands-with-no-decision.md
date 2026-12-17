---
id: a-minted-edge-touching-a-minted-face-at-a-point-lands-with-no-decision
kind: issue
title: A minted edge touching a minted face at one point lands neither minted nor refused: the carry has no edge-face point arm, so the record cites nothing that decides the meeting
status: open
priority: P1
cost: M
opened: 2026-12-17
---


Reported by the EMBEDGATE orchestrator (2026-12-17). I confirmed it on main at e35386170d.

**What happens.**
- A carried landing is marked `minted` only when it sits at a point. That point comes from an edge–edge meeting, or from a vertex cell on either side: `crates/topo/src/boolean/records.rs:1111`, `let at_a_point = meeting.is_some() || a_point || b_point;`. The non-edge pair arm above it (`:1104-1108`) asks `confirm.meets(pair)` and records no point.
- `minted_meeting` (`crates/topo/src/boolean/ops.rs:6914`) has arms for vertex–vertex and vertex–edge only. Anything else refuses `JoinDesync`.

So an edge and a face, both minted by the op, that touch at one point inside the face land neither `minted` nor refused as a minted meeting. The record cites only what was carried in, and nothing decides the point meeting.

**Why it matters.** EMBEDGATE's at-rest gate requires a Decided citation for a tie, as for the edge–edge crossing unit (PR 9545, merged into `embedgate/gate`). So every edge–face point tie refuses `EdgeFaceMeetingUndecided` until an edge–face arm exists. EMBEDGATE's edge–face point unit (branch `embedgate/edge-face-point`, row `the-gate-has-no-tie-reading-for-a-curved-edge-touching-a-face-at-a-point-inside-a-solid`) is parked on this.

**Done when.**
- The carry reads an edge–face pair touching at a point as a point meeting: the edge–face reader's point and the edge's parameter, in key order, as for the edge–edge point.
- It marks the landing `minted` when both cells are minted.
- `minted_meeting` gains an edge–face arm that the door confirms. It cites a DecisionSite the gate can read.
- A pin: a minted edge touching a minted face inside it is decided and cited, at both ε.
