---
id: a-carrier-near-a-pole-spends-the-sector-refinement-and-reads-as-meeting-it
kind: issue
title: A carrier that passes a pole within a millionth of its length spends the sector refinement, and the refusal says that it meets the pole
status: open
opened: 2026-12-25
priority: P2
cost: M
refs: [a-reached-cap-has-no-typed-refusal-of-its-own]
---

`refine` (`crates/geom-brep/src/pcurve_cache/projected.rs`) halves a piece
of a projected image until its hull lies in one `atan2` sector, and stops
at `MAX_REFINE`, 20 halvings: a piece `2⁻²⁰` of its span. A carrier that
clears a pole, a cone's axis or a torus's core by less than about that
length can have a last piece whose hull meets the set where the carrier
does not.

**The words at the cap say that it does.** The refusal is `SectorRefused`,
at a build `LaneGap::Pose`: "its radial hull reaches the chart's axis (a
sphere's pole, the cone's apex) or leaves the half-plane of its branch",
with the recourse to split the edge at the pole. That the carrier runs into
the singular set was not shown. It is a cap reached.

**Measured** (2026-12-25, `chart_pcurve_over` at `f64`): great-circle arcs
of 1.77 rad on the unit sphere, by their least distance from the axis.

| ε | clearance | along a frame axis | on a diagonal |
|---|---|---|---|
| 1e-6 | 3e-6 (in band) | escalates | `Pose`, `Azimuth` |
| 1e-6 | 2e-5, 1e-4, 1e-2 | an image | an image |
| 1e-9 | 3e-9 (in band) | escalates | `Pose`, `Azimuth` |
| 1e-9 | 2e-8, 1e-7 | an image | `Pose`, `Azimuth` |
| 1e-9 | 1e-5 | an image | an image |
| 1e-12 | 2e-11, 1e-10, 1e-8 | an image | `Pose`, `Azimuth` |

A tighter ε does not help, since the cap is a share of the span.

**`LEVER_DEPTH` is a cap of the same kind**: `line_off_cone_sup` halves a
line's part on a cone 24 times, and reads one whose lever is still spread
as reaching the apex (`SectorChannel::Lever`). No case was built: rulings
from half of ε to `1e4` ε off the apex are read as `Harmonic` images and
certify, so they do not meet that walk.

A deeper cap halves only the pieces near the singular set, about one more
halving for each factor of two in clearance. What the certificate then does
with so short a piece so near a pole is not measured.

Done when a carrier that clears the singular set past the band has an
image, or is refused as a cap reached, in words that do not say that it
meets the set.
