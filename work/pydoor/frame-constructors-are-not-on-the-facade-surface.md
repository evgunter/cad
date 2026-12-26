---
id: frame-constructors-are-not-on-the-facade-surface
kind: issue
title: The frame constructors point_at and mirror_across_plane are reachable only as pncad::geom_core::linalg::frame, while Python meets them as Frame methods
status: open
opened: 2026-09-12
priority: P3
cost: E
---


## Finding

**Raised by SCALAR's S393 lane** while putting the tour's sweep cells
onto the kernel's start-frame door, from the seat of a demo (the demo
rule: awkwardness met writing a demo is a library finding,
`memories/demo-purpose.md`).

`geom_core::linalg::frame` carries the frame constructors —
`path_start_frame`, `point_at`, `mirror_across_plane`. A façade caller
reaches them only by their full module path:

```rust
use pncad::geom_core::linalg::frame::path_start_frame;
```

Five segments, through a re-exported crate, past two modules the façade
never otherwise asks a caller to name. `pncad::prelude` re-exports
`Affine3`, `Mat3`, `Point3`, `Vec3`, `Tol` and the whole numbers-and-
frames tier (`prelude.rs`, section 1) — every TYPE a frame is made of,
and none of the three doors that make one.

**Python meets the same doors at a much shorter spelling.**
`crates/pncad-py/src/py/place.rs` binds them as static methods on
`Frame`: `Frame.path_start_frame(origin, tangent)`,
`Frame.point_at(...)`, `Frame.mirror_across_plane(...)` — and supplies
`Tol::witness()` itself, so the Python caller passes two arguments where
the Rust caller passes three and a module path. The standing goal is
that every demo be authorable through the bindings and that the two
surfaces agree; here the Rust side is the awkward one.

## What the spelling costs, measured (2026-09-15, S393's fix pass)

Three readings from the seat of the tour, each one a thing the Rust
caller pays and the Python caller does not:

- **The obvious call does not compile.**
  `path_start_frame(Point3::origin(), Vec3::unit_z(), Tol::witness())`
  is `error[E0283]: type annotations needed` — the door is generic over
  `T: Decide`, `Point3::origin()` and `Vec3::unit_z()` are generic
  constructors, and nothing in the expression pins `T`, so the user
  writes `Point3::<f64>::origin()` to get past it. A caller who HAS a
  curve never meets this (the arguments come from `eval`/`deriv` and
  carry the scalar), which is why it is invisible from inside the
  kernel and is the first thing a reader reaching for the door by hand
  hits. Python's `Frame.path_start_frame(origin, tangent)` has no such
  arm.
- **Five segments of module path**, above, for a door whose two
  siblings a caller reaches the same way.
- **A caller names the door for something it is not.** The door is
  spelled for a path's START and knows nothing about one — it takes a
  point and a tangent — so a loft placing every section by the normal
  plane writes its own wrapper over it
  (`demos/tour/src/skinned.rs`'s `tube_place(path, i, roll, tol)`)
  rather than calling a door named for what it wants. That half is
  PROPS's naming row
  (`path-start-frame-is-the-only-frame-from-a-tangent-and-is-named-for-the-start`);
  what belongs here is that the wrapper is the ergonomic consequence,
  and it is written once per caller.

**One more the same lane could not fix**: the twisted cubic is authored
twice, in `demos/tour/src/skinned.rs` (`cubic_spine`) and in
`crates/sweep/tests/turning_orientation.rs` (`torsion_path`) — the same
33 points at the same coefficients. Neither can share: a demo cannot
link a dev-gated test home, and the tour is not a dependency of the
suite. It is the same shape as the copies `S393` folded, one layer out,
and it has no fix that does not go through a shared fixture the façade
can reach.

**Where**: `crates/pncad/src/prelude.rs` (section 1, "Numbers and
frames"); the callers `demos/tour/src/skinned.rs` (sweep cell,
`tube_place`, `cubic_spine`) and `crates/pncad-py/src/py/place.rs` for
the Python spelling.

**Confidence**: sure (the spelling is in the tree twice, both ways).

**Verdict:**

- 2026-11-03 — moved from LIB to PYDOOR by `git mv` when LIB closed, id and body unchanged; priced E (was legacy D) in the move (LIB had three P1 rows left behind 124 closed ones; its library-door rows went to PYDOOR, opened for them, and its tag, stub, census and projection rows to BIND; Ev, in chat).


## `path_start_frame` retired (FRAME, PR 6465, 2026-11-03)

`geom_core::linalg::frame::path_start_frame` and its Python spelling `Frame.path_start_frame` retired in PR 6465, with the `FrameInput::{Tangent, ReferenceLadder}` words. A frame across a direction with no stated reference is now a written frame turned onto it: `RigidMotion::turned_onto(self, direction, site, band)` (`crates/geom-core/src/linalg/rigid_motion.rs`), e.g. `RigidMotion::axes_xy(p).turned_onto(t̂, …)` for a sweep's start. The constructors this row lists are now `point_at` and `mirror_across_plane` in `frame`, with `turned_onto` on `RigidMotion`. This row's status and title are the owning program's call.
