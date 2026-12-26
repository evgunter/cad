//! **A fillet's run in reaches its own end**, at `f64` to rounding and
//! at `Interval` enclosing it, where the run records the incoming ray's
//! unit beside its length along it (`LineFrom::Along`): from the ray's
//! origin, from a head trailing the origin on the same carrier (two
//! fillets in a row, the second's run starting at the first's far
//! tangent point), turned off the axes, and through the seam's retrim of
//! the first side. The chain's own read-back runs at a point scalar
//! only, so the `Interval` half is held here.
//!
//! Red under (each run on `c03d65762e`): the run's length off when its
//! head was reached by a trim (`HeadStride::of`'s `Along` arm reading
//! past the trailing head), and the seam retrim keeping the first side's
//! stride from its old start. Not red under the run in minted from its
//! chord (`Chord` for `Along`), which reaches its end too.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point2, Real, Tol};
use profile::path::ArcCarrierScalar;
use profile::{ConstructedLoop, ConstructedSegment, Open, Start};

fn tol() -> Tol {
    Tol::witness()
}

/// `(x, y)` turned by `phi` about the origin.
fn turned(phi: f64, x: f64, y: f64) -> (f64, f64) {
    let (s, c) = phi.sin_cos();
    (c * x - s * y, s * x + c * y)
}

/// Two fillets in a row on a rectangle-like loop turned by `phi`, the
/// second's run in starting at the first's far tangent point; `seam`
/// closes through a third and fourth fillet onto the start instead of a
/// straight closer.
fn chain<T: ArcCarrierScalar>(
    phi: f64,
    seam: bool,
    r2: f64,
    lit: &impl Fn(f64) -> T,
) -> ConstructedLoop<T> {
    let t = tol();
    let p = |x: f64, y: f64| {
        let (u, v) = turned(phi, x, y);
        Point2::new(lit(u), lit(v))
    };
    let a = |theta: f64| T::from_f64(theta + phi);
    let q = core::f64::consts::FRAC_PI_2;
    let start = if seam { p(0.5, 0.0) } else { p(0.0, 0.0) };
    let leg = if seam { 0.5 } else { 1.0 };
    let two = Open
        .at(start)
        .angle(a(0.0), t)
        .unwrap()
        .line(T::from_f64(leg), t)
        .unwrap()
        .tangent()
        .fillet(T::from_f64(0.25), t)
        .unwrap()
        .angle(a(q), t)
        .unwrap()
        .at(p(2.0, 0.5), t)
        .unwrap()
        .fillet(T::from_f64(r2), t)
        .unwrap()
        .angle(a(2.0 * q), t)
        .unwrap()
        .at(p(if r2 > 1.0 { 0.5 } else { 1.5 }, 2.0), t)
        .unwrap();
    if seam {
        two.line(T::from_f64(1.0), t)
            .unwrap()
            .tangent()
            .fillet(T::from_f64(0.25), t)
            .unwrap()
            .angle(a(3.0 * q), t)
            .unwrap()
            .at(p(0.0, 1.5), t)
            .unwrap()
            .fillet(T::from_f64(0.25), t)
            .unwrap()
            .to(Start, t)
            .unwrap()
            .loop_
    } else {
        two.line(T::from_f64(1.5), t)
            .unwrap()
            .line_to(Start, t)
            .unwrap()
            .loop_
    }
}

/// A line's index, its start and end vertices, and its stride's end
/// from its start.
type LineEnds<T> = (usize, Point2<T>, Point2<T>, Point2<T>);

fn lines<T: Real>(lp: &ConstructedLoop<T>) -> Vec<LineEnds<T>> {
    let (v, s) = (lp.vertices(), lp.segments());
    let n = v.len();
    (0..n)
        .filter_map(|k| match s[k] {
            ConstructedSegment::Line { stride } => {
                Some((k, v[k], v[(k + 1) % n], stride.end_from(v[k])))
            }
            ConstructedSegment::Arc { .. } | ConstructedSegment::Ellipse { .. } => None,
        })
        .collect()
}

#[test]
fn a_fillets_run_in_reaches_its_end_at_f64() {
    for phi in [0.0, 0.3, 1.1, 2.6] {
        for (seam, r2) in [(false, 0.25), (true, 0.25), (false, 1.5)] {
            let lp = chain(phi, seam, r2, &|x| x);
            for (k, a, b, reached) in lines(&lp) {
                let miss = (reached - b).norm();
                assert!(
                    miss < 1e-12,
                    "φ = {phi}, seam = {seam}, r2 = {r2}: segment {k} {a:?} -> {b:?} misses by {miss:e}"
                );
            }
        }
    }
}

#[test]
fn a_fillets_run_in_encloses_its_end_at_interval() {
    let h = tol().eps() / 64.0;
    let boxed = |x: f64| Interval::from_bounds(x - h, x + h);
    for phi in [0.0, 0.3, 1.1, 2.6] {
        for (seam, r2) in [(false, 0.25), (true, 0.25), (false, 1.5)] {
            let lp = chain(phi, seam, r2, &boxed);
            for (k, a, b, reached) in lines(&lp) {
                for (axis, miss) in [("x", reached.x - b.x), ("y", reached.y - b.y)] {
                    assert!(
                        miss.lo() <= 0.0 && 0.0 <= miss.hi(),
                        "φ = {phi}, seam = {seam}, r2 = {r2}: segment {k} {a:?} -> {b:?} holds no zero in {axis}: [{}, {}]",
                        miss.lo(),
                        miss.hi()
                    );
                }
            }
        }
    }
}
