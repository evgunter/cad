---
id: an-ellipse-arc-whose-ratio-moves-by-a-tenth-reads-its-straightness-as-no-number
kind: issue
title: An ellipse arc whose ratio moves by a tenth is refused in one leaf, its straightness read as no number
status: open
opened: 2026-12-27
priority: P2
cost: M
---

**The document.** One loop of two half ellipses that share their corners `(1, 0)` and `(-1, 0)`: one about
`(0, -0.5)`, its ratio 0.6, and one about `(0, 0.5)`, its ratio `0.6 + s`, each drawn by `EllipseTo`.

Driven over `s` within 0.1, ε 1e-9, on `ovoid/seg-differential` 5016b6549a with what a clear pair left open
superseded:

| leaves allowed | result |
|---|---|
| 1 | refused in 36 ms on `profile::Gate::SegmentStraightness` of the second arc, its margin no number (`MarginDiag(Invalid)`) |
| 8 | 8 leaves, all certified, after 7 splits, in 101 s |

At ±1e-3 it is one leaf. Every member of the box is a plain arc, far from straight, so the leaf
could be one.

**Where it is read.** `off_chord` (`crates/profile/src/seg.rs`), under `classify_ellipse`: the arc's distance off
its chord, from `ellipse.phase_at(a)`, `phase_from` and the sine of a quarter of its sweep.

**Not known:** which of those is no number over the box, and whether the arc's sweep is already
none when it is built. A half ellipse on its chord, its ratio moving by as much, is one
leaf, so it is not the ratio alone. It is not known either whether main reads it the same: there
the drive has no leaf of this sketch certified at ±1e-3.

**Done when** the sketch's second arc has a straightness that is a number over ±0.1.
