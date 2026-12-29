---
id: an-arc-sketch-and-a-block-part-at-every-width-where-a-corner-meets-a-face
kind: issue
title: An arc sketch with a block parts from its nominal at every width: the nominal reads SpanRead::On where the leaf reads OverlapRead::CornerMeets
status: open
opened: 2026-12-27
priority: P2
cost: M
---

Found by the review of PR 11227 (2026-12-27), with the harness on `review/a-wider-ring-in-the-ladder`
(d0e871d13a1, never merge), `crates/editor-core/tests/rv_probe.rs`, the row `rv_draws`.

## What is so

One draw of 250 (kind 2, seed 1, draw 20: a sketch with an arc, extruded, with a block) ends in `Parted` at every
width down to ±1e-12. At its choice 2696 the nominal reads `SpanRead::On` and the leaf
`OverlapRead::CornerMeets`.

It shows only with the drive's ring attempt. Without it the leaf is refused before that place, at every width
too, so no certificate is lost. The review shut each of the three readers that act on a proof in turn
(`one_curve`, the envelope's cap, `Recorded`), and the draw parted as before. The cause is not known.

To run it: `RV_KIND=2 RV_SEED=1 RV_N=21 RV_ONLY=20`, with `RV_HALF` for the width.

**Done** when the two runs take one road there, or the reading that sends them apart is named and said open.
