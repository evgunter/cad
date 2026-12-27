---
id: the-solids-separation-keeps-the-sweeps-pad-on-a-cone-and-three-other-kinds
kind: issue
title: The solids' separation still allows a cone, a spindle, a spheroid and a net the sweep's whole pad
status: open
priority: P3
cost: M
refs: [11431]
opened: 2026-12-26
---

`docs/DESIGN.md` `[verdicts.apart]` has a test of whether two things are apart
take off only the error that it names and derives. `topo::SolidSeparation` does
so for a pair of faces on a plane, a cylinder, a sphere or a torus: 2ε a face,
argued at `crates/topo/src/census/face_pair.rs`, `face_own_error`. A pair with a
face of any other kind is read with the sweep's pad, `Kε + 2ε` a face, for both
faces. What is owed for each:

- **A cone.** The argument holds a face's region by the rulings between the feet
  of its boundary. Near the apex a cone's rulings end, and whether the apex is in
  the face is read by `cone_hull_may_miss_apex` off a loop's turn about the axis.
  A boundary that passes within 2ε of the apex can have its feet wind otherwise
  than its images do, and that is not argued. The two lines a cone proposes are
  also read off a distance from the axis and a height together
  (`depth_gap.rs`, `least_on`), so an error in each may add.
- **A mixed pair.** Each face's error bounds a length read of that face alone, so
  a cone's pad beside another face's 2ε should do. The cone's two lines read the
  other face by both lengths, which is what is left to argue.
- **A spindle.** Its sheet ends at two apexes, as a cone's does.
- **A spheroid and a spline net.** Their covers are the whole carrier and the
  control net, which hold the feet. The strip is likely within 2ε as on a sphere,
  and no one has written it out.
- **An elliptic cylinder.** Each point of its region is on a ruling between two
  feet, as on a round one, and no one has written it out.
- **A fit** (`Surface::Approx`). It stands up to ε off what it describes
  (`crates/geom-brep/README.md`, O3), so its face's error is one ε more than a
  net's.

The split's gate and its finish read the same error
(`crates/topo/src/splitting/classify.rs`, `face_error`), and keep the sweep's pad
for a spindle, a spheroid, a fit and a net.

The planes' own reading (`census/in_plane.rs`) keeps the sweep's pad too: its
argument needs each pad to be wider than 2ε.

**A reader that keeps the sweep's boxes, and why.** `SolidSeparation` holds two
boxes a face: its own, which certifies, and the sweep's. The second is for the
cut. `SolidPairs::within` (`boolean/solid_pairs.rs`) asks whether what two
solids and a `reach` (the target's hull, `Separation::hull`, in
`boolean/nary.rs`) share is thicker than what padding alone makes, `sheet`, which
is twice `sweep_pad` and a band's zero. All three boxes must carry that pad. A
narrower box against the same `sheet` would read an overlap up to the difference
as a sheet of no thickness. It is no test of whether two things are apart by a
distance less an error, so it asks for no derived error; what it needs is one pad
stated once for the box and the sheet.

**Done** when each kind has its own error at that site, and `within`'s boxes and
its `sheet` read one pad.
