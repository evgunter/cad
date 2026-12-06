---
id: the-conic-torus-harmonics-charge-their-rounding-at-the-centres-association
kind: issue
title: A conic's harmonics against a torus are formed about the torus's centre, so their rounding charge on a thin torus is about u·R²/r metres
status: open
opened: 2026-12-06
priority: P3
cost: M
refs: [the-torus-composite-bounds-a-thin-torus-far-above-its-carriers-rounding]
---

Found by SHELL's `the-torus-composite-bounds-a-thin-torus-far-above-its-carriers-rounding`
(branch `shell/torus-core-composite`), sweeping for the torus quartic's
other spellings.

`crates/geom-brep/src/implicit.rs` `conic_torus_harmonics` forms the
torus's `F` along a conic as `(S + R² − r²)² − 4R²(S − h²)`, the
association about the torus's centre, and charges its rounding against
`terms = |p|·(|S| + R² + r²) + 4R²(|S| + |h|²)` (`ConicTorusHarmonics::terms`).
Near a thin ring torus both products are of size `4R⁴` while `F` is
`8R²r` per metre, so the charge, converted at `ring_floor`'s
`2r(R² − r²)`, is about `u·R²/r` times the operation count: the same
conditioning the curve composite had. Its readers are check 4's
incidence of a conic on a torus (`implicit::conic_form_sup`, through
`pcurve_cache::projected`) and the circle × torus and ellipse × torus
doors (`curve_face::circle_torus`, `curve_face::ellipse_torus`).

The curve composite now reads the meet of the centre's association and
the tube's, `(S − R² − r²)² − 4R²(r² − h²)`, whose terms there are of
size `(2Rr)²` (`geom_core::spline::compose::CanonicalSurface::Torus`).
The harmonic form would gain the same by forming `p' = S − R² − r²` and
charging `|p'|·(|S| + R² + r²) + 4R²(r² + |h|²)`: about `u·R` metres on a
thin ring. A spindle's apexes want the centre's association, so the
charge would be the lesser of the two readings, not the tube's alone.

Not measured here: no row of this program reads the harmonic form at
`ε` 1e-12 on a thin torus.
