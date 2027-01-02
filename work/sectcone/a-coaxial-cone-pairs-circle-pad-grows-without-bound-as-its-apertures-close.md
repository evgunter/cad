---
id: a-coaxial-cone-pairs-circle-pad-grows-without-bound-as-its-apertures-close
kind: issue
title: a coaxial cone pair's circle pad grows without bound as its apertures close, so a far circle past the region stays listed
status: open
opened: 2026-12-28
priority: P3
cost: E
---

Filed by `sectcone/coaxial-cones-circle` (PR 12016's open question 1, its
review's style note).

A coaxial cone pair's circle is left out of the listing where its plane is
shown clear of the region's window along the axis by the pad
`(3/2)·ε / sin θ` (`crates/geom-brep/src/pair_section/cones.rs:1060`; the
argument is `coaxial_cone_circles`'s doc), `θ` the angle the two meridians
cross at that circle, or where its own ball is shown clear of the region. The
far circle's `θ` is `α₁ − α₂`, so as the two apertures close on the parallel
door's band (`ConeDecision::ApertureEquality`) the window's pad grows without
bound, and a far circle well past the region stays listed.

The ball's test carries no pad at all (`cones.rs:1068`, as the coaxial wall's
in `ConeRuledPose::coaxial_wall`): the counterpart of a circle whose ball the
region just misses may stand up to that same pad off it, inside the region.
Padding it would widen the ball by a computed number, which
`scripts/gates/lever-doors.sh` counts (`ExtentBall::of_cover_within`); the
padded reading needs its own door.

That errs on the listing's side: the circle is on both cones, and
`SectionChoice`'s contract is that one is left out only where it is shown clear
(`crates/geom-brep/src/pair_section.rs`, `SectionChoice`'s doc). But a piece cut
by a small region near a slender pair of near apertures may then hold an edge
whose circle stands far outside it, as the coaxial wall's far-nappe circle once
did (`ConeRuledPose::coaxial_wall`'s doc).

Open: whether the window's pad should be capped (by the region's own reach, or by a
reading of how far the far circle's counterpart can stand off its plane when
`θ` is in the band of zero), or whether such a pose should read the far circle
as the sweep would, cut by the region.
