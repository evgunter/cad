---
id: sweep-probe-rows-print-their-answer-and-assert-nothing
kind: issue
title: About forty default-suite probe rows in sweep's tests print their answer and assert nothing, some beside a stated claim or a computed closed form
status: open
opened: 2026-12-25
priority: P3
cost: M
---

## Finding

These rows are `#[test]`, are not `#[ignore]`d, and hold no `assert`,
`panic!` or `expect_err` on the answer that they are named for. Both arms
of the call print. Each goes red only if a fixture's own `expect` fails or
the kernel panics. All are in `crates/sweep/tests/`.

Found by reading, 2026-12-25. Nothing was run, so what each one answers
today is not recorded here.

**A claim or a closed form stands beside the print.** These are worth
most, because the expected answer is already written down:

- `sf2a_r1.rs:267` `r1c_chamfered_cube_is_a_valence_four_planar_corner`:
  "the door must refuse typed and must never build". A shell that builds
  is printed. (`sf2a_r2_probes.rs`'s first chamfered-cube row does assert
  a `TogetherCorner` refusal, so this one may only need deleting.)
- `sf2a_r1.rs:336` `r1d_the_straight_footprint_vertex_through_shell` and
  `sf2a_r1.rs:580` `r1g_box_control`: both compute `want` from
  `wall_volume` and print `got - want`. `sf2a_r2_probes.rs`
  `r2a_straight_vertex_prism_through_shell_at_head` prints the same
  prism's wall beside "closed form 0.157".
- `bool2_r2_probes.rs:563` `r2_planar_cap_misread_blast_radius`: prints
  each cap point's answer with "(truth: OnBoundary)". The row
  `r2_planar_base_cap_interior_is_on_the_boundary` in the same file
  asserts one point, on the cylinder's base; the top cap, the cone, the
  frustum and the quarter cone are asserted by neither.
- `shell8_r1_probes.rs:300` `r1_a_part_inside_another_solids_void`: a
  0.02 clearance shelled at 0.05, to see "whether the verb notices" that
  the walls cross. If it builds, tier 3's verdict and the volume are
  printed.
- `verbs_shell_r2_probes.rs:553`, `:591`, `:621`: whether check 9
  (`RingMeetsOuter`) sees a ring vertex on an outer edge, a tangent ring
  and an off-centre overlap, printed at every gap down to 0.
- `sf2b_r2_probes.rs:554` `r2_which_branch_each_fixture_takes`: prints
  `topo::is_axial` for seven bodies.
- `shell9_r2_probes.rs:274` `r2_multi_solid_pays_one_mint`: prints the
  pair's row count against the two bodies' counts, which should sum.
- `bool3_r1_probes.rs:112`
  `r1_the_shell_guard_window_versus_the_rejected_sqrt_law`.
- `verbs_pierce_r2_probes.rs:203`
  `r2_stacked_boxes_calibrate_the_cosurface_claim`.

**A measurement or an outcome table**, with no expected value written:

- `bool1_r1_probes.rs:192`, `:270`, `:297`; `bool2_r2_probes.rs:361`
  (it prints arithmetic on ε and calls no kernel code), `:515`
- `mate2_r1_probes.rs:80`, `:116`; `r2_mate3_probes.rs:100`
- `review_pr12_probes.rs:59`, `:147`, `:203`, `:479`, `:506`; and `:117`
  `probe_b_hexagonal_prism_over_refusal`, which asserts only that its
  fixture has 18 edges
- `review_d2_adv_probes.rs:523`; `review_m6_3_loft_probes.rs:65`;
  `review_ring_clearance_r1_probes.rs:352`; `offc_r1_probes.rs:580`;
  `verbs_ga_r2_probes.rs:391`
- `sf2a_r1.rs:533`; `sf2a_r1_head.rs:224`; `sf2b_head.rs:300`, `:346`;
  `sf2b_r2_probes.rs:495`
- `shell7_r2_probes.rs:106`; `shell8_r1_probes.rs:573`

**Dumps for a diff across two trees**: `cert_m2r1_passes.rs:125`, `:137`,
`:150`, `:274`; `shell7_r2_probes.rs:521`; `shell9_r1_probes.rs:165`;
`verbs_shell_r2_probes.rs:664`. The `*dump*.rs` files are
[never-pushed-review-harnesses-and-dump-files-are-unread](never-pushed-review-harnesses-and-dump-files-are-unread.md)'s.

The list comes from a script that looks for an assertion in the row and in
the same-file helpers it calls. It was then checked by reading most of the
rows, not all of them, so read a row before changing it.

## Fix

Row by row: assert the claim where one is written, at every gated ε;
`#[ignore]` a measurement or a dump with its run command; delete a row that
an asserting row already covers. If a row with a written claim turns out to
answer otherwise, that is a kernel finding and gets its own row.
