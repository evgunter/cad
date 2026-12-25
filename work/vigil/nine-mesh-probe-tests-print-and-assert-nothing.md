---
id: nine-mesh-probe-tests-print-and-assert-nothing
kind: issue
title: Nine mesh probe tests print what they measured and assert nothing, and three of them catch a panic and pass
status: open
opened: 2026-12-25
priority: P3
cost: E
---

## Finding

Nine `#[test]` functions in `crates/mesh/tests` have no assertion on what
they measure. Each builds its fixture (a fixture that panics does fail the
row) and then prints the answer it was written to look at.

Three of them also run `tessellate` under `catch_unwind` and print `PANIC`,
so a mesher that panics on the fixture passes:

- `mesh7r1_probes.rs:221` `three_rectangles_sharing_a_pole_crossing_arc` and
  `mesh7r1_probes.rs:361` `three_rectangles_with_a_seam_sharing_a_pole_crossing_arc`,
  through `report_tessellate` (`:88`). They also print the volume beside the
  exact `4π/3`, and `check_mesh`'s answer, unread.
- `mesh11r2_probes.rs` `r2_both_witnesses_through_tessellate_printed`,
  through `outcome`.

In both helpers the caught closure also runs `test_support::finished`, on
bodies whose own comments say tier 3 refuses them. So the panic may be the
fixture's, with `tessellate` never reached, and the row would not show it.

The other six print a verdict that a wrong mesh would change:

- `mesh7r1_probes.rs:397` `report_band_arm_under_the_runs_eps`: whether an
  empty body meets `TessellateError::Band`.
- `r1_probe_bool_route.rs:136` `r1_probe_boolean_near_tangent_pole_cut`:
  every refusal and every mesh is printed. Its doc says that a panic is the
  loud outcome, which holds here, since nothing catches it.
- `r2_mesh2_probes.rs:88` `r2_annular_cap_with_subfloor_noise` and `:172`
  `r2_slit_annulus_at_several_proportions`: each prints `check_mesh`'s
  answer, so an open mesh and a refusal both pass. Their neighbour
  `r2_e2e_nonconvex_cap_at_subfloor_noise` (`:143`) asserts.
- `r2_cert9_probes.rs:184` `p3_anchor_arithmetic_at_extreme_placements` and
  `r1_probes_issue303.rs:121` `r1_bbox_extremes`: `signed_volume` at huge
  coordinates, where NaN and 0 are printed like any other answer.

The digest rows that print and assert nothing (`r1_probe_hash.rs`,
`mesh10r1_digest.rs`, `mesh10r2_digest.rs`) are left to
`work/perf/fnv-digest-and-memo-machinery-copies.md`. That row names only the
first of the three.

## What closing it takes

For each row, run it once at each CI ε, then assert the answer it prints
(the variant of a refusal, or `check_mesh` and the volume of a mesh) or
delete it where a live row already covers the fixture.

## Not verified

Read, not run: what each row prints today is not recorded here.
