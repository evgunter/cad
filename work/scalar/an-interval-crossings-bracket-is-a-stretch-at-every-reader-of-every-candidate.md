---
id: an-interval-crossings-bracket-is-a-stretch-at-every-reader-of-every-candidate
kind: issue
title: At Interval a ring composite's bracket is a stretch to every reader of every candidate, however far from any bound
status: open
opened: 2026-12-13
priority: P2
parent: a-crossing-parameters-check-bounds-across-the-face-and-its-readers-decide-along-the-edge
---


Found by the unit that reads a leg's section side at every candidate (`work/scalar/a-legs-section-side-of-a-searched-crossing-is-read-at-the-candidate-alone.md`), 2026-12-13. MEASURED on its rows (`crates/geom-brep/src/curve_pair/section_side_rows.rs`).

`Place::decide_each` (`crates/geom-brep/src/curve_face/cross.rs`, with `every_scalar`) reads a ring composite's bracket at each of its scalars where a few cover it, and answers `Each::Stretch` otherwise. At `Interval` the composite's bracket is two point enclosures whose ends the scalar orders, a few ulps apart: on the unit's straight spline edges, `(0.34999999999999987, 0.3500000000000001)` on `[0, 1]` and two adjacent scalars `(1000000000.3499999, 1000000000.35)` on `[10⁹, 10⁹ + 1]`. Every one of them came back `Each::Stretch`: by reading `every_scalar`, the halving's middle `(lo + hi) / 2` is an enclosure of a sum that rounds outward, which neither end orders, and a gap left uncovered is a stretch (or the count passes `EACH_SCALARS`).

So at `Interval` a reader of every candidate refuses every composite crossing whose bracket ends are apart, however far the crossing stands from any bound it reads against: the unit's rows refuse a crossing `3·10⁻⁷` (300 zero bands) clear of a cylinder generator's axis, which `f64` and `Dual64` keep. Two readers do so today: `OnSurface::meet`'s section side (`MeetRefusal::Reach`, which `crates/topo/src/region.rs` `landings` reads as the ring composite's limit and blocks the path on the edge), and `joined_on_face` in `crates/topo/src/boolean/face_reading.rs` where the boundary may reach the run.

What it needs is a design answer, not a patch at a reader: an enclosure scalar can read the whole bracket at once (one enclosure from its lower end's `lo` to its upper end's `hi`, read as one scalar, answers for every parameter between them), which `decide_each` could hand as `Each::One` at an enclosure. Whether that is DL5.2's "decides for every candidate" at `Interval` is the question; it is `cross.rs`'s, in splice's territory, and PR 9147's door.

*2026-12-14, narrowed.* `OnSurface::meet`'s section side no longer reads `Place::decide_each`: it decides each section margin at the candidate's point with the crossing's reach as its allowance (`geom_core::solved::decide_reaching_signed`), and the reach at `Interval` is the edge's length over a bracket a few ulps long. So an `Interval` composite crossing is read on a path again: `3e-7` on a generator's half kept sided, on the mirror half dropped, within the zero band of the axis kept unsided (`crates/geom-brep/src/curve_pair/section_side_rows.rs`, `an_interval_crossing_is_read_by_its_reach`; work/scalar/a-kept-crossings-place-along-a-leg-is-read-at-the-candidate-alone.md). What this row still covers is the one reader left on `decide_each`: `joined_on_face` in `crates/topo/src/boolean/face_reading.rs`, which walks a run at each scalar and is no distance, so the reach does not serve it.
