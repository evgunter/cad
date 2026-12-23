---
id: a-boxed-lofts-finish-reads-no-crease-beside-its-spline-walls-and-leaves-check-4-undecided
kind: issue
title: Over a box of any width a loft's finish leaves wedge_chart_span undecided beside every moved spline wall: the span's turn bound is read only off a net of points
status: closed
opened: 2026-12-22
priority: P1
cost: M
branch: boxfinish/a-boxed-loft-certifies
closed: 2026-12-23
pr: 9843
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

**A second lane split in the same finish is its own row**, fixed there: with `half = 0`, `f64` and
`Interval` part at entry 1797, `contact_crossing` against `contact_touch`. The box lane read no arm for a
crossing over a reach one rounding wide
(`a-spline-walls-crossing-arm-is-read-only-where-the-reach-is-an-exact-number-so-a-lofts-finish-parts-the-lanes`).

**What it costs once the switch is gone.** Nothing that certified before (measured on this document):
on main the same row is red already, at the loft's build
(`main-red-a-boxed-lofts-build-parts-from-its-witness-at-pcurve-iso-boundary`). What changes is
how it refuses: main's one leaf ends `flip_crossing` in 0.3 s, and here the finish's undecided
reading makes the drive bisect to its budget.

**Fix.** A chart's cells are read on its net's brackets (`geom-brep`'s `patch_bound::cells`). The
arithmetic is inclusion isotone, so the turn and the arm bound every member's. Measured on the
finish alone, at `Sym<Interval>`, the loft held on one wall as main holds it, half-widths from `6.25e-11` to `1e-2` m:
42 `wedge_chart_span` escalations before with the width boxed, 84 with the height boxed (at `6.25e-11`), none after.
`a_boxed_lofts_finish_reads_every_crease` (`crates/sweep/tests/`) holds it.

The loft does not certify yet: its build still parts from its witness, which is
`main-red-a-boxed-lofts-build-parts-from-its-witness-at-pcurve-iso-boundary`.
