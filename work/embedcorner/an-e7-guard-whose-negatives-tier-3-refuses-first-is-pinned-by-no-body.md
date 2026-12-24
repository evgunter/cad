---
id: an-e7-guard-whose-negatives-tier-3-refuses-first-is-pinned-by-no-body
kind: issue
title: An E7 local certificate's soundness guard whose every negative body tier 3 refuses first is pinned by no body row; each needs a negative over hand-built pieces
status: open
opened: 2026-12-04
priority: P3
cost: M
---


## Finding

PR 8142's review (A, S-9; B, M1) found five soundness guards of the
second-order arm that no row could red. A body that would make a guard fire
is one tier 3 refuses first: an in-band tie, an undecided End fold. So the
arm never sees a negative, and dropping the guard reds nothing. The fix
pass pinned those five with negatives over hand-built `Presented` pieces
(`injective.rs`, `mod tied_rows`).

This is the fourth such finding in one day (the brief's monotone-advance
test, a reach, a strictness, a copy scan, then these). The class is any
guard of an E7 arm whose negatives all fail tier 3 before the walk.

## Sites to read (by inspection, not measured; `injective.rs` at PR 8142's fix pass)

- `departure`'s `TurnContradicted` refusal (near `:11929`). A crease whose
  turn tier 3 read differently. Pinned today by fixture rows
  (`the_class_decides_which_separators_run`); whether a body reaches it is
  unknown.
- `parts` (`:1283`), the band on a first-order opening. An in-band wedge is
  refused at check 4 first. Fixture rows pin it
  (`a_crease_under_the_carrier_and_under_the_bisecting_plane_decides_alike`);
  no body.
- `on_vertex` (`:7662`), a corner's two ends read as one point at the band.
  A gap past the band is a broken corner, which tier 1/3 refuse.
- `cusp` (`:13038`), opposed normals read `Zero`. Only on a pair with no
  class; a body at rest always has one.
- `monotone_run` (`:10508`), a graph's monotone advance. An edge that turns
  back in a cell is usually refused by check 2's reading of its carrier.

## What a fix needs

For each guard: name the negative it stops, then either build it over
hand-built pieces as `tied_rows` does, or say why the guard is a
completeness guard and not a soundness one. Then run its mutant against
both the fixture row and the body rows.

## Three more: the two-shared-arcs reading (PR 8195)

`both_arcs` (`injective.rs`) has three soundness guards whose negatives
red only unit fixtures, each through the real selection (`present_plane`,
`present_posed`), never a pure core:
- **G1 at `v`** (`continues(e, o, v)`). A body would need two shared arcs
  of two conics meeting at a vertex in a kink of degree 2, which only a
  tangency of the two faces' surfaces makes. None was built. Its rows are
  `posed_rows::a_corner_no_chart_reads_is_structural_only_where_the_cell_reaches_it`
  (two circles kinked at `T`) and, with the next guard,
  `two_shared_arcs_of_two_circles_are_not_read_as_one`.
- **G1 at `w`** (`continues(o, e, w)`). Its negative is an arc whose
  carrier ends off its keyed vertex, which tier 3's endpoint pin
  (`geom_brep::EdgeCurve::certify`, check 3) refuses. Its row is
  `two_shared_arcs_whose_far_end_is_off_its_key_are_not_read`.
- **The loop one way** (`one_way`). Its negative is a loop entering or
  leaving `v` on both arcs, which needs a third edge of the face at `v`.
  `beside_of` admits that edge and `graph_beside` refuses it, and a valid
  loop is tier 1's. Its row is
  `two_shared_arcs_the_loop_runs_two_ways_round_are_not_read_as_one`.

Re-banded P2 to P3 (2026-12-24): what is owed is a pin for a guard, not a change of behaviour.
