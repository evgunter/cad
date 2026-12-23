---
id: main-red-a-lofted-cylinder-less-a-ball-refuses-its-spline-crossing-on-reach
kind: issue
title: Main red (slow set): a lofted cylinder less a ball on its axis refuses SplineCrossingUnsettled on Reach, held by no row
status: closed
closed: 2026-12-22
opened: 2026-12-06
---


Found by BOXFINISH's arc-turn fix pass (PR 8365) while checking which
slow rows read a clockwise arc in the loft, and confirmed red on clean
main at the merge base `2247d94daf` with the same message (`cargo
nextest run -p sweep --profile ci --ignore-default-filter --test all -E
'test(=a_lofted_cylinder_less_a_ball_holds_its_volume::a_lofted_cylinder_less_a_ball_on_its_axis_holds_its_closed_form)'`,
ε unset, opt-level 1):

`crates/sweep/tests/a_lofted_cylinder_less_a_ball_holds_its_volume.rs`,
line 70: "the cut cylinder builds: Err(SplineCrossingUnsettled {
operand: A, edge: EdgeKey(5v1), face: FaceKey(2v1), face_of: B, why:
Reach })".

No open row names this test (grepped `work/` for its name and for
`lofted_cylinder`: `splice/an-unread-rider-…` is parked and names
another test, `splice/the-lofted-cylinder-operand-runs-out-of-…` is
closed and reads mass properties, `sectarms/the-guards-listing-of-a-held-spline-pair-…`
names the same fixture for another refusal). Not traced: the merge
that turned it red, and whether the `Reach` refusal is the sectarms
row's listing.

## Closed (2026-12-22, `sectarms/demo-joins-remeasure`)

The refusal is gone on main `a8c8205d46`: the row passes at the default ε
(13 s) and at 1e-6, opt-level 1, and holds its closed form. The merge that
took it is not bisected. At 1e-12 the row was red for another reason (its
arm expected the retired at-rest image refusal) and is re-pinned on the
trimmed lane's span limit
(`work/sectarms/a-trimmed-faces-round-cost-does-not-count-its-images-own-knots.md`).
