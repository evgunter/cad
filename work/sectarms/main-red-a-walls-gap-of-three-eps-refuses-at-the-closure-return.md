---
id: main-red-a-walls-gap-of-three-eps-refuses-at-the-closure-return
kind: issue
title: Main red: a spline wall that gapes by 3 ε refuses its section since a march closes on its own seed
status: open
opened: 2026-12-29
priority: P1
cost: E
---


`pair_section::spline_implicit::seam_rows::an_open_wall_has_no_joints`
(`crates/geom-brep/src/pair_section/spline_implicit/seam_rows.rs`, slow
set) is red at ε 1e-9 on main at b57f5975192 (PR 12229's slow job,
https://github.com/evgunter/cad/actions/runs/52540046532/job/162555686347):

    a gap reads whole: Escalated(... margin 3.000000026176508e-9,
    band 1e-9 to 1e-8, MarchRead::ClosureReturn)

By reading, two merges eight minutes apart disagree. PR 11720 (merged
2026-12-29 13:28Z) has a trace close where it comes back within ε of its
seed, and refuse between ε and 10 ε. PR 12075 (13:36Z) brought this row,
whose wall gapes by 3 ε and must list its section whole. Not run with
either one taken out.

If PR 11720's rule stands, a section that comes back 3 ε from its start is
undecided, and the refusal is right. The row could then hold two gaps:
3 ε, which refuses by that name, and one past 10 ε, which lists whole with
no joints. Its present exception at the least ε
(`work/pcert/a-wall-that-gapes-by-a-few-eps-at-the-least-eps-runs-out-of-image-rounds.md`)
wants reading again with it.

## Done when

The row is green at the three ε, and still red against sides matched by
distance alone.
