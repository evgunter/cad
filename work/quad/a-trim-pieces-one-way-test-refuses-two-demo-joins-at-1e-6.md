---
id: a-trim-pieces-one-way-test-refuses-two-demo-joins-at-1e-6
kind: issue
title: At ε 1e-6 a trim piece's one-way test lands in band on a length the lane's own cut made short, so the teapot's spout and whole-pot unions refuse and the lily's joined leaf has no volume
status: dispatched
opened: 2026-12-22
priority: P0
cost: M
branch: sectarms/trim-piece-degree-pad
refs: [a-trimmed-face-windowed-at-a-round-recomputes-its-area-at-that-round, trim-piece-monotone-span-fold-drops-a-refused-window, main-red-the-rational-arms-reference-row-escalates-an-end-at-1e-6, curved-demo-joins-build]
---

Filed by `sectarms/demo-joins-remeasure`, which measured the curved demo
joins on main `cef6ddf28e` and found this stop named by no row.

## What

`props::quad::trimmed` `piece_monotone`
(`crates/geom-brep/src/props/quad/trimmed.rs`) decides that a trim piece
runs one way along its chord by an ε-banded test on a length: the least
advance of the piece's control points, in metres. The round's uniform
cuts (`bezier_blocks`) set that length, so a cut that falls just past one
of the image's knots leaves a sliver whose advance is short however
straight the image is. At ε 1e-6 the length lands in the band
`(1e-6, 1e-5)`, and the escalation ends the face's reading at its first
round (`trim_cells`), whatever resolution was asked.

## Measured (main `cef6ddf28e`, ε 1e-6, `ci-tour` profile)

Each is `Escalated { predicate: "props_trim_piece_monotone", check:
Inventory }`:

- **teapot wall 3** (vessel ∪ spout), at the union's result gate:
  `ResultInvalid { NotFinished { [VolumeUncomputable { Face { 22v1, .. } }] } }`,
  margin 4.77e-6;
- **teapot wall 4** (vessel ∪ spout ∪ handle): the same finding, face and
  margin;
- **lily wall 8** (stem ∪ long leaf): the union builds, passes its result
  gate and meshes closed. `mass_properties` of it refuses on face 3v3,
  margin 3.38e-6, at the tour's 1.024e-6 m and at 3e-4, 1e-4 and 3e-5 m
  alike.

At ε 1e-9 all three build, and the lily's volume is measured.

## Decided

Ev, `[ev]` PR 9765 (2026-12-22): measure. The banded predicate is retired
for an exact sign test, and a piece that test cannot certify has its bound
multiplied by ⌈p/2⌉ and is never refused for its shape
(`docs/predicate-dimension-audit.md`, the `piece_monotone` row). PR 9775 is
the build's first part and `sectarms/trim-piece-degree-pad` its second.

## Done when

The teapot's walls 3 and 4 build at ε 1e-6 (`teapot::wall_probes`), and
lily wall 8's volume holds its mesh's there. `lily::wall8_measures` pins
this refusal at 1e-6 and panics when it goes. Its arm for 1e-6, the row's
id in `walls::CURVED_JOIN_STOPS` and in `work/splice/curved-demo-joins-build.md`'s
`blocked_on` all go with it.
