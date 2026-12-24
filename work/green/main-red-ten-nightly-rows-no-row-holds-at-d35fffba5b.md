---
id: main-red-ten-nightly-rows-no-row-holds-at-d35fffba5b
kind: issue
title: Main red (nightly 12-23, d35fffba5b): ten rows red that no open row names, mostly at 1e-12
status: closed
opened: 2026-12-23
closed: 2026-12-23
pr: 10198
priority: P1
cost: M
---


Found by the GREEN orchestrator comparing nightly 51255719130 (main d35fffba5b, 2026-12-23) with 12-22's (50980679397). 12-23 is the first night under VIGIL's 180-minute leg budget with 1e-6 in two shards, so rows that the old budget never reached now report: 152 distinct failing tests against 104. Of 86 not red on 12-22, these ten are named by no open item (the rest are held, many by `main-red-seventeen-slow-rows-no-row-holds-at-d35fffba5b`):

- `editor-core::all one_mate_implies_another::rv_random_pairs_are_implied_only_where_every_pose_holds` (1e-12)
- `viewer::all one_mate::a_tie_between_corners_is_settled_by_their_order` (1e-12)
- `viewer::all one_mate::rv_small_and_far_bodies_are_offered_the_frame` (1e-12)
- `sweep::all band_apart_partners_on_a_steep_ellipse::band_apart_partners_on_a_steep_ellipse_build_at_the_closed_form` (1e-6 and 1e-12)
- `sweep::all sheets_part_on_slanted_rims::no_body_at_the_crossing_rims_is_told_it_crosses` (1e-6)
- `sweep::all cell_region_bodies::a_cell_off_a_face_a_spline_section_bounds_is_dropped` (1e-12)
- `sweep::all germ_sphere_torus_placements::a_sphere_and_a_torus_sharing_two_halves_of_their_section_are_embedded` (1e-12)
- `sweep::all mate7a_r1_probes::a_stem_window_reaching_over_a_loop_does_not_glue` (1e-12)
- `sweep::all self_intersection_proves_injectivity::a_cone_cut_out_through_its_cap_settles_its_census_in_every_placement` (1e-12)
- `sweep::all self_intersection_proves_injectivity::the_rounded_octagon_holds_at_both_scalars_in_every_pose` (1e-12)

First check, for each, whether it is a new red or a row the old budget never ran (green on an earlier night when its leg reached it). Then: bisect and re-bless with the merge's reason, or pin at main's reading with the fix row on the owner, or show it held by another row.

## Closed (GREEN, lane C, `green/ten-rows-1223`, PR 10198, 2026-12-23)

**New red or never reached.** These were read from every nightly's eps legs between 11-23 and 12-23, and probed by `probe.yml` (slow set) on main `8ede41aa2c` and at the merges named. Five were first reached on 12-23, when VIGIL's longer leg budget let the 1e-12 and 1e-6 legs get to them: the three mate rows, the sphere-torus row and the slanted rims at 1e-6. Two were new reds: the cone cut (green at 1e-12 on 12-14, red from 12-15) and the octagon (green on 12-20, red on 12-23). Three were old reds no row held: the steep ellipse, the spline cell and the stem window (red at 1e-12 on every night that reached them from 12-11).

**Green on main, no change here.** Six rows pass on main at their eps, each fixed by a merge after `d35fffba5b`:
- the editor-core mate row, `one_mate_implies_another::rv_random_pairs_are_implied_only_where_every_pose_holds`: UX's PR 9981 (`work/ux/a-mate-implication-row-reds-at-the-1e-12-tolerance.md`);
- the two viewer rows, `one_mate::a_tie_between_corners_is_settled_by_their_order` and `::rv_small_and_far_bodies_are_offered_the_frame`: UX's PR 10031 (`work/ux/two-offers-of-one-mate-are-red-at-the-1e-12-tolerance.md`);
- `self_intersection_proves_injectivity::a_cone_cut_out_through_its_cap_settles_its_census_in_every_placement` and `::the_rounded_octagon_holds_at_both_scalars_in_every_pose`: PCERT's PR 10002 (`work/pcert/the-mirror-of-a-split-cone-escalates-its-pcurve-envelope-at-1e-12.md`). Both are red at 1e-12 on its parent `3b9a1d506a` and green on its merge `7f0c81b154`. The 12-23 stops were the mirror's pcurve envelope.
- `germ_sphere_torus_placements::a_sphere_and_a_torus_sharing_two_halves_of_their_section_are_embedded` (added by PR 9827 on 12-22): red at 1e-12 on PR 10002's merge and on #10126's merge `981177c54e`, green on #10128's merge `af98d5c4cb` and on main. Between those two, main holds only EMBEDGATE's PR 9967 (`embedgate/one-shared-run`) and BOXFINISH's PR 10128 (`boxfinish/a-gathers-check-asks-each-pair-once`). It passes on #9967's merge `39288660f4` (probe run 51423707422), so PR 9967 greened it. Its 12-23 stop was `Uncertified { … arm: Departure }` at a pair sharing an edge.

**Re-blessed.** `mate7a_r1_probes::a_stem_window_reaching_over_a_loop_does_not_glue`: the long stem's kernel-limit pin at 1e-12 comes off. SPLICE's PR 7923 lets the stem tube build at 1e-12 (it unpinned the row's sister, "the stem", and missed this one). The row passes at 1e-12 on that PR's parent `67ecddc94b`, stops on "pinned to refuse … and it built" on its merge `3818c208a0`, and, unpinned, passes at 1e-12 (locally) and at the default ε.

**Pinned at main's stop, fix rows on the owners.**
- `band_apart_partners_on_a_steep_ellipse::band_apart_partners_on_a_steep_ellipse_build_at_the_closed_form`, at 1e-6 (the `k = 60` union's pad past the row's ceiling) and at 1e-12 (tier 3′ escalates at the pierce-span straddle). It was born red: at 1e-12 it also stops on PR 8886's merge `bdd073645c`, which added it. Until BOXFINISH PR 10022 (`e57ad2f35bd`) the census also escalated at the carrier gap, at every ε; the pins read the stops on this PR's head. Held by HONE's open `work/hone/a-steep-ellipses-twelve-band-finger-escalates-the-census-carrier-gap.md` (evidence added).
- `cell_region_bodies::a_cell_off_a_face_a_spline_section_bounds_is_dropped`, at 1e-12 (the torus face decides no cell). Born red: the same stop on PR 7772's merge `b7a002ed24`. Filed: `work/embedwalk/the-donuts-torus-face-decides-no-cell-at-1e-12.md` (P2).
- `sheets_part_on_slanted_rims::no_body_at_the_crossing_rims_is_told_it_crosses`, at 1e-6 (`A ∪ B` at tilts (0, 0.3) spends the pair budget). Born red: the same stop on PR 9557's merge `21edc16c10`. Held by EMBEDCHART's open `work/embedchart/two-faces-that-share-a-vertex-alone-and-touch-anywhere-in-the-band-spend-the-pair-budget.md` (evidence added).

Every pin and the re-bless were run locally on this branch at each ε they touch.
