---
id: main-red-seven-union-border-rows-fail-in-some-member-orders-since-2026-12-29
kind: issue
title: Main red (slow set): seven rows of emit_union_borders fail in some member orders since 2026-12-29
status: open
opened: 2026-12-29
priority: P1
cost: M
---

Found by the lane on PR 12185, at ε 1e-9, on main at 8f7041e281d merged into
its branch.

## What

Nine slow rows of `crates/editor-core/tests/emit_union_borders.rs` fail there.
Two were red already
(`work/green/main-red-fourteen-tests-no-row-holds-at-the-nightly-of-2026-12-26.md`).
These seven passed in the nightly of 2026-12-29 (run 52457101177, main at
ea04d42367):

- `a_region_lost_from_two_merged_tops_borders_each_along_its_own_part` (3 of
  120 orders), `a_region_lost_from_two_merged_tops_touches_another_by_each_ones_own_part`
  (6 of 120), `near_coplanar_tops_under_upright_walls_have_one_divider` (4 of
  120) and `near_coplanar_tops_under_walls_at_1_degree_have_one_divider` (4 of
  70): the first wrong order refuses, "a piece of a face held as several
  borders no recorded discard between them";
- `a_corner_on_the_far_half_of_a_seam_joined_twice_is_not_cited` (14 of 120),
  `a_flush_member_engulfing_a_slab_names_alike_in_every_order` and
  `the_silhouette_letters_name_through_an_intersect_of_an_intersect`: the
  table of names differs between orders.

**It is not the branch's change:** the same nine fail with that change switched
off (its step returning at once, and main's rule for joined pieces put back).
Main alone was not built.

**Not bisected.** PRs 11176 and 11467 change how a lost region borders the
pieces beside it, and both landed between the two commits.

## Done when

The seven rows pass in every order they run.
