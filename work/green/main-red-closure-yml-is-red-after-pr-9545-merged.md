---
id: main-red-closure-yml-is-red-after-pr-9545-merged
kind: issue
title: main red: closure.yml is red after PR 9545 merged (editor-core a_loft_with_pinned_corners_is_named_whole)
status: closed
opened: 2026-12-17
priority: P1
closed: 2026-12-18
---


`closure.yml` went red on PR 9545 after it merged (https://github.com/evgunter/cad/actions/runs/50072490153). That
run tests the dependent closure less the crates the PR seeds, outside
`gate ok`, so the gate was green when the PR merged.

Failing tests:

- `editor-core names::emit_sweep::tests::a_loft_with_pinned_corners_is_named_whole`
- `mesh division::tests::an_end_line_is_its_polygon_corner_bitwise_on_its_own_face`
- `mesh trimmed::collapsed_rows::a_collapsed_sides_vertex_is_decided_at_the_band`
- `step-import::all chart_singularity_vertex::every_chart_singularity_a_file_puts_in_a_face_imports_as_a_vertex_of_it`
- `step-import::all poles_inside_a_seam_region::a_flipped_sphere_face_is_named_by_its_regions_side`
- `step-import::all poles_inside_a_seam_region::a_side_cut_ball_holding_its_poles_inside_its_faces_imports_and_measures`
- `step-import::all poles_inside_a_seam_region::the_cover_census_reads_a_seam_region_holding_a_wrap_tip`
- `step-import::all poles_inside_a_seam_region::the_side_cut_ball_flipped_whole_names_each_face_by_its_side_and_its_pole`

Done when: each is green on main, or pinned on a row that owns it, and
the cause is traced to PR 9545 or to a merge beside it.

## Closed (2026-12-18): not a red on main

Closed by GREEN's lane A (PR 9574). PR 9545 merged into `embedgate/gate`,
EMBEDGATE's staging branch, not main: its merge `693463eee7` is on that
branch and not on main. On main all eight pass with the slow set (probe
50235574480 on `82e0d19424`, 9 of 9). The eight failures are the embedding
gate's own refusals on that branch (`EmbeddingUncertified`: `Uncertified`
on the departure arm, `Budget` at 65536 cell pairs, and the undecided
self-meeting), and each is already listed on the gate branch's landing
census in `work/embedgate/the-at-rest-gate-certifies-embedding.md`, which
EMBEDGATE owns; they reach main only with the gate. The reporter filed
this because it reads whether a PR merged and not where:
`closure-red-files-a-main-red-for-a-pr-merged-into-a-branch-that-is-not-main`.
