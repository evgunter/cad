---
id: a-moved-loop-that-its-ball-cut-open-refuses-as-if-its-corners-passed
kind: issue
title: A drilled rod whose moved loop is cut open by the ball it is read over refuses, in words that are false
status: closed
opened: 2026-12-29
closed: 2026-12-30
priority: P1
cost: M
pr: 12209
branch: shell/one-reach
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
  (`replace_face::over_a_wider_ball`), so `replace_face::corners_in_order`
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
"There is no way through yet".

- Through, 16.936°, `r` 2.3523, `off` 0; hole 1 from 4.4729, run 2 from 0.3251;
  `t` 0.1588, and 0.15, at this size and at 100 times it. It shells at 0.1, 0.13,
  0.17, 0.2, 0.25, 0.3 and 0.4. That is at an ε of 1e-9 m. At 1e-6 and 1e-7 it
  shells by 0.1588 and 0.15 too, to its closed volume and past tier 3; at 1e-8
  and 1.37e-12 it refuses. What is read against the band there is not traced.
  With no question whether an edge stays in its reading
  (`replace_face::inside_its_reading`) it shells there too, to its closed volume:
  the refusal holds back no wrong body here.
- Through, 13.247°, `r` 2.9054, `off` 6.5854; hole 2 from 2.8301, run 1 from
  0.7654; `t` 0.1961. It shells with a cut off.

In the last of these the loop was marched over the ball that holds every edge
of its pair (`offset_derive::section_components`), and is whole. The edge leaves its
own ball of 19.1 mm, and is read again over one of 20.8 mm that holds its own
points. The second ball is wider than the edge's first, and still cuts the loop.

## The one defect

Four mechanisms widen a ball, and none knows what another read over:

- `replace_face::region_widths`, where a cut lands in the band;
- `replace_face::past_its_reading`, for a corner outside the ball;
- `replace_face::over_a_wider_ball`, for an edge that leaves it;
- the ball of the whole pair, in `offset_derive::section_components`.

What is wanted is one place that says which ball a loop was read over, with a
second reading wider than every reading before it.

## Done when

Each body above shells to its closed volume and passes tier 3 with no cut taken
off for its ball, or refuses in words that are true, with a row for each of the
two kinds; and one place decides
the ball that a loop is read over.

## What closed it

`replace_face::read_across` is the one place that chooses the ball. Two ruled
walls whose rulings share no direction meet in a bounded section, and a closed
form gives a ball that holds the whole of it
(`geom_brep::pair_section::whole_section_ball`). Read over that ball, once for all
of the pair's edges, its loops are whole and no second reading is asked for. The
section is read near the edge where the whole is not followed, or is not bounded.
Each further ball there holds the one before it (`replace_face::wider_than`).

Where the whole is many times as long as the edge, it is read near the edge
first. No refusal rests on that: a move that refuses so is made again with the
whole of each section first (`replace_face::move_charts`).

All six bodies shell to their closed volumes, with no cut taken off for a ball.
`shell_pipe_tee` holds one of each kind: `an_edge_round_a_long_loops_tip_shells`
(the first reading) and `a_loop_longer_than_a_ball_about_its_edge_shells` (the
second). An edge with an end off the part of a loop that was read refuses as
`MovedEdgeCause::CutOpen`.
