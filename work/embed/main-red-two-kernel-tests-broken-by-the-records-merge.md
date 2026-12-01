---
id: main-red-two-kernel-tests-broken-by-the-records-merge
kind: issue
title: Main red: two topo kernel tests broken by the embed/records merge (boolean_reduce doctests call finish on a Body; a rows file reads the public surface door)
status: closed
opened: 2026-12-01
priority: P1
cost: E
closed: 2026-12-01
---



Found by VGEOM's `vgeom/resting-tool-site` lane (PR 7943), whose kernel job
ran these on a branch where neither file differs from `origin/main`. Both
arrive with the `embed/records` merge (PR 7124, merge `f767b3f1e9`), so the
lane that owes the fix is EMBED's.

1. **Doctests `boolean::boolean_reduce` fail to compile (E0308).**
   `crates/topo/src/boolean/mod.rs:6639` and `:6664` call
   `topo::finish(Body::<f64>::new(), Tol::witness())`, but `finish` now
   takes a `Built<T>` (`crates/topo/src/finish.rs:1191`; the signature
   change is `a1f92bc442`, "the Body-to-Built conversion go[es]"). Fix:
   build the `Built` the way the crate's own callers do.
2. **Slow set: `live::tests::the_public_surface_door_is_read_only_outside_the_crate`
   panics** (`crates/topo/src/live.rs:2303`): "the public surface door read
   inside the crate: [crates/topo/src/boolean/ops_gate_finding_set_rows.rs]".
   The read is `base.face_surface(f)` at
   `crates/topo/src/boolean/ops_gate_finding_set_rows.rs:119`, added by
   `f5438f163d` ("the Boolean gate's refused set reads its records"). Fix:
   read the surface through the crate-internal door, as the census asks.

Every PR whose diff selects the topo kernel job inherits both reds until
this lands; VGEOM annotated PR 7943 with this row.

## Closing note (2026-12-01, the records lane)

Both fixed on `embed/records`, on main `f186250ab3`.

1. The two doc examples of `boolean_reduce` build their operand as the
   crate's callers do, `topo::finish(topo::Built::of(Body::<f64>::new()), …)`.
   Cause: main added those doctests while the lane was stopped, and the
   merge's run list held no `cargo test --doc`.
2. The row's cap filter reads each face through `Body::face` and its
   resolved view's `surface()`. Cause: `live.rs`'s guard scans the crate's
   source for the public surface door, it is in the slow set, and the row
   file written on 30 November was new source that no run of that guard
   saw.
