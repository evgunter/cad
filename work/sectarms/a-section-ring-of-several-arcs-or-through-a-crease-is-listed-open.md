---
id: a-section-ring-of-several-arcs-or-through-a-crease-is-listed-open
kind: issue
title: The split does not read the joints of a section that is several arcs at a closed spline wall's seam, or an arc no smooth loop fits
status: open
opened: 2026-12-26
priority: P2
---

## What

A plane's section that goes once round a closed spline wall, smoothly, is a
loop where it is made (`crates/geom-brep/src/ssi/ends.rs`, `Ends::rings`).
Every other section that meets the seam is listed as arcs with two ends there
(`BranchEnd::Rim`), and the listing says which ends are one point
(`SectionJoint`). The Boolean reads those joints. The split does not
(`crates/topo/src/splitting/wall_runs.rs`): it pairs crossings along one
component, and refuses, typed, where a run goes on through a joint
(`WallSectionFault::Unpaired`). That leaves it three cases:

- **A closed curve that crosses the seam more than once**, or a section that
  runs off the wall on both sides of it. A steep plane that cuts a disc out of
  the wall across its seam is the ordinary case: two arcs that meet twice at
  the seam.
- **A wall creased at its seam**, where no joint is listed either
  (`Unjoined::Bend`). Such a wall usually has an edge there, but two faces may
  leave the seam inside one.
- **A ring whose smooth fit runs out of a cap.** At ε 1.37e-12 the plane
  `z = 0.4 − 0.17x + 0.23y` on the straight 16-sided wall, its faces parted at
  0.2 and 0.7, spends the 24 `image_rounds` of the fitted loop's image, so the
  section is the arc, and the split refuses `Unpaired`. The plane mirrored in
  `x`, which the tests hold, builds at that ε. The cap is the one of
  `work/pcert/a-wall-that-gapes-by-a-few-eps-at-the-least-eps-runs-out-of-image-rounds.md`.

A partner that is itself a spline has no joint listed at all, which is
`work/sectarms/a-section-of-two-spline-walls-lists-no-joint-at-a-seam.md`.

## Done when

The split pairs a run through a joint, and a steep plane across the seam cuts
a wall, with its volume against a second path.
