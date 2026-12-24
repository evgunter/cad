---
id: private-extruded-wrappers-over-test-support-extruded
kind: issue
title: Sweep suites spell the extrusion that test_support already offers, as private extruded wrappers and inline in test bodies
status: open
opened: 2026-09-26
priority: P4
cost: M
---


## Finding

- **Where**: `crates/sweep/tests` — `bool1_fix_pass.rs` (~:40),
  `bool1_r1_probes.rs` (~:45), `bool1_r2_probes.rs` (~:19),
  `p1b_r1_probes.rs` (~:110), `shellfix1_r1_probes.rs` (~:52),
  `verbs_shell_r2b.rs` (~:67), `review_fillet_h7_r1_probes.rs` (~:73,
  takes its plane), and two variants: `verbs_shell_r2_probes.rs`
  (~:88, returns `Option`, so it is a fallible door, not a copy) and
  `review_closed_chain_junctions_r1_probes.rs` (~:317, tangent joints
  on a single bulge loop); `m5_s11_concave_sense.rs` `extruded_twin`
  (~:542) is the same body again.
- **Confidence**: sure; each read.
- **Raised by**: the `dup/sweep-topo-drain` fix pass, 2026-09-26, while
  confirming at HEAD that `mate2_common::extruded` was gone
  (`git grep 'fn extruded'` over `crates/sweep/tests`).

Each is `Profile::new(plane, loops).validate(tol)` then
`extrude(.., Distance(h), tol).body` — the six lines
`sweep::test_support::extruded(plane, loops, h, tol)` is, with the
plane fixed to `SketchPlane::xy()` and the tolerance to
`Tol::witness()`; they differ only in their `expect` messages. PR #3284
folded `mate2_common`'s copy (which lifted the plane) onto
`extruded(sketch_at(z0), ..)`.

## What a taker owes

Fold the seven exact copies (and `extruded_twin`) onto
`test_support::extruded(SketchPlane::xy(), .., Tol::witness())` or
`sketch_at(0.0)` (measured `Debug`-equal to `SketchPlane::xy()` in
that PR), per call site or through one named xy wrapper in
`common` — about forty call sites. Keep `verbs_shell_r2_probes`'
fallible one unless a fallible door is added beside `extruded`; decide
whether `review_closed_chain_junctions`' tangent-joint loop is a loop
concern or an extrusion one.

Moved from REROUTE to COMB on 2026-11-20, by `git mv`, when REROUTE merged into COMB: REROUTE held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one COMB carries.

## Merged from the-box-extrusion-written-inline-inside-test-bodies

The same construction with no helper around it: a rectangle loop, a sketch
plane and an `extrude` call written inside a `#[test]` body, where
`topo::test_support::brick` or `sweep::test_support::extruded` would do. The
sweep at `5b4979ef2` matched 166 functions and left **at most 100** once
the ones that return a body were taken out. That is a ceiling: each needs
reading, and a row whose subject is the extrusion itself stays. Instrument:
a function whose body holds an extrusion atom (`extrude(`, `Extrusion::`,
`extruded(`) and four consecutive two-coordinate expressions that form an
axis-aligned rectangle.

**The wrappers have multiplied since this was filed.** On 2026-12-24
`fn extruded` has about 25 private definitions in `crates/sweep/tests`, among
them `boolean_tangent_rim_review`, `walls_of_one_solid_that_cross`,
`edge_join_pair_loci`, `a_coaxial_kiss_along_a_circle`, `wedge_end_doors`,
`axis_lap`, `one_segment_loop` and `a_plane_across_a_one_face_wall`. Several
take `z0` or a plane, so the shared door may want that argument first.
