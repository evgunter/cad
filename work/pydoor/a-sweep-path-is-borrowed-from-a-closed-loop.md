---
id: a-sweep-path-is-borrowed-from-a-closed-loop
kind: issue
title: The fitted sweep takes a curve, and no door makes one of an OpenPath: a caller converts each leg by segment_curve, and Python has no curve value at all
status: open
opened: 2026-11-29
priority: P3
cost: M
---


## Finding

**Raised by STRUT** (`strut/skin-refusals-name-their-locus`, 2026-11-29),
from the demo tour, the library's usage oracle (`memories/demo-purpose.md`).

A caller who wants to sweep along a path has no door that authors one.
LIBRARY-DESIGN LQ3(a) (ratified on #362, `docs/LIBRARY-DESIGN.md` §L7,
"LQ3 — U4's landing site") puts exact path legs in the `profile`/PATHS
layer as an OPEN-CHAIN vocabulary; it is unbuilt (the doc's own header
says so: "LQ3(a)'s open-chain path vocabulary ... stay the named design
conversation"). So:

- `demos/tour/src/skinned.rs` (the sweep cell, `segment_curve(SketchSegment::Arc { a, b, arc }, …)`)
  authors a CLOSED loop — the arc and a closing chord, `start(a).arc_to(…).line_to(Start, …)` —
  only to read its first segment back as an arc carrier, then converts
  that one segment through `sweep::segment_curve`. The chord exists to
  satisfy a closure the path does not have.
- `geom::curves::compose::compose_chain` (LQ3(b)'s chain → one curve
  door, `crates/geom/src/curves/compose.rs`) has no caller outside
  `geom` — none in `pncad`, `pncad-py`, `sweep` or the demos — so a
  path of more than one leg is not reachable from the façade at all.
- `sweep::segment_curve`, the one public leg → curve door, has no
  `pncad-py` spelling (nothing under `crates/pncad-py/src` names it), so
  a Python caller cannot build even the one-leg path the tour builds.

`pncad-py-exposes-path-start-frame-but-no-curve-value-door.md` is the
neighbouring finding, merged below (no curve VALUE door); this one is the missing
PRODUCER of a path curve.

**Confidence**: sure for the three facts; the shape of the fix is
LQ3(a)'s, already ratified, and whether Python gets `segment_curve`
or the open-chain vocabulary directly is this program's call.

## Merged from `pncad-py-exposes-path-start-frame-but-no-curve-value-door` (2026-12-24)

`Frame.path_start_frame` retired (PR 6465), so the title of that row no longer holds. What does: Python has no curve value at all (no `eval` or `ders1`), so a script cannot place a section at a station along a spine, as the tour's `tube_place` does, and has no spelling of `RigidMotion::turned_onto`. A curve object, or one `station_frame(path, t)` door, would do.

## 2026-12-26 (DEMOS)

The open chain is built (`profile::OpenPath`), and a document sweeps along one
(`Node::Path`, `Node::Sweep`), so `skinned.rs` no longer borrows its arc from a
closed loop, and the title is changed. What is left for a kernel caller is one
door from an `OpenPath` to the curve that `sweep_geometry` and `sweep_body` take.
`compose_chain` is public, and a façade caller reaches it as
`pncad::geom::compose_chain`, so the finding above is wrong that a path of
several legs cannot be reached. But it joins `NurbsCurve3`s, so the caller takes
every leg out of the chain and converts it by `segment_curve` first. It still
has no caller outside `geom`.

## 2026-12-28 (LATHE)

The fitted sweep is gone. The kernel's door that takes a curve is `sweep_places`, which gives a loft its planes along one, and the tour's narration, which made its curve this way, sweeps a turn of `path_sweep` instead.
