---
id: the-composites-poses-read-the-rounding-reach-for-the-session-box
kind: issue
title: the ring composite's poses read the session box where the run's rounding reach R belongs
status: open
opened: 2026-12-13
priority: P2
refs: [a-conic-walks-tangent-pose-reaches-to-the-rounding-reach-handed-down-from-a-tol, 9147, 6964]
---


Filed by the composite-enclosure unit (PR 9147, F1), 2026-12-13.

The ring composite reads three sites against one length, the session
box, where the run's rounding reach `R` belongs:
- `posed` (`crates/geom-brep/src/curve_face/composite/walk.rs`)
  compares each lever with `geom_core::tolerance::SESSION_BOX_EXTENT`;
- a crossing's place lever (`root_lever` × `lever_length`), against
  which the crossing is posed steep or shallow;
- the slope verdict's lever (`slope_lever`), which reads
  `ADMISSION_FLOOR` (sixteen units of rounding at the box) as the
  derivative row's own rounding count;
- `L` itself (`lever_length`, the size of the numbers the residual is
  formed from, per coordinate). Past the box no pose reads: every
  crossing there refuses `Meter { spline_composite_posed }` at `f64`.

The re-posing paragraph of
`crates/geom-core/README.md` ("Float rounding", PR 6964) reads a
quotient's lever against the run's rounding reach
`R = box·(K−1)·ε ÷ ADMISSION_FLOOR` (about `5.1·10¹⁵·ε`: 5.1 km at
`10⁻¹²`, 5,100 km at `10⁻⁹`), which every admitted run has at least
the box of. The box is the conservative stand-in: no `Tol` reaches the
walk, so it cannot form `R`.

With `R` in the box's place:
- a crossing posed shallow at the box is steep wherever `R` exceeds its
  lever, and is placed on adjacent floats instead of by the band;
- the slope verdict is read on more pieces;
- a part whose numbers pass the box but stay within `R` is read instead
  of refused (at `10⁻⁹`, `R` is 5,100 km).

**Blocked on** ONEROUND's threading of a `Tol` (or the `R` it forms)
down to the walks, which is not yet a unit of its own: it is carried
in the WIP of the conic distance walk (branch
`oneround/conic-distance-walk-wip`, commit `0cb618697`) and by the
parked `a-conic-walks-tangent-pose-reaches-to-the-rounding-reach-handed-down-from-a-tol`.
Once that cut lands as its own unit, this row's `blocked_on` names it.
The change here is then the one comparison in `posed`, and the floor
`slope_lever` reads; nothing else in the walk reads the box.

## After PR 9181 (2026-12-14)

9181 ruled that an `f64` crossing's root says which root, not how near. So the place-lever site (`root_lever` × `lever_length`) is an interim, and it goes with `the-composites-root-pose-and-stretch-are-an-interim-the-9181-ruling-retires` rather than being given R.

`posed` and the slope verdict's `slope_lever` stay under the ruling, and still read the box where R belongs. This row is now theirs.
