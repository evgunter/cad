---
id: a-shared-runs-far-end-is-decided-positive-by-the-boxs-own-width
kind: issue
title: How far two faces both run beside a tangent line is decided by the box's own width, so a leaf parts or refuses with nothing open
status: closed
opened: 2026-12-27
closed: 2026-12-28
priority: P1
cost: M
pr: 11958
---

`geom_brep::shared_run` reads how far two faces both run beside their tangent line, on each side, as an enclosure of
two ends, `near` and `far`, each decided as a margin (`SharedRunRead::Run`). A side whose edge lies on the line all
along it runs nowhere, and `covers` says whether it does.

**The cause** (run on all six): `covers` read the edge's end and the line's end each by its own `f64` bracket, at the
end that grants less. Both move with the boxed height, so over a box they stood apart by its width, and the cover that
every member has was not granted. The side then read the cap, the quarter turn, which is decided `Positive`: a decided
reading leaves nothing open. The pair was `SharedRun::Straddles`, which the tangency's reader takes as an answer. (The
title is what was first read into it. The far end was the cap, and not as wide as the box.)

**What reads it now:** `uncovered`, the length left uncovered, each gap a difference of two places taken in the scalar.
Seed 1860: the line's end less the edge's end is -1e-9 over the whole box. Where the box does straddle the end of a
cover, the side holds both readings and the run is left open.

Six scenes of the draw of `the-glue-door-glues-two-tangent-carriers-faces-that-stand-apart` (seeds of
`crates/sweep/probes/touching.rs` at 10024a4c109, ε 1e-9), each with a height boxed. The `f64` record has `Run` `Zero`
twice for a pair where the box's has `Zero`, `Positive`:

| seeds | the box | half-width |
|---|---|---|
| 2843, 4165, 5583 | builds the same body, 4, 4 and 16 `Run` readings turned, nothing open | 2.9e-6, 5.2e-7, 2.1e-6 |
| 1860, 4280, 6605 | **refuses `TangencyUnsupported`, nothing open**, where the nominal builds | 3.1e-6, 1.3e-7, 2.2e-6 |

Before, the drive refused the first three as parted, and the last three with no reason that a split could act on. All six
stand on `d8e1e723e35` too, which holds PRs 11784, 11811, 11821 and 11827.

**One of them by its numbers** (1860): a rod of radius 0.5 about (1, 1.5) from z = 0.5, its height 1 boxed, less a
block over [0, 1] x [1, 1.5], from z = 0 to 2.

**After:** all six build over the box. 2843, 4165, 5583 and 4280 hold every member's record. 1860 and 6605 build and
still part, by `LinkRead::Wedge`, which is
`work/boxfinish/four-drawn-booleans-leaves-part-from-their-nominals-with-nothing-open.md`.

**Closed by** `uncovered` in `crates/geom-brep/src/shared_run.rs`, whose rows hold each outcome: an edge that ends with
the line covers it over a box, and a cover that only some members have leaves the run open. The row
`crates/sweep/tests/a_touch_is_read_alike_where_a_height_is_boxed.rs` holds two scenes like 2843 and 4280 through the
booleans, over the box and at three members.
