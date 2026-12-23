---
id: a-cut-against-a-leaned-wall-refuses-over-a-box-on-which-side-a-sector-enters
kind: issue
title: A cut that moves with a parameter, across a wall leaned to the frame's axes, refuses over any box on enters_material, a margin that is zero at every member
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Found measuring where a section edge takes its line
(`a-section-edge-takes-the-line-its-planes-determine`), on a scratch tree
with the box-scalar leaf switch deleted, and the same on main at
`d0c5a7c27`: the same decision and the same margins, at one leaf and at
eight. So the deletion loses nothing by it.

**What it does.** The corpus's tilted cut
(`a_tilted_cut_is_read_through_the_door_interval::tilted_cut`), its stock a
prism whose one wall is leaned instead of square, driven at `± 1e-4` and
`± 1e-6` on the cut's height in one leaf. The subtraction refuses with
`Escalated`, decision `Coincidence(SectorSide)`, predicate
`enters_material`, on a margin centred on zero and as wide as the box
(`± 1.4e-5` with the wall at a sine of 0.9 to the cut, `± 4.9e-7` at 0.01,
`± 7.3e-8` at 0.25 on the narrower box). It is the same at each lean from
0.9 to 0.01, and before any section edge is minted.

**The square stock** passes that decision on both trees. At `± 1e-4` it
certifies in one leaf on a scratch tree with the deletion, PR 10113 and its
readers, with the section edges on chords or not. On main it is refused at
one leaf and at eight on another decision, `curve_face_near_surface`, 200
times undecided: SPLICE's
`main-red-a-near-surface-search-leaves-its-probes-on-the-log-so-the-tilted-cut-certifies-nothing`.

**What it looks like.** A margin zero at every member that the expressions
do not prove so, the leaned wall's normal carrying a square root. Read off
the numbers, not traced.

The document is `leaned_wall` in `crates/editor-core/tests/zz_sweep.rs` on
`boxfinish/probe-section-line-final` (never merge).
