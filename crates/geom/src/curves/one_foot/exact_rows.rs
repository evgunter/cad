//! The `f64` bracket against feet known exactly at shallow roots: a
//! point at, or near, the centre of curvature of an ellipse's vertex or
//! of a circle, about the origin and out to (1000, 1000). Built with
//! `ONE_FOOT_MUTANT=unposed-sign` the bracket rows go red.

use geom_core::{Interval, Point3, Size, Vec3};

use super::{FootSearch, search};
use crate::Curve3;

const ZERO: f64 = 1e-9;

fn ellipse(x: f64) -> Curve3<f64> {
    Curve3::ellipse(
        Point3::new(x, x, 0.0),
        Vec3::unit_z(),
        Size::fixture(2.0),
        Size::fixture(1.0),
        Vec3::unit_x(),
    )
    .unwrap()
}

fn circle(x: f64, r: f64) -> Curve3<f64> {
    Curve3::circle(
        Point3::new(x, x, 0.0),
        Vec3::unit_z(),
        Size::fixture(r),
        Vec3::unit_x(),
    )
}

fn ellipse_at(cx: f64, a: f64, b: f64) -> Curve3<f64> {
    Curve3::ellipse(
        Point3::new(cx, 0.0, 0.0),
        Vec3::unit_z(),
        Size::fixture(a),
        Size::fixture(b),
        Vec3::unit_x(),
    )
    .unwrap()
}

fn run<V: geom_core::Decide<Value = V>>(c: &Curve3<f64>, q: Point3<f64>, seed: f64) -> FootSearch
where
    Curve3<V>: Clone,
{
    let carrier: Curve3<V> = c.map_scalar(geom_core::lift::Embed);
    let q = q.map(|x| geom_core::lift::Lift::<f64, V>::of(&geom_core::lift::Embed, x));
    let band = geom_core::Band::new(ZERO, 10.0 * ZERO).unwrap();
    super::with_reads(&carrier, |reads| {
        search(
            reads,
            q,
            seed,
            None,
            band,
            geom_core::tolerance::SESSION_BOX_EXTENT,
        )
    })
}

/// Whether the bracket a search shows holds the exact foot `exact` as
/// its pose claims (`geom/tests/curves/one_foot_exact.rs`'s row says the
/// claim): exactly where shown shallow or proved, and to within the
/// pose's rounding lever (in the admission floor's chain constant, a test
/// oracle) where shown steep, `speed` metres per parameter. A search that
/// shows no bracket claims nothing.
fn outside(f: FootSearch, exact: f64, speed: f64) -> Option<f64> {
    let FootSearch::Root(e) = f else {
        return None;
    };
    let (lo, hi) = e.bracket();
    let off = if exact < lo {
        lo - exact
    } else if exact > hi {
        exact - hi
    } else {
        0.0
    };
    let allowed = match e.posed() {
        // Posed steep only where the lever is within the reach it was
        // posed against.
        super::Posed::Steep if e.lever() <= geom_core::tolerance::SESSION_BOX_EXTENT => {
            geom_core::SHORT_CHAIN_ULPS * geom_core::UNIT_ROUNDOFF * e.lever()
        }
        super::Posed::Steep => return Some(f64::INFINITY),
        super::Posed::Shallow | super::Posed::Proved => 0.0,
    };
    (off * speed > allowed).then_some(off * speed / ZERO)
}

/// **The bracket holds the exact shallow foot, at `f64` and at
/// `Interval`**: the point at, or a little off, the centre of curvature
/// of an ellipse's vertex (a triple root at the vertex, `t = 0`), a
/// point a little off a circle's centre (foot 0), and a point a
/// millimetre off a 400 m circle's centre, each with the carrier about
/// the origin and moved out to (1000, 1000). Where a bracket is shown,
/// the exact foot lies in it as its pose claims ([`outside`]); a search
/// may show none, and the foot then is not admitted. Red under
/// `ONE_FOOT_MUTANT=unposed-sign`; green under `steep-narrower`.
#[test]
fn the_bracket_holds_the_exact_shallow_foot() {
    let mut failed = Vec::new();
    let mut check = |what: String, c: &Curve3<f64>, q: Point3<f64>, seed: f64, speed: f64| {
        for (scalar, f) in [
            ("f64", run::<f64>(c, q, seed)),
            ("Interval", run::<Interval>(c, q, seed)),
        ] {
            if let Some(bands) = outside(f, 0.0, speed) {
                failed.push(format!(
                    "{what} at {scalar}: {bands:e} bands outside ({f:?})"
                ));
            }
        }
    };
    for x in [0.0, 1.0, 1e2, 1e3] {
        let c = ellipse(x);
        for (eta, seed) in [
            (0.0, 0.01),
            (0.0, -0.003),
            (1e-4, 0.01),
            (1e-2, 0.05),
            (1e-6, 0.002),
        ] {
            let q = Point3::new(x + 1.5 + eta, x, 0.0);
            check(
                format!("ellipse X={x} eta={eta} seed={seed}"),
                &c,
                q,
                seed,
                1.0,
            );
        }
        for d in [1e-4, 1e-6, 1e-8] {
            let q = Point3::new(x + d, x, 0.0);
            check(
                format!("circle X={x} delta={d}"),
                &circle(x, 1.0),
                q,
                1e-3,
                1.0,
            );
        }
        let q = Point3::new(x + 1e-3, x, 0.0);
        check(
            format!("circle r=400 X={x} delta=1e-3"),
            &circle(x, 400.0),
            q,
            1e-5,
            400.0,
        );
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// The dual tangent on a curved carrier against central differences of
/// the f64 foot: q's x varied, then the ellipse's centre x varied.
#[test]
fn review_dual_tangent_on_an_ellipse_against_finite_differences() {
    use geom_core::{Band, Dual64};
    let band = Band::new(ZERO, 10.0 * ZERO).unwrap();
    let make = |cx: f64| ellipse_at(cx, 3.0, 2.0);
    let q = |x: f64| Point3::new(x, 1.7, 0.0);
    let x0 = 2.4;
    let foot = |cx: f64, x: f64| make(cx).foot(q(x), 0.6, band).seed();
    let h = 1e-6;
    let fd_q = (foot(0.0, x0 + h) - foot(0.0, x0 - h)) / (2.0 * h);
    let fd_c = (foot(h, x0) - foot(-h, x0)) / (2.0 * h);
    // q.x varied.
    let lift = |x: f64| Dual64::constant(x);
    let dual = make(0.0).map_scalar(geom_core::lift::Stated(&lift));
    let qd = Point3::new(Dual64::variable(x0), lift(1.7), lift(0.0));
    let t = dual.foot(qd, lift(0.6), band).seed();
    eprintln!(
        "PROBE3 dq: dual {} fd {} value {} f64 {}",
        t.deriv,
        fd_q,
        t.value,
        foot(0.0, x0)
    );
    assert_eq!(t.value.to_bits(), foot(0.0, x0).to_bits());
    assert!(
        (t.deriv - fd_q).abs() < 1e-6 * (1.0 + fd_q.abs()),
        "dq {} vs {}",
        t.deriv,
        fd_q
    );
    // the centre's x varied.
    let c = Curve3::<Dual64>::ellipse(
        Point3::new(Dual64::variable(0.0), lift(0.0), lift(0.0)),
        Vec3::new(lift(0.0), lift(0.0), lift(1.0)),
        Size::fixture(lift(3.0)),
        Size::fixture(lift(2.0)),
        Vec3::new(lift(1.0), lift(0.0), lift(0.0)),
    )
    .unwrap();
    let qd = Point3::new(lift(x0), lift(1.7), lift(0.0));
    let t = c.foot(qd, lift(0.6), band).seed();
    eprintln!("PROBE3 dc: dual {} fd {}", t.deriv, fd_c);
    assert!(
        (t.deriv - fd_c).abs() < 1e-6 * (1.0 + fd_c.abs()),
        "dc {} vs {}",
        t.deriv,
        fd_c
    );
    // Dual<Interval> on an ellipse: mapping its frame into the lane panics
    // (rigid_motion.rs debug_assert), so it is not read here.
}
