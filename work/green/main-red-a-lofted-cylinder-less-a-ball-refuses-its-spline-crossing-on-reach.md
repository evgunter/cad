---
id: main-red-a-lofted-cylinder-less-a-ball-refuses-its-spline-crossing-on-reach
kind: issue
title: Main red (slow set): a lofted cylinder less a ball on its axis refuses SplineCrossingUnsettled on Reach, held by no row
status: open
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
