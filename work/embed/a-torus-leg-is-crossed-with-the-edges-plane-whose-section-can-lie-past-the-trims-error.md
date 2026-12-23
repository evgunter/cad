---
id: a-torus-leg-is-crossed-with-the-edges-plane-whose-section-can-lie-past-the-trims-error
kind: issue
title: A torus face's region crosses a leg with a spiric edge's plane, whose section of the torus can lie many times the trim's error from the edge, and a cell is placed on the wrong side
status: open
opened: 2026-12-23
priority: P1
cost: M
---

**A silent wrong verdict.** Placement clears a stop past the trim's error,
which is how far the edge's *carrier* may lie from the face's
(`StopError`, `crates/topo/src/cell_region.rs`). On a torus the face's
region (`crates/topo/src/torus_region.rs`, `region::landings`) reads some
crossings of a leg not with the edge but with the edge's **plane**:
`geom_brep::curve_pair::on_surface::direction` answers `Read::LegOverEdge`
for any leg against a spiric edge, and for a parallel against a circle or
an ellipse. So the trim read there is that plane's section of the torus.
An edge `d` off the torus stands about `d / sin θ` from that section, `θ`
the angle between the plane and the torus, and a cell between the two is
placed on the wrong side of the edge.

**Measured** (`f64`, ε 1e-9, the branch of PR 9992 with main merged in; a
probe, not committed). The torus of radii 3 and 1; a patch bounded by the
spiric arc `v ∈ [π − 0.3, π + 0.3]` in the plane `x = offset`, the two
parallels at its ends out to azimuth `π/2 + 0.3`, and the meridian there;
the arc described as the torus's and the plane's intersection. Then the
face's tube radius is moved by `±0.9ε`
(`set_face_surface_unvouched_for_tests`), so the arc lies `0.9ε` off its
face, as tier 3 allows. Every stop's error reads `ε`. Cells `2e-4 ε`
across at `v = π + 0.01`, on both sides of the arc and on both its faces,
the distance from the arc in brackets:

| offset | face not moved | farthest cell on the wrong side | nearest past it that is right |
|---|---|---|---|
| 1.0 | right | none (1.7ε, the nearest asked) | |
| 1.9 | right | 2.2ε | 3.1ε |
| 1.98 | right | 6.1ε | 8.0ε |
| 1.995 | right | 11.9ε | 19.8ε |

At offset 1.995 that is past the band (10ε) too, so **reading the stop at
the band does not cure it**.

**Who meets it.** An edge that far off its torus: an edge built exactly is
at rounding, where the section is too. On main of the same day the same body
has no wrong cell: its parallels and meridian are scaffold edges, whose stops
read the band there, and that puts the whole face at the band. PR 9992 gives
those edges ε, and the wrong cells show. A face whose every edge holds a
certificate should show them on main too, since PR 9890 reads such an edge at
ε against a face it is no fact about (the spiric's own stop reads ε on main)
and the door is the same: by reading, not run. Not tried: a parallel against
a Villarceau circle, whose plane is tangent to the torus at two points and
which the same table reads across it; any body a door builds.

**A lead.** The root is a point of the torus and not of the edge. Its place
against the edge's own carrier says how far apart the two are there, and a
path whose crossing stands farther from the edge than the query's own
clearance of the trim can graze, as a tie does. The direction table itself
is ratified (PR 7301), and changing it is Ev's.
