---
id: the-euler-op-polyhedron-builder-has-no-home
kind: issue
title: the Euler-op polyhedron builder (named corners and face cycles to a planar body) has a home only for topo's own test rows; copies live on probe branches, and the Rodrigues turn its poses use is written three times
status: open
opened: 2026-12-06
priority: P4
cost: E
---


## Finding (embed/wedge-clears review, 2026-12-06)

`crates/topo/src/tongue_rows/rows.rs` carries `topology` and
`polyhedron`: a plane-faced body by Euler ops from named corners and
CCW face cycles, every edge a line, every face a Newell plane, every
edge described as its faces' intersection. It was copied from the
near-locus probe (`embed/near-locus-probe` @ `1ea7905248`,
`crates/topo/src/near_run_bodies/rows.rs`), which copied it from
`embed/run-probe` (`76c60cd198`, `run_probe_embed.rs`). Rows that need a
hand-built polyhedron (bodies no door builds) have no shared builder in
`topo::test_support`; each copy drifts on its own. A home there, with
the pose as a rigid map of the corners, would serve them.

## 2026-12-06: one home for topo's rows; what is left

The two copies on the tree, `tongue_rows/rows.rs`'s `topology` and
`revolved_notch_bodies/rows.rs`'s (byte-identical), are one function
now: `crates/topo/src/polyhedron_by_euler_ops.rs` (`#[cfg(test)]`,
generic over the scalar), which both row files read. Left:
- the probe branches' copies (`embed/near-locus-probe`,
  `embed/run-probe`), which a probe reads as it stands;
- the builder is `#[cfg(test)]` in `topo`, so no integration test or
  other crate reaches it; a home in `topo::test_support` would;
- the Rodrigues turn of a point about an axis through the origin is
  written three times: `tongue_rows/rows.rs` `turned`,
  `crates/topo/tests/contact9_side_codes.rs` `turned`, and
  `sweep::test_support::turn_about` (an `Affine3` about a point), the
  last in a crate neither of the others can reach. Not folded: no home
  serves all three today.
