---
id: no-suite-body-reaches-a-pole-junction-off-the-closing-side
kind: issue
title: no suite body reaches unwrap_tie at a pole junction: the walk's tie zone at a pole is unwitnessed
status: closed
opened: 2026-11-21
priority: P3
cost: M
refs: [mesh-pole-junction-unwrap-picks-a-whole-turn-off-numbers]
closed: 2026-12-10
---

Found by TESSLIE's lift-turns measurement (2026-11-21).

`mesh::walk::unwrap_tie` has an arm for a meridian column opening at a
POLE junction in a rim-anchored loop: there `prev_u` is the previous
column, not a rim's end azimuth, so the copy about it can stand half a
turn off and the tie zone, placed by `anchor`, decides a whole turn.
Instrumented over the mesh and sweep suites, `unwrap_tie` was called
21561 times and none of those calls was at a pole junction
(`pole_v(jid)` was `None` at every call). The rim-anchored pole junctions
the suites hold are the closing side's, whose column is `anchor` itself
and is not read through `unwrap_tie`.

So the arm is unwitnessed: nothing shows what it answers, or that the
stored lift agrees with it. A witness is a curved face whose rim-anchored
loop meets a pole between two meridians that are NOT its last iso side:
for example a sphere face bounded by a rim, a meridian up to the pole,
a second meridian down from it and a further meridian before the loop
closes (a rim-split lune), or a cone face with a rim and two struts
meeting at the apex followed by a third side. Build one through the
public doors, mesh it, and compare its column with
`Body::loop_lift`'s.

## Closed (2026-12-10)

PR 8613 retired the arm along with `walk::unwrap_tie` and the curved lane. The chart lane, which now meshes every curved face, places every junction from the stored lift: `trimmed::loop_polygon` reads `Lift::joint_point` and `Lift::exit_point` over `trimmed::face_domain`'s `Body::face_lift`. A pole junction off the closing side is therefore read exactly as the lift stores it. The comparison this row asks a witness to make, the mesh's column against `Body::loop_lift`'s, is now an identity by construction.

To check that no other mesh site picks a pole junction's turn, I swept for whole-period picks; the hit list is on `mesh-pole-junction-unwrap-picks-a-whole-turn-off-numbers`' closing section. Whether topo's `singular_turn` is right on such a body is topo's question, not the mesh's.

- 2026-12-26 — moved from TESSLIE to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
