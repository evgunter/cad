---
id: check-four-divides-by-a-cones-lever-with-its-foot-behind-the-apex
kind: issue
title: Check 4 certifies the image of a net that ends at a cone's apex and runs 100 ε from its nappe, since it reads the distance from the nappe's line
status: open
opened: 2026-12-24
priority: P1
cost: M
---

Found by the review of ONEROUND's nappe unit (its n-1), and settled by a
case.

`crates/geom-brep/src/pcurve_cache/projected.rs`, `net_incidence_past`
through `Meters::over_at`, reads a part's distance from a cone as `|f|` over
the other line's distance, the lever `ρ cos α + σz sin α`. That is the
distance from the nappe's generator line. It is the nappe's own only where
the foot on that line, `ρ sin α + σz cos α`, is not behind the apex, and
nothing asks that. The module docs say as much of the chart's nearest point
("wherever `σ·z ≥ 0`").

Where the lever is decided in metres there is no harm: behind the apex's
plane the distance from the line is at least the lever, so a lever past the
band means a distance past it. An image with an end on the apex decides the
lever by its sign alone (`Positivity::Sign`), and a narrow cone then lets a
part far behind the apex through.

**The case.** ε is `1e-9`, the cone at rest with its apex at the origin and
half-angle `1.5e-3` (`t` its tangent). A degree-1 net in the half-plane
`y = 0`, its start stated on the apex, knots `0, 0.1, 0.3, 1`, controls
`(x, z)`, with `h = 100 ε`:

`(0, 0)`, `(4ht, −h)`, `(6ht, 6h)`, `(10⁴ε·t, 10⁴ε)`.

It leaves the apex downward, just outside the other nappe, and turns back up
onto its own. Its second control is 100 ε from its nappe and 0.75 ε from the
nappe's line. The weights are all 1. Its image comes from
`chart_pcurve_over_ends` with `SingularEnds { start: true, end: false }`, as
the rows of `crates/geom-brep/src/pcurve_cache/apex_end_rows.rs` build
theirs. `certify_projected` passes it at `f64` and at `Interval`, the
envelope `0.902` ε. So does the same net at `h = 10 ε` and, at half-angle
0.05, at `h = 3 ε`.

**What stands in front of it.** Limb 2 at the face's locus read this net at
`0.902` ε too, and now reads it at 100 ε
(`Meters::nappe_reading`), so an edge that limb 2 reads against the cone is
refused there. Which edges reach check 4 on a cone without that reading was
not looked at.

**What would close it.** Check 4 reads the exact distance, `√(a² +
min(0, s)²)`, as limb 2 does, with the case above as its row. The part's `s`
floor is at the same two floors that the lever reads. What an image's chart
point is there has to be asked too: check 4 bounds the distance from
`N(ξ)`, the foot on the line through the apex, which stands on the OTHER
nappe where the foot is behind.

## Read 2026-12-26 (nothing run)

Of the edges that reach check 4 on a cone without limb 2 at the face's
locus: `certify.rs`'s edge certificate reads a spline carrier through
`analytic_chart_bound` (`Limb2Locus::Face`) against the surface its
description names as an analytic chart image (`ImageBound::analytic`) and,
for an `OnPair`, against both operands. So a cone that the description names
has the reading in front of it. A `Sampled` description gives none
(`ImageBound::analytic` answers `None`), and a direct call of
`certify_projected` has none. Whether a row is ever certified on a cone
face that its edge's description does not name was not traced.

In the code, the change is local to the cone arm of `Meters::over_at`,
which is handed `f`, `ρ` and one axial floor. The exact distance needs a
bound on the foot `ρ sin α + σz cos α` too, and a floor of it comes from
the same `span.rho_lo` and `axial_floor(span.z, locus)` that
`net_incidence_past` already passes.
