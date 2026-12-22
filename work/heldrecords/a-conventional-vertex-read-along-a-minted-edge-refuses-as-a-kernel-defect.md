---
id: a-conventional-vertex-read-along-a-minted-edge-refuses-as-a-kernel-defect
kind: issue
title: A minted conventional vertex whose closed edge the one reading puts along a minted edge refuses JoinDesync
status: open
opened: 2026-12-15
priority: P3
cost: M
---


Found by the delta review of PR 9386 (NOTE-4). The behaviour is unchanged from that PR's merge base.

## What

The carry's placement (`records::landings`, `crates/topo/src/boolean/records.rs`) reads a pair of two minted edges through the census's one reading (`RecordConfirm::edges_meet`). A minted conventional vertex reads as its closed edge, and the pair counts as a minted meeting where the reading names a point, **or** where either image is a point (`let at_a_point = meeting.is_some() || a_point || b_point`).

So take a pair holding a conventional vertex whose closed edge the reading puts **along** the other minted edge:
- it lands `minted`, with `meeting: None`;
- the boolean's door then asks `minted_meeting` for a margin (`ops.rs`, the `l.minted` arm of `carried`);
- `minted_meeting` has no arm for two edges, and refuses `JoinDesync` ("neither two vertices, a vertex inside an edge, nor two edges the carry read").

That is a kernel-defect refusal for what may be a legitimate body.

## Owed

- Decide what such a pair is. A conventional vertex on a closed edge lying along a minted edge is a meeting along the run, not at a point; the vertex is no point of its own.
- Then either drop the point flag where the reading says `Along`, or decide the meeting at the vertex's point.
- Build the body (a closed circle edge minted along a minted arc of one circle, its conventional vertex on the run) and pin it.

Not built in PR 9386. Building the body needs two minted circles on one carrier, which no op I found makes within the PR's time.
