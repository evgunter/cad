---
id: a-sphere-cut-and-a-ring-paths-floor-still-restate-a-conic-off-its-frame
kind: issue
title: SphereCutIn's circle and ConicArc::distance_floor still restate a conic off its frame
status: open
opened: 2026-12-13
priority: P2
cost: M
parent: a-conic-made-from-a-conic-is-rebuilt-from-its-centre-and-frame
---



Left by `conic/maps` (the maps unit), which moved `Rim`, `MeetSegment::Arc`
and the blend's `RimCarrier` onto the `Circle` they hold. Two records
in the row's census still restate a conic off its frame, found by
reading:

- **`CutSection::Circle`** (`crates/topo/src/boolean/ops.rs`, the
  `SphereCutIn` record; PR 7523 names it among the records that hold
  the `Circle` itself). `sphere_pair_cut` copies the section circle's
  centre, axis, seam and radius into `foot`, `normal`, `u_ref`, `rho`;
  `plane_circle_cut_in` fills the same fields from a plane and
  `sphere_plane_circle` and is no conic at all. Holding the circle
  moves the centre reads into the four readers (`circle_meridian`,
  `meridian_chord`, the blocking gather in
  `crates/topo/src/boolean/ops/interior_cuts.rs`), which read the foot
  as a datum: it waits on, or goes with, the circle's datum reads
  (`a-circles-centre-is-read-as-a-datum-under-the-conic-gate`).
- **`ConicArc::distance_floor`** (`crates/topo/src/ring_path.rs`)
  builds the circle of radius `b` on the conic's `frame()` and bounds
  the conic's distance by its distance less `|a − b|`. On an ellipse
  held on its arc that circle stands at the derived centre, a rounding
  of the semi-axis off the one the evaluator's points are summed from,
  and the floor does not charge it. Whether a `ConicArc` ever holds an
  arc-held ellipse was not established: `plane_cone_section`'s
  `TiltedEllipse` is the one production mint of one.
- **`piece_along`'s ellipse arm** (`crates/sweep/src/blend/surgery.rs`)
  reads the arc's extent along `u` off the unit circle
  `Circle::new(e.frame(), 1)`, which on an arc-held ellipse stands at
  the derived centre. `Conic::extent_along` answers it from the stored
  point, but spelled in the arm it raises `scripts/gates/cover-kind-match.sh`'s
  count for the file (6 → 7): the counter does not see today's
  multi-line arm, which reads the same region. Moved, it goes through
  a cover read or a marked reader, as that gate's rule says; the
  circle arm's `arc_along` is a hand-argued interval selection (DL5)
  that `extent_along` does not restate.
- **`rim_trim_circles`** (`crates/sweep/src/blend/junction.rs`)
  reduces a coaxial rim blend's two trimline circles to `(centre, Size)`
  pairs. `scaled` then builds each replacing arc as the rim's circle
  `centred_at` that centre, `concentric` at that radius, so the arc
  keeps the rim's seam and parameter window. Carrying the trim circles
  is not the fix on its own: they are minted on the band's frames
  (`blend/arms.rs`, `TrimShape::Circle`), not on the rim's. The arc
  wants the rim circle's axis and seam at the trim circle's centre and
  radius, which is a translation by the difference of two centres or a
  `centred_at`. Which of those is a map, and whether the trim records
  should carry the rim's frame instead, is this item's question. It is
  the last caller of `centred_at` in sweep that comes from a conic.

Not conics made from conics, and left as datum reads: `end_face::of`
(`centred_at` the origin, a translation that keeps the placement, and
the production caller `centred_at` has besides `pcurve_cache::anchored`);
step-import's `Conic::of`, `arc_on_circle`, `printed_on` and
`circle_column_match`, whose conics are minted at their centres from
the file's placements.

**2026-12-24 (tracker clean-up):** the `ConicArc::distance_floor` bullet goes with `work/boxes/ring-paths-conic-arc-floor-is-a-second-spelling-of-the-covers-near.md`, which replaces that reading with the cover's. The other three are this row's.
