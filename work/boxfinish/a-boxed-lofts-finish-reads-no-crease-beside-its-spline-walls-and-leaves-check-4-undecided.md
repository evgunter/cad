---
id: a-boxed-lofts-finish-reads-no-crease-beside-its-spline-walls-and-leaves-check-4-undecided
kind: issue
title: Over a box of any width a loft's finish leaves wedge_chart_span undecided beside every moved spline wall: the span's turn bound is read only off a net of points
status: dispatched
opened: 2026-12-22
priority: P1
cost: M
branch: boxfinish/a-boxed-loft-certifies
---

Found by the switch's deletion (`delete-the-box-scalar-sweep-leaf-switch`), measured on
`boxfinish/delete-sweep-leaf-switch` at `9b416b0b89` (main `070c2daef1` merged in), default ε.

**The document.** `m10_4_stackup_interval::a_loft_section_seed_rides_the_section_to_the_measure`:
a square section `w × 1` m, lofted 1 m straight up to its copy, `w = 2 ± half`. Four flat walls,
every edge a right angle.

**Measured.**
- At `Sym<Interval>` the loft's node carries `wedge_chart_span` escalations at every width tried,
  from `half = 1e-300` to `1e-9` m: 42 over the analyzed box, 24 where the box is given directly.
  Each one's margin is `Invalid`: no number was read. At `half = 0` there is none, and the node
  logs 3,499 decisions, as many as `f64`.
- So no leaf certifies at any depth. The drive spends its whole budget: 256 leaves, 256 refused
  `Undecided`, 834 s on a 4-core container (672 s on a hosted runner before the merge).

**The site (read, not traced through a debugger).** `WedgeWalk::covers` (`geom-brep/src/edge_wedge.rs`)
carries a crease's sign between stations by how far the faces' normals turn, `WedgeWalk::face_turn`.
A spline face's turn is `NurbsLane::window_normal_turn`, whose lane wrapper
(`FittedLane::certified_window_normal_turn`, `geom-brep/src/certify.rs`) reads the net through
`certified_points`: one number a control coordinate, NaN for one that has width. The bound then
answers `None`, and the walk reports the span unread. Halving the span or the box cannot help.

**A second lane split in the same finish.** With `half = 0`, `f64` and `Interval` log the same number
of decisions and part at entry 1797: `contact_crossing` at `f64` against `contact_touch` at
`Interval`, 12 of 20 edges. `contact::record` logs the touch's margin for a piece it left
undecided, so the net's cover decides these creases at `f64` and not at `Interval`, even at a point.

**What it costs once the switch is gone.** Nothing that certified before (measured on this document):
on main the same row is red already, at the loft's build
(`main-red-a-boxed-lofts-build-parts-from-its-witness-at-pcurve-iso-boundary`). What changes is
how it refuses: main's one leaf ends `flip_crossing` in 0.3 s, and here the finish's undecided
reading makes the drive bisect to its budget.

**Fix, not designed:** bound a moving net's normal turn over its box (the cells' quotients read on
the coordinates' brackets), and have the contact reader's cover decide a flat pair at `Interval`.
