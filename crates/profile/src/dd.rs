//! **Double-double residuals** for the test oracles: how far an `f64`
//! point lies off a circle or a line, and where the radical foot of two
//! circles truly is, to about `1e-30` of the inputs' scale. Each takes
//! its inputs as stored and evaluates the defining equation, so it
//! shares no algebra with the kernel's placement.

use geom_core::exact::Dd;

type P = (f64, f64);

/// The signed distance of `p` from the circle `c`, `r`: `|p − c| − r`,
/// as `(|p − c|² − r²)/(|p − c| + r)` with the numerator in
/// double-double.
pub(crate) fn off_circle(p: P, c: P, r: f64) -> f64 {
    let (x, y) = (Dd::difference(p.0, c.0), Dd::difference(p.1, c.1));
    let power = x * x + y * y - Dd::product(r, r);
    power.hi() / (x.hi().hypot(y.hi()) + r)
}

/// The radical foot of the circles `c1`, `r1` and `c2`, `r2`:
/// `c₁ + (c₂ − c₁)·(D² + r₁² − r₂²)/2D²`, `D = |c₂ − c₁|`, in
/// double-double.
pub(crate) fn radical_foot(c1: P, r1: f64, c2: P, r2: f64) -> (Dd, Dd) {
    let (x, y) = (Dd::difference(c2.0, c1.0), Dd::difference(c2.1, c1.1));
    let dd = x * x + y * y;
    let along = (dd + Dd::product(r1, r1) - Dd::product(r2, r2)) / (dd + dd);
    (Dd::of(c1.0) + x * along, Dd::of(c1.1) + y * along)
}

#[cfg(test)]
mod tests {
    use geom_core::test_support::RawEnds as _;
    use super::*;

    /// The residual separates a point an ulp off a large circle from one
    /// on it, which `f64`'s `|p − c| − r` cannot.
    #[test]
    fn the_residual_resolves_an_ulp_at_scale() {
        let (c, r) = ((1e5, -3e4), 3.0 * 2f64.powi(10));
        let on = (c.0 + r, c.1);
        let off = (f64::from_bits(on.0.to_bits() + 1), on.1);
        assert_eq!(off_circle(on, c, r), 0.0, "a point on the circle");
        assert_eq!(
            off_circle(off, c, r),
            off.0 - on.0,
            "a point one ulp off it, by that ulp"
        );
    }

    /// The foot of a 3-4-5 pair is exact: `D² = 25`, the circles meet
    /// at `x = (25 + 16 − 9)/10 = 3.2` from the first centre.
    #[test]
    fn the_radical_foot_of_a_pythagorean_pair_is_exact() {
        let (x, y) = radical_foot((1.0, 2.0), 4.0, (4.0, 6.0), 3.0);
        let want = (1.0 + 3.0 * 0.64, 2.0 + 4.0 * 0.64);
        assert!(
            (x.hi() - want.0).abs() < 1e-15 && (y.hi() - want.1).abs() < 1e-15,
            "foot ({}, {}) against {want:?}",
            x.hi(),
            y.hi()
        );
    }
}
