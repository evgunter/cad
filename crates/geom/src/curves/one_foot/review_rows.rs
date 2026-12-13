//! Review probes: the f64 bracket against exact feet at shallow roots.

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
    Curve3::circle(Point3::new(x, x, 0.0), Vec3::unit_z(), Size::fixture(r), Vec3::unit_x())
}

fn run<V: geom_core::Decide<Value = V>>(c: &Curve3<f64>, q: Point3<f64>, seed: f64) -> FootSearch
where
    Curve3<V>: Clone,
{
    let carrier: Curve3<V> = c.map_scalar(geom_core::lift::Embed);
    let q = q.map(|x| geom_core::lift::Lift::<f64, V>::of(&geom_core::lift::Embed, x));
    let speed_hi = |a: f64, b: f64| carrier.speed_hi_between_at(a, b).structure_bracket().unwrap().1;
    search(|s| carrier.ders1_at(s), q, seed, None, speed_hi)
}

/// (what, bracket, exact, bands outside)
fn measure(what: &str, c: &Curve3<f64>, q: Point3<f64>, seed: f64, exact: f64, speed: f64) -> f64 {
    let f = run::<f64>(c, q, seed);
    let i = run::<Interval>(c, q, seed);
    let out = match f {
        FootSearch::Root(e) => {
            let (lo, hi) = e.bracket();
            let off = if exact < lo { lo - exact } else if exact > hi { exact - hi } else { 0.0 };
            let bands = off * speed / ZERO;
            eprintln!(
                "PROBE {what}: f64 bracket [{lo:e}, {hi:e}] cand {:e} reach {:e}; exact {exact:e}; outside by {off:e} = {bands:.1} bands; Interval: {}",
                e.candidate(),
                e.reach(),
                match i {
                    FootSearch::Root(ei) => format!("[{:e}, {:e}]", ei.bracket().0, ei.bracket().1),
                    other => format!("{other:?}"),
                }
            );
            bands
        }
        other => {
            eprintln!("PROBE {what}: f64 {other:?}; Interval {i:?}");
            0.0
        }
    };
    out
}

#[test]
fn review_shallow_feet_against_exact() {
    let mut worst: f64 = 0.0;
    for x in [0.0, 1.0, 1e2, 1e3] {
        // The centre of curvature of the vertex t = 0: a triple root.
        let c = ellipse(x);
        for (eta, seed) in [(0.0, 0.01), (0.0, -0.003), (1e-4, 0.01), (1e-2, 0.05), (1e-6, 0.002)] {
            let q = Point3::new(x + 1.5 + eta, x, 0.0);
            worst = worst.max(measure(&format!("ellipse X={x} eta={eta} seed={seed}"), &c, q, seed, 0.0, 1.0));
        }
        for d in [1e-4, 1e-6, 1e-8] {
            let c = circle(x, 1.0);
            let q = Point3::new(x + d, x, 0.0);
            worst = worst.max(measure(&format!("circle X={x} delta={d}"), &c, q, 1e-3, 0.0, 1.0));
        }
        // A large circle, a point near its centre.
        let r = 400.0;
        let c = circle(x, r);
        let q = Point3::new(x + 1e-3, x, 0.0);
        worst = worst.max(measure(&format!("circle r={r} X={x} delta=1e-3"), &c, q, 1e-5, 0.0, r));
    }
    eprintln!("PROBE worst {worst:.1} bands");
}

/// On-carrier feet (the ones readers store): the f64 bracket against the
/// Interval bracket (a proved enclosure of a root), in bands.
#[test]
fn review_on_carrier_feet_f64_against_interval() {
    let mut worst: f64 = 0.0;
    let mut n = 0;
    let mut s: u64 = 0x9e3779b97f4a7c15;
    let mut rnd = || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1u64 << 53) as f64
    };
    for _ in 0..3000 {
        let x = 1e3 * (2.0 * rnd() - 1.0);
        let y = 1e3 * (2.0 * rnd() - 1.0);
        let a = 1e-3 + 999.0 * rnd();
        let b = a * (0.05 + 0.95 * rnd());
        let Ok(c) = Curve3::ellipse(
            Point3::new(x, y, 0.0),
            Vec3::unit_z(),
            Size::fixture(a),
            Size::fixture(b),
            Vec3::unit_x(),
        ) else {
            continue;
        };
        let t0 = 6.0 * rnd();
        let off = 1e-9 * (2.0 * rnd() - 1.0);
        let (p, d) = c.ders1_at(t0);
        let nrm = Vec3::new(d.y, -d.x, 0.0) * (1.0 / d.norm());
        let q = p + nrm * off;
        let (FootSearch::Root(f), FootSearch::Root(i)) =
            (run::<f64>(&c, q, t0 + 1e-3), run::<Interval>(&c, q, t0 + 1e-3))
        else {
            continue;
        };
        let ((lo, hi), (ilo, ihi)) = (f.bracket(), i.bracket());
        let off = if hi < ilo { ilo - hi } else if lo > ihi { lo - ihi } else { 0.0 };
        let bands = off * d.norm() / ZERO;
        n += 1;
        if bands > worst {
            worst = bands;
            eprintln!("PROBE2 X=({x:e},{y:e}) a={a:e} b={b:e} t0={t0}: f64 [{lo:e},{hi:e}] Interval [{ilo:e},{ihi:e}] disjoint by {bands:.3} bands");
        }
    }
    eprintln!("PROBE2 {n} cases, worst {worst:.3} bands");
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
    eprintln!("PROBE3 dq: dual {} fd {} value {} f64 {}", t.deriv, fd_q, t.value, foot(0.0, x0));
    assert_eq!(t.value.to_bits(), foot(0.0, x0).to_bits());
    assert!((t.deriv - fd_q).abs() < 1e-6 * (1.0 + fd_q.abs()), "dq {} vs {}", t.deriv, fd_q);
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
    assert!((t.deriv - fd_c).abs() < 1e-6 * (1.0 + fd_c.abs()), "dc {} vs {}", t.deriv, fd_c);
    // Dual<Interval> on an ellipse: mapping its frame into the lane panics
    // (rigid_motion.rs debug_assert), so it is not read here.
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

/// An in-box spline whose parameter domain is short: the reach a bracket
/// one ulp of `1 + |t|` wide carries at its speed, against the zero.
#[test]
fn review_a_fast_in_box_spline_and_its_reach() {
    use geom_core::Band;
    let band = Band::new(ZERO, 10.0 * ZERO).unwrap();
    for width in [1.0, 1e-2, 1e-3, 1e-4, 1e-5] {
        let knots = geom_core::spline::KnotVector::clamped(
            vec![0.0, 0.0, 0.0, 0.0, width, width, width, width],
            3,
        )
        .unwrap();
        let c = Curve3::Nurbs(std::sync::Arc::new(
            crate::NurbsCurve3::new(
                knots,
                vec![
                    Point3::new(-450.0, 0.0, 0.0),
                    Point3::new(-150.0, 300.0, 0.0),
                    Point3::new(150.0, -300.0, 0.0),
                    Point3::new(450.0, 0.0, 0.0),
                ],
                vec![1.0; 4],
            )
            .unwrap(),
        ));
        let t0 = 0.37 * width;
        let q = c.eval_at(t0);
        let read = c.on_carrier(q, 0.5 * width, band);
        eprintln!("PROBE4 domain [0, {width:e}]: on_carrier of its own point at {t0:e}: {read:?}");
    }
}

/// RED at head: the f64 bracket of a foot at the centre of curvature of
/// an ellipse's vertex, the ellipse centred at (1000, 1000), holds the
/// exact foot t = 0 (the point is on the axis of symmetry).
#[test]
fn review_the_f64_bracket_holds_the_exact_shallow_foot() {
    let c = ellipse(1e3);
    let q = Point3::new(1e3 + 1.5, 1e3, 0.0);
    let FootSearch::Root(e) = run::<f64>(&c, q, 0.01) else {
        panic!("no root");
    };
    let (lo, hi) = e.bracket();
    assert!(lo <= 0.0 && 0.0 <= hi, "[{lo:e}, {hi:e}] misses the exact foot 0");
}
