---
id: a-moved-loop-that-its-ball-cut-open-refuses-as-if-its-corners-passed
kind: issue
title: A drilled rod whose moved loop is cut open by the ball it is read over refuses, in words that are false
status: open
opened: 2026-12-29
priority: P1
cost: M
refs: [a-moved-edges-region-reads-the-dihedral-at-one-point]
---

A moved edge's section is marched inside a ball about the edge
(`replace_face::moved_region`). Where the edge is on a long thin loop, a ball
that does not hold the loop's tip cuts the loop, and the trace is an open
curve. Ordinary drilled rods reach it, a hole with one seam among them, which is
what a full revolve makes. The review of PR 12102 found them: of its 762 shells
that exist, 9 refuse falsely. None builds a wrong body.

Lengths are in mm and angles in rad unless in degrees. Each is a run of radius
10 less a hole of radius `r`, its axis `off` from the run's, walls inset by `t`,
with `n` seams evenly round the hole or the run and the first at the angle
given. Each exists: its corners keep their order, by the closed forms.

**The first reading is cut open**, and nothing reads the edge again:

| Body | `t` | Refuses |
|---|---|---|
| a blind hole down to the run's axis, 21.9°, `r` 1.26, `off` 0; hole 1 seam from 1.11, run 2 from 0.9 | 1.96 | `CornerSection`, `NoRoot` |
| through, 15.002°, `r` 0.9774, `off` −6.7925; hole 2 from 1.9995, run 2 from 5.9295 | 0.9804 | `CornerSection`, `NoRoot` |
| through, 19.371°, `r` 2.3543, `off` 6.8057; hole 2 from 3.6130, run 3 from 4.8230 | 0.3624 | shells, a cut off |
| through, 13.861°, `r` 2.5704, `off` −4.5402; hole 2 from 5.1338, run 2 from 0.0211 | 0.05, 0.21 | shells, a cut off |

- An open curve has no turn to name an end on (`replace_face::on_its_turn`), and
  an edge that does not run forward is not read again
  (`replace_face::over_wider_regions`), so `replace_face::corners_in_order`
  refuses with `MovedCornersPass`. In the first body the loop has one corner,
  which has nothing to pass.
- In the last, a corner stands on the part that was cut away, and
  `replace_face::read_ends` refuses before a second reading is asked for.
- Each refusal names a corner that a cut ends at, so the offset takes that line
  of cuts off and moves the body again (`replace_face::ReplaceFaceError::may_turn_on`,
  `crates/topo/src/cuts.rs`). The last two then shell to their closed volumes.
  In the first two the only corners of the loop go with the cuts, and the one
  that stays finds no root.
- Read over a ball of three radii, each builds to its closed volume and passes
  tier 3 with no cut off. For the last, the ends must be sought again there too.

**The second reading is cut open, where the first was not**: `MovedEdgeOffRegion`,
"There is no way through yet". This was seen while the second reading was over a
ball about the one edge.

- Through, 16.936°, `r` 2.3523, `off` 0; hole 1 from 4.4729, run 2 from 0.3251;
  `t` 0.1588, and 0.15, at this size and at 100 times it. It refused at an ε of
  1e-8 and finer. The second reading is over the ball of the whole pair now, and
  it shells by 0.1588 to its closed volume
  (`shell_pipe_tee::a_loop_that_one_edges_second_ball_cuts_open_shells`). 0.15,
  and the body at 100 times the size, were not run again.
- Through, 13.247°, `r` 2.9054, `off` 6.5854; hole 2 from 2.8301, run 1 from
  0.7654; `t` 0.1961. It shelled with a cut off
  (`shell_pipe_tee::a_loop_that_its_ball_cuts_open_shells_with_a_cut_off`), and
  whether the cut stays on now was not read.

The second ball holds every edge of the pair, and still it is not known to be
wider than the first where the loop runs out of both.

## The one defect

Four mechanisms widen a ball, and none knows what another read over:

- `replace_face::region_widths`, where a cut lands in the band;
- `replace_face::past_its_reading`, for a corner outside the ball;
- `replace_face::over_wider_regions`, for an edge that leaves it;
- the ball of the whole pair, in `offset_derive::section_components`.

What is wanted is one place that says which ball a loop was read over, with a
second reading wider than every reading before it.

## Done when

Each body above shells to its closed volume and passes tier 3 with no cut taken
off for its ball, or refuses in words that are true, with a row for each of the
two kinds; and one place decides
the ball that a loop is read over.
