---
id: sweep-rows-that-claim-a-build-pass-on-any-refusal
kind: issue
title: Sweep rows whose doc claims a body builds, or never answers wrongly, stay green when the door refuses everything
status: open
opened: 2026-12-25
priority: P3
cost: M
---

## Finding

These rows let a refusal through with a print, a `continue` or nothing, and
most assert only inside the `Ok` arm (`r2_partial_revolve_axis_touching_cap`
checks that a refusal is one of four named ones). A door that began to refuse all of
their inputs would leave them green. All are in `crates/sweep/tests/`.
Found by reading, 2026-12-25. Nothing was run, so which arm each takes at
each ε is not recorded here.

**The row says that the body builds:**

- `pcurve_p1b_r2_probes.rs:408`
  `r2_an_undeclared_edge_still_crosses_a_non_translating_offset`: "the
  offset must go through". `outcome.err()` is printed, and the assertion
  runs only `if outcome.is_ok()`. The row also returns early if the
  fixture has no cone face.
- `shell5_r1_probes.rs:374`
  `r1p6_open_a_void_ceiling_with_a_pillar_through_it`: the row that closed
  [shell-open-on-a-void-face-with-a-hole](../shell/shell-open-on-a-void-face-with-a-hole.md)
  on a closed form of 11.528. A refusal by the profile, by the boolean or
  by `shell_open` itself is printed and passes, as does a boolean that
  returns no body. `verbs_shell.rs` and `shell5_r2_probes.rs` open no holed void ceiling;
  the other suites were not searched.
- `verbs_shell_r2_probes.rs:457` `r2_one_holed_extrusion_opens`: the named
  control, asserted only `if let Ok(cup)`.
- `sf2a_r2_interval_probe.rs:88`
  `interval_offset_planes_together_hexagon`: its box sibling in the same
  file `expect`s the build. This one prints a refusal and passes.
- `pcurve_p1b_r2_probes.rs:154`
  `r2_no_product_verb_hands_back_a_scaffold_at_rest`: the shell, chamfer
  and fillet bodies join the corpus only `if let Ok`, so a verb that
  refuses drops out of it unseen.

**The answer that comes back is not checked:**

- `m5_pr9_sector2.rs:99`
  `an_off_ruling_tangent_plane_still_grazes_honestly`: two named refusals
  panic, and any other `Err` and any `Ok` pass, whatever body it holds.
  The row above it, for the same cylinder on its ruling, asserts the whole
  cylinder below the plane and nothing above, which is the answer here too.
- `verbs_shell_r2_probes.rs:149` `r2_partial_revolve_axis_touching_cap`:
  "never a validated wrong body", yet the volume is printed beside a
  "naive wedge closed form" and not compared. That form leaves out the
  walls on the two meridian caps, so it is not the expected value.
  The next section gives the true one.
- `review_m5_pr9_boss_probe.rs:373`
  `a_boss_overhanging_the_plate_edge_hits_the_curved_pierce_frontier`:
  "the volume must be right", and the `Ok` arm prints it with "inspect".

**Closed forms for four of these**, so that the `Ok` arm can assert one.
With both meridian caps moved in by `t`, a wedge of turn `θ < π` keeps the
azimuth `θ − 2·asin(t/ρ)` at radius `ρ`. That is `common::torus_walls`'
`strip_cut_volume` with `caps = 2`, from the larger of `t/sin(θ/2)` and
`rᵢ + t` out to `r − t`, over the height `h − t`. The integrals were checked
against a midpoint sum outside the kernel, and no body was measured.

| row | cup volume |
|---|---|
| `r2_partial_revolve_axis_touching_cap`, θ = π/2 | 0.0377172538 (the naive form prints 0.0228747215) |
| the same, θ = 2.4 | 0.0503273502 (the naive form prints 0.03495) |
| `r2_partial_revolve_annular_cap`, θ = 2 | 0.0395093275 |
| `r2_one_holed_extrusion_opens`: `(1 − 0.04π)·0.6 − (0.81 − 0.0625π)·0.55` | 0.1870940238 |

**"Never wrong" sweeps with no count of what was answered.** A refusal is
allowed here on purpose. What is missing is a floor, or a pinned refusal,
that shows that the assertion ran:

- `split_tangent_edge_curved.rs:479`
  `a_near_graze_of_a_cylinder_never_answers_wrongly`: 24 splits, each
  `else { continue }`. Its doc says that only "the tightest inside offsets
  refuse".
- `germ_torus_doors.rs:676`, `:716`, `:850`, `:884`, `:914` and
  `germ_interior_oval.rs:530`: each a single union or trace under
  `if let Ok`.
- `review_m5_pr9_inband_at_rest.rs:20`: any refusal of the profile
  returns before the body is built, and the row's own comment says that
  the profile door reads the same sagitta. If it always refuses, the
  contact-mark assertions never run.
- `review_m2_pr4.rs:785`
  `survives_near_cosurface_dies_typed_at_the_profile_gate`: `Err(_)` on
  both profiles, so a refusal for an unrelated reason passes. Its twin in
  `review_m2_pr5.rs`, `survives_near_collinear_cone_join_is_refused_upstream`,
  names the refusal.

[folded-slab-strands-a-hand-derived-volume-and-a-silent-refusal-arm](folded-slab-strands-a-hand-derived-volume-and-a-silent-refusal-arm.md)
is the same shape in `review_s12_adv.rs`, with a mutation that shows it.

## Fix

Run each row at the three gated ε and read which arm it takes. Where it
builds, `expect` the build. Where it refuses at one ε, name that refusal
and its ε, as `test_utils::kernel_limit` does. For a sweep, count the
answers and assert the floor that is measured.
