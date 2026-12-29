---
id: a-ball-against-a-torus-is-bounded-by-the-rings-tightest-bend
kind: issue
title: The curvature bound of a torus toward its outside is its hole's tightest bend, so a ball resting on its outer half refuses past R − r
status: open
opened: 2026-12-24
---

Found from CANAL while the fillet's coaxial arm took torus supports.

`geom_brep::min_radius_of_curvature_toward`
(`crates/geom-brep/src/implicit.rs`) answers `R − r` for a torus toward
its outside, whatever the point it is asked at. That is the bend at the
hole's waist, the tightest anywhere. A torus bends toward its outside only
on the half facing its axis, where `ρ < R`, with radius `ρ/|cos φ|`, and
not at all on the outer half, where `ρ ≥ R`.

The fillet's headroom predicate reads the bound
(`crates/sweep/src/blend/battery.rs`, `radius_headroom`), so a ball that
rests on the outer half of a bead refuses `RadiusHeadroom` past `R − r`
though no curvature stops it. The refusal is typed and safe, and it bites
only where the tube is fat against its ring: at `R = 1`, `r = 0.9` a
fillet round the bead's outside is refused past `0.1`.

The cone's local read is not a model to copy as it stands: the ball's
foot is away from the edge's own point
(`radius-headroom-reads-a-cones-bend-at-the-edge-not-at-the-balls-foot`),
so a local torus bound has to be read at the foot, or over the stretch
from the edge to it.

## Done when

A fillet on the outer half of a bead with `R − r` below its radius
builds, and one inside the hole past its bend still refuses.
