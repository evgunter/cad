---
id: the-klein-loop-sweep-has-no-document-spelling
kind: issue
title: an out-of-plane sweep has no document spelling: a document's path is planar, so projectbox's helix spring is not sayable
status: closed
opened: 2026-10-02
closed: 2027-01-02
priority: P1
cost: H
refs: [node-sweep-evaluates-along-its-path, python-authors-a-path-and-a-sweep]
pr: 12490
---

Found by SHOW's `klein-scene-should-adopt-the-one-body-loop-sweep`
unit (2026-10-02). The north-star audit's row 15 (`klein`) moved from
YES to NO on it (`docs/guide/north-star-audit.md`).

## What

The `klein` scene's top loop is now ONE `sweep::sweep_body` of an
annulus (`circle_split` × 4 per wall) along a spine built by
`geom::NurbsCurve3::interpolate` through 49 sampled points of two
tangent arcs, placed by `geom_core::linalg::frame::path_start_frame`
(`demos/tour/src/klein.rs`, `loop_spine` / `sweep_loop`). A Python
author cannot say it, for two reasons:

- the sweep: `Node::Sweep` exists in editor-core, but `wire_sweep`
  refuses unconditionally (`SWEEP_FRONTIER`, `editor-core/src/eval/wire.rs`),
  and `pncad.pyi` binds no constructor for it — the audit's G2, which
  already holds `lily`, `s_duct` and the twisted duct;
- the path: the recipe's path operand is a profile LOOP, and no node
  authors an open 3-D curve interpolated through points (nor joins two
  exact arcs into one). Even with the sweep un-banked, this loop's
  spine has no node.

`TestKlein` (`crates/pncad-py/tests/test_north_star.py`) now executes
the bulb only; the elbows it used to build left the scene.

## Done when

`klein`'s whole bottle is authorable from Python — the sweep node bound
and un-banked, and a path node that carries this spine (an
interpolated curve, or a join of two arcs) — and the audit's row 15
flips back to YES with `TestKlein` building the loop.

## A second scene on the same two doors

SHOW's `long-turn-helix-has-no-demo` (2026-10-03) put a six-turn
square-wire spring in `projectbox` (`demos/tour/src/projectbox.rs`,
`coil` / `spring`): one `sweep_body` along a helix interpolated through
32 points a turn. Same sweep bank, same missing interpolated-curve
node — or a helix node, which would carry the exact curve rather than
an interpolant of it. The audit's row 40 moved from YES to NO on it;
it flips back with this row, `TestProjectbox` building the spring.

- 2026-11-03 — moved from LIB to PYDOOR by `git mv` when LIB closed, id and body unchanged (LIB had three P1 rows left behind 124 closed ones; its library-door rows went to PYDOOR, opened for them, and its tag, stub, census and projection rows to BIND; Ev, in chat).


## `path_start_frame` retired (FRAME, PR 6465, 2026-11-03)

`geom_core::linalg::frame::path_start_frame` and its Python spelling `Frame.path_start_frame` retired in PR 6465, with the `FrameInput::{Tangent, ReferenceLadder}` words. A frame across a direction with no stated reference is now a written frame turned onto it: `RigidMotion::turned_onto(self, direction, site, band)` (`crates/geom-core/src/linalg/rigid_motion.rs`), e.g. `RigidMotion::axes_xy(p).turned_onto(t̂, …)` for a sweep's start. The klein loop's start placement is now `scalar::frame_across` (`demos/tour/src/scalar.rs`), which calls it. This row's status and title are the owning program's call.

## Re-scoped to the out-of-plane scenes (PYDOOR sweep-eval lane, 2026-12-06)

The sweep half of this row is gone: `node-sweep-evaluates-along-its-path`
made `Node::Sweep` read a `Node::Path` (an open planar chain of line and
arc legs) and build along it (`wire_sweep`,
`crates/editor-core/src/eval/wire.rs`; `sweep::path_sweep`), and
`SWEEP_FRONTIER` is retired. What remains is the path half, and it
divides by plane:

- **`klein`'s loop is planar**: two tangent arcs, 270° then 90°, in the
  bottle's xz plane, so it is a document path of two `tangent_arc_to`
  legs and its annulus, cut as the scene cuts it, a profile. It leaves
  this row. What it still waits on is Python's constructor
  (`python-authors-a-path-and-a-sweep`); whether a 270° tangent arc leg
  replays and sweeps as one leg has not been run, and is that unit's
  to find. The audit's row 15 flips with that unit, not this one.
- **`projectbox`'s spring is out of plane**: a helix, which no planar
  chain is. A document's path holds no 3-D leg (DESIGN
  `[variables.kinds]`, `Path`; LIBRARY-DESIGN §L7 LQ3(a): NURBS and 3-D
  legs banked), so this row is now that: an out-of-plane path, a helix
  leg or an interpolated 3-D curve, with `sweep::path_sweep` able to
  carry a section along it. The audit's row 40 flips with this row.

The title above is the re-scoped one; the sections before this one are
the finding as filed.

## `klein` flipped (PYDOOR py-sweep lane, 2026-12-06)

`python-authors-a-path-and-a-sweep` bound `Node.path` and `Node.sweep`.
`TestKlein` (`crates/pncad-py/tests/test_north_star.py`) builds the loop
as the annulus swept along two `tangent_arc_to` legs and places it on
the bulb's neck; the audit's row 15 is YES. The 270° tangent arc replays
and sweeps as one leg: the row asserts the two-arc loop has exactly
twice the leg walls of the 270° arc swept alone. `s_duct` (row 20), a
planar S, flipped with it (`TestSDuct`). What this row still holds is
`projectbox`'s helix, and G2 holds `lily` and the twisted duct beside it.

- 2026-12-23 — P1, from P3: the guide's audit marks it as a gap, and it
  blocks four of the tour's 54 stops from being written as a document.

- 2026-12-26: parked on NEWVERBS's `a-document-and-python-sweep-along-a-screw`
  (PR 10708), which writes a square-wire spring in a document and in
  Python. When it lands, `projectbox`'s spring and the audit's row 40 are
  what is left to check here.

- 2026-12-26: open. PR 10708 writes the spring: `Node.sweep(profile,
  SweepMotion.screw(ScrewStance.beside(axis), climb, turns))`. Left here:
  `TestProjectbox` building `projectbox`'s spring with it, and the audit's
  row 40.

- 2026-12-29 (LOFTMATCH, the tour's spring cell): the spring is out of
  `projectbox`, so the audit's row 40 is YES. The tour has two springs now,
  in `springs` (`demos/tour/src/springs.rs`, row 59). The one swept along a
  screw is a document, and `TestSprings` builds it from Python. The other
  is swept along a helix, on purpose, by the frame that turns about no
  tangent, so a screw does not write it. That one and the twisted cubic of
  `twisted_duct` are what this row still holds: a path that leaves its
  plane.

## Closed

2027-01-02. Ev's answer on PR 11954 (2026-12-28) took the ground from what was
left. The two scenes call `sweep_body`, which is a loft under a sweep's name
and is to go, and a sweep along a free curve waits for a part that needs one.
So the twisted duct and the helix spring are
`work/lathe/a-fitted-sweep-strays-from-its-path-and-says-nothing.md`'s. A path
of lines and arcs that leaves its plane, which no scene asks for and a bent
tube does, is `a-documents-path-stays-in-one-plane`.
