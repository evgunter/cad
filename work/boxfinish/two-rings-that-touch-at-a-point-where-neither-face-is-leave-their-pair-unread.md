---
id: two-rings-that-touch-at-a-point-where-neither-face-is-leave-their-pair-unread
kind: issue
title: Two rings, or a ring and a cone, whose carriers touch at one point where neither face is, leave their pair unread
status: open
opened: 2026-12-27
priority: P3
cost: M
---


The glue door asks of two tori, or a torus and a cone, of two axes whether they
are tangent at all (`geom_brep::tangent_nowhere`). A critical gap that closes says
that they touch, and not along what, so the pair stays unread and a witness that
holds it refuses the drive.

**The document**: a hub of radius 1 on a disc, with a rounding of radius 0.5
between them; less a pin of radius 0.2 whose top is rounded by 0.05 at height
0.3, its axis `1.35 + sqrt(0.45² - 0.25²)` from the hub's, so that the two whole
tori touch at a point beyond both faces. The cut builds at `f64`.

**What it costs: nothing yet.** With the disc's thickness free over ±1e-3 it
certifies nothing without the drive's open-question rule either (0 of 4 leaves):
over a leaf the section door refuses the two torus faces, which may meet along a
closed curve that crosses no edge. So does the same cut with nothing free in it.

**A way to answer** (not worked out): the pair's section reading knows the point
where the two touch. A touch there is along no curve if the two second fundamental
forms differ by more than the band in every tangent direction.

**Done when** the pair is answered, which gains a certificate only once the section
door reads such a pair over a box.
