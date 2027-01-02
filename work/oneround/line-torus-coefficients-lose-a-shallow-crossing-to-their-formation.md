---
id: line-torus-coefficients-lose-a-shallow-crossing-to-their-formation
kind: issue
title: line_torus_roots forms p, q̂ and s with cancellation at a large torus, and the ladder certifies Miss on a shallow in-band crossing the formation lost
status: closed
opened: 2026-11-25
priority: P0
cost: H
refs: [ray-torus-count-certifies-on-an-uncharged-discriminant, the-half-angle-ladder-certifies-in-band-configurations]
branch: oneround/torus-root-count
closed: 2027-01-02
pr: 12486
---



Split out of `ray-torus-count-certifies-on-an-uncharged-discriminant`
(its rows 4–5), which closed rung 1's half: `depressed_quartic_roots`
(`crates/geom-brep/src/quartic.rs`) now reads `Δ` and `D` exactly on the
`f64` coefficients (`geom_core::Real::quartic_sign_algebra`), so the
count it certifies is the coefficients' own. What remains is that the
coefficients are not the ray's.

## What

`line_torus_roots` (`crates/geom-brep/src/curve_face/line_quadric.rs`)
forms `m = |u|²`, `M = m + R² − r²`, `p = 2M − 4R²(1 − e²)` and
`s = M² − 4R²(m − n²)` by subtracting terms of size `R²` and `R⁴` whose
difference, near a tangency, is orders smaller. At `R = 1e6` the
formation's rounding moves the quartic's real roots by more than a
shallow crossing's depth, so a ray that crosses the tube by a few
nanometres can have coefficients with no real roots, exactly — and the
ladder certifies `Miss` on them, correctly for those coefficients.

Measured on the inside lane's near-tangent probe (rays aimed `depth`
inside or outside the tube at a random tangent point, band
`(1e-9, 1e-8)`, 50k rays at `(R, r) = (1e6, 1e4)` with `|depth|` from
1e-5 to 1e-10 m, after the rung-1 fix): of rays aimed 1e-9 to 1e-8 m
inside the tube, 10.5% are certified `Miss`; at 1e-10 to 1e-9 m, 22%;
of 2126 inside rays certified `Miss`, the deepest is aimed 1.05e-8 m
in, at the band's threshold. So these are in-band configurations
certified (the trilean violation
`the-half-angle-ladder-certifies-in-band-configurations` describes),
not wrong answers outside the band. Before the rung-1 fix the same
probe had 11 inside rays certified `Miss` past 1e-8 m, the deepest
6.4e-7 m. The review of PR 4607 saw the in-band kind at `(3e4, 300)`
too: 27 rays at depth 3.1e-11 to 3.3e-10 m.

## What was tried

Charging rounding instead, which `[simple.conditioned]` rules out
(`docs/DESIGN.md`: nothing charges, pads or estimates float rounding;
a formula that loses digits is re-posed). Measured before that was
seen: `p`, `q̂`, `s` formed as `geom_core::Rounded` from the ray's
inputs, their bounds carried into `Δ` and `D` by first-order
propagation, made 73% of rays aimed 1e-7 m inside the tube read
uncertain at `(1e6, 1e4)`. That is because the bound sums
`|∂Δ/∂s|·err(s)` and the other partials, each orders above the
cancelled `Δ` they combine into.

## What would close it

A re-posed formation: form the coefficients about the ray's point
nearest the tube's core circle (or about the tangent point the ray
approaches), so that `M` and `m − n²` are read from small quantities
and do not cancel, or form them as exact expansions of the stored ray
and torus. The
`R ≤ 1e3` rows show no loss, so the measure of success is the large-`R`
in-band `Miss` share without the uncertain share growing at depth.

## 2026-12-11: untouched by `oneround/line-foot`

That unit reads the wall's, the sphere's and the cone's quadratics from
the line's datum. It tried the torus's `u` the same way (the datum less
the centre, the datum at one point of its value) and kept the formation
as it was: the move is rounding-level, the cancellation this row names
(`M = m + R² − r²` and `m − n²` at `R²` and `R⁴`) is untouched by it, and
it moved `sweep`'s `bool3_torus_doors::a_boolean_on_a_torus_decides_no_ring`
onto a reading of the ring. The row stands as filed.

## 2027-01-02: a wrong answer, past the band

Moved here from INSIDE and raised to P0. The misses are not only in band. On
lines aimed 0.9 to 30 `Kε` inside the tube beside a random tangent point, at the
least ε (1.37e-12) and `R` = 300 m, `line_torus_roots` certifies `Miss` on 2,135
of 40,000 at R/r 1e3 to 1e5, on 3,788 at 1e5 to 1e7 and on 20 at 10 to 1e3. At
1e-9, and on rings of 1.5 m and 10 mm, it did so on none. Most other such lines
are refused, since the quartic's band at a repeated root is as wide as
`√(Kε·(R + r))`: 85 in 100 at R/r 1e3 to 1e5.

`oneround/torus-root-place` reads each crossing's place on the line's own
distance to the tube, and takes the count from the quartic still.

## Closed 2027-01-02

A line's crossings of a torus are now read on the line's own distance to the
tube (`crates/geom-brep/src/curve_face/torus_turns.rs`): the places where it
turns, three at most, and the side of the tube at each, a decided length. No
quartic is formed.
No coefficient is left to lose a crossing. The lines of this row's second table
that were counted a miss are each answered by both crossings.

On a body the lost pair had already stopped telling: from PR 11880 `topo` counted
a ray's crossings again at the turns, and refused where the quartic said
otherwise. That second count is gone, and
`a_point_in_a_ring_cavity_by_a_face_reads_outside` (`sweep`) holds the answer.
