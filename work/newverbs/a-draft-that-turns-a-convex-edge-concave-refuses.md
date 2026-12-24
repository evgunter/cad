---
id: a-draft-that-turns-a-convex-edge-concave-refuses
kind: issue
title: A draft that turns a convex edge concave refuses under a neutral plane tilted along the edge
status: open
opened: 2026-12-24
priority: P2
cost: M
---

`topo::draft_faces` refuses a draft whose body would be sound, where a
wall passes the plane of a neighbour that it shares an edge with.

**The pose.** A 4 × 3 × 2 part whose `x = 4` wall is upright below `z = 1`
and leans in by 2° above it. Draft the lower wall by 3° about a neutral
plane through `(4, 1.5, 1)`. The edge between the two walls goes from
convex to concave.

| neutral plane, tilted along that edge by a slope of | answer |
|---|---|
| 0, and up to 1e-5 | `Ok` |
| 1e-3, 0.02, 0.1 | `DraftError::SweptPast` |

`a_wall_that_passes_its_neighbours_plane_drafts_from_a_level_plane_alone`
(`crates/sweep/tests/draft_plane_walls.rs`) holds both answers.

**Why.** `runs_forward` (`crates/topo/src/draft.rs`) asks an edge that
climbed from the neutral plane to go on climbing. The line in which two
faces meet does keep its climb, but which way the edge runs along that
line turns over when the corner goes from convex to concave. So the edge
climbs the other way and still runs forward.

**The test cannot simply be dropped.** An edge that has truly run
backwards climbs the other way in the same manner, so the one edge does
not tell the two apart. The review of PR 10205 judged the test's refusals:
in 212 others the body does not cross itself and an edge has truly run
backwards, which the readings of the boundary
(`loops_stand_apart` and the three after it) do not catch. What would
serve the pose is a reading of the edge against its neighbours in the
face, or of the way the face winds, that parts those from this one.

P2 and not the P1 of a disclosed gap: the draft refuses and ships nothing
wrong, a level neutral plane serves the pose, and no part that wants the
tilted one is known.

Done when the pose drafts at every tilt above, the 212 kind still refuses,
and `runs_forward`'s doc and the *Not yet* table of
`docs/DRAFT-DESIGN.md` no longer name it.
