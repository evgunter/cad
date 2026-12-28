---
id: a-circle-alone-in-its-loop-is-parted-with-one-edge-left-out
kind: issue
title: Parting a circle that is alone in its loop leaves one of its two edges out, and refuses as a kernel fault
status: open
opened: 2026-12-28
priority: P1
cost: M
---

`sweep::all a_body_cut_in_two_unites_again::a_ball_less_a_body_touching_it_at_a_rim_refuses_by_the_rim`
is red on main from d26d40dbe1e, the merge of PR 11920. The pose is a unit ball poled on `z`,
cut off above `y` = 0.3, less a drum about `y` of radius `√0.91` from `y` = −0.3, whose lower rim
touches the ball from inside. It answers `JoinDesync { what: "a closed edge's ring parts into one
loop" }` where the row holds `BooleanError::EdgeInFace`.

## Cause (run on main 143a3f8b82d)

The parting of an edge that lies in a face (`part`, `crates/topo/src/boolean/slit.rs`) mints a
second edge beside the first and takes the two for the outline of a face of its own: `mef` from the
edge's half `h` to the half after it. **Where a circle is alone in its loop, a disc's rim or a rim
that is a ring, the half after `h` is `h`**, and `mef` from a half to itself walls off an empty run.
The new face's outline is then the minted half alone, and the first edge stays where it was.

This was so in `part` from 93f65b70b4c (2026-10-19). Before PR 11920 the face was not divided
there, and a later check refused the body by the edge and the face. PR 11920 divides it, and the
division finds one circle where it expects two.

No wrong body was found: see the PR.

## Done when

The two-edge face holds both edges wherever the circle stands, and the row passes.
